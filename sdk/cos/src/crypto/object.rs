//! CryptoClient / CryptoObjectService：加密 Put/Get 与分片

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

use base64::{Engine, engine::general_purpose::STANDARD as B64};
use bytes::Bytes;
use futures_util::StreamExt;
use http::Method;
use tokio::io::AsyncWriteExt;

use super::cipher_data::{
    Envelope, META_CEK_ALG, META_DATA_SIZE, META_KEY, META_MATDESC, META_PART_SIZE, META_START,
    META_UNENCRYPTED_CONTENT_LENGTH, META_UNENCRYPTED_CONTENT_MD5, META_WRAP_ALG, crypto_metadata,
    merge_crypto_metadata,
};
use super::content::{ContentCipher, ContentCipherBuilder};
use super::master::MasterCipher;
use crate::{
    CosError, CosRequest, CosResponse, CosResult, RequestParts, format_range,
    object::{
        CompleteMultipartUploadOptions, CompleteMultipartUploadRequest,
        CompleteMultipartUploadResult, FilePartRange, InitiateMultipartUploadOptions,
        InitiateMultipartUploadResult, ObjectGetOptions, ObjectPutOptions, ObjectPutResponse,
        ObjectService, UploadPartOptions, UploadPartResponse,
    },
};

/// 客户端加密 COS 客户端
#[derive(Clone)]
pub struct CryptoClient {
    cos: crate::CosClient,
    builder: ContentCipherBuilder,
}

impl CryptoClient {
    /// 使用已有 [`CosClient`](crate::CosClient) 与任意实现 [`MasterCipher`] 的主密钥创建
    pub fn new(cos: crate::CosClient, master: impl MasterCipher + 'static) -> Self {
        Self {
            cos,
            builder: ContentCipherBuilder::new(master),
        }
    }

    /// 使用已有 [`CosClient`](crate::CosClient) 与共享的 `Arc<dyn MasterCipher>` 创建
    pub fn from_arc(cos: crate::CosClient, master: Arc<dyn MasterCipher>) -> Self {
        Self {
            cos,
            builder: ContentCipherBuilder::from_arc(master),
        }
    }

    /// 对象加密服务
    pub fn object(&self) -> CryptoObjectService<'_> {
        CryptoObjectService {
            inner: self.cos.object(),
            builder: &self.builder,
        }
    }

    /// 底层明文客户端
    pub fn cos_client(&self) -> &crate::CosClient {
        &self.cos
    }
}

/// 加密对象服务
pub struct CryptoObjectService<'a> {
    pub(crate) inner: ObjectService<'a>,
    pub(crate) builder: &'a ContentCipherBuilder,
}

/// 加密分片上传上下文（Initiate 后填入 ContentCipher）
pub struct CryptoContext {
    /// 明文总大小
    pub data_size: u64,
    /// 分片大小（必须 16 字节对齐）
    pub part_size: u64,
    /// Initiate 时生成的内容密码器
    pub content_cipher: Option<ContentCipher>,
}

impl CryptoContext {
    /// 构造上下文
    pub fn new(data_size: u64, part_size: u64) -> Self {
        Self {
            data_size,
            part_size,
            content_cipher: None,
        }
    }
}

impl<'a> CryptoObjectService<'a> {
    /// 加密 PUT Object
    pub async fn put(
        &self,
        key: impl Into<String>,
        data: impl Into<Bytes>,
        opt: Option<ObjectPutOptions>,
    ) -> CosResult<CosResponse<ObjectPutResponse>> {
        let plain = data.into();
        let cc = self.builder.content_cipher().await?;
        let cipher = Bytes::from(cc.encrypt(&plain)?);
        let opt = prepare_put_options(opt, &cc, plain.len() as u64);
        self.inner.put(key, cipher, Some(opt)).await
    }

    /// 流式加密上传本地文件（边读边加密，不将整文件载入内存）
    pub async fn put_file(
        &self,
        key: impl Into<String>,
        local_path: impl AsRef<Path>,
        opt: Option<ObjectPutOptions>,
    ) -> CosResult<CosResponse<ObjectPutResponse>> {
        let file = tokio::fs::File::open(local_path.as_ref())
            .await
            .map_err(CosError::Io)?;
        let len = file.metadata().await.map_err(CosError::Io)?.len();
        let cc = self.builder.content_cipher().await?;
        let mut stream_cipher = cc.stream_cipher();
        let opt = prepare_put_options(opt, &cc, len);

        let stream = tokio_util::io::ReaderStream::new(file).map(move |chunk| {
            chunk.map(|bytes| {
                let mut buf = bytes.to_vec();
                stream_cipher.apply_keystream(&mut buf);
                Bytes::from(buf)
            })
        });
        let body = reqwest::Body::wrap_stream(stream);

        let url = self.inner.client.make_bucket_url(&key.into())?;
        let mut parts = RequestParts::from_options(Some(&opt))?;
        parts.insert_header("content-length", &len)?;

        let request = CosRequest::builder()
            .url(url)
            .method(Method::PUT)
            .headers(parts.headers)
            .query(parts.query)
            .stream(body)
            .build();

        self.inner.client.execute_streaming(request).await
    }

    /// 预处理加密 GET：执行 HEAD 获取元数据与 ETag，构造带 `If-Match` 防 TOCTOU 的选项
    async fn prepare_encrypted_get(
        &self,
        key: &str,
        opt: Option<ObjectGetOptions>,
    ) -> CosResult<Option<(ContentCipher, ObjectGetOptions, u64)>> {
        let head = self.inner.head(key, None).await?;
        let meta = head.data.metadata.as_ref();
        if !is_encrypted_meta(meta) {
            return Ok(None);
        }

        let envelope = envelope_from_metadata(meta.unwrap())?;
        if !envelope.is_valid() {
            return Err(CosError::InvalidParameter(
                "client-side encryption headers incomplete".into(),
            ));
        }
        if envelope.mat_desc != self.builder.mat_desc() {
            return Err(CosError::InvalidParameter(format!(
                "master cipher mat_desc mismatch: want {:?}, got {:?}",
                self.builder.mat_desc(),
                envelope.mat_desc
            )));
        }

        let cc = self.builder.content_cipher_env(envelope).await?;
        let align = cc.align_len() as u64;

        let mut get_opt = opt.unwrap_or_default();
        // 自动注入 If-Match 防止 HEAD 与 GET 之间对象被覆写（TOCTOU）导致使用旧 CEK 解出乱码
        if get_opt.if_match.is_none() {
            get_opt.if_match = head.headers.etag;
        }

        let mut discard = 0u64;
        let cipher_for_body = if let Some(range) = get_opt.range.clone() {
            if let Some((start, end)) = parse_bytes_range(&range) {
                let aligned = (start / align) * align;
                discard = start - aligned;
                get_opt.range = Some(format_range(aligned, end));
                cc.clone_seeked(aligned)
            } else {
                cc
            }
        } else {
            cc
        };

        Ok(Some((cipher_for_body, get_opt, discard)))
    }

    /// 解密 GET Object（非加密对象回退明文 GET；自动注入 `If-Match` 防止 TOCTOU）
    pub async fn get(
        &self,
        key: impl Into<String>,
        opt: Option<ObjectGetOptions>,
    ) -> CosResult<Bytes> {
        let mut buf = Vec::new();
        self.get_to_writer(key, &mut buf, opt).await?;
        Ok(Bytes::from(buf))
    }

    /// 流式解密 GET Object 并写入 `writer`（非加密对象回退流式明文下载；自动注入 `If-Match` 防 TOCTOU）
    pub async fn get_to_writer(
        &self,
        key: impl Into<String>,
        writer: &mut (impl AsyncWriteExt + Unpin),
        opt: Option<ObjectGetOptions>,
    ) -> CosResult<()> {
        let key = key.into();
        let Some((cipher_for_body, get_opt, mut discard)) =
            self.prepare_encrypted_get(&key, opt.clone()).await?
        else {
            let resp = self.inner.get(key, opt).await?;
            return resp.write_to(writer).await;
        };

        let resp = self.inner.get(key, Some(get_opt)).await?;
        let mut stream = resp.into_raw().bytes_stream();
        let mut stream_cipher = cipher_for_body.stream_cipher();

        while let Some(chunk) = stream.next().await {
            let chunk = chunk.map_err(CosError::Http)?;
            let mut buf = chunk.to_vec();
            stream_cipher.apply_keystream(&mut buf);

            if discard > 0 {
                let drop_len = (discard as usize).min(buf.len());
                discard -= drop_len as u64;
                if drop_len < buf.len() {
                    writer
                        .write_all(&buf[drop_len..])
                        .await
                        .map_err(CosError::Io)?;
                }
            } else {
                writer.write_all(&buf).await.map_err(CosError::Io)?;
            }
        }
        if discard > 0 {
            return Err(CosError::Internal("range discard exceeds body".into()));
        }
        writer.flush().await.map_err(CosError::Io)?;
        Ok(())
    }

    /// 流式解密下载到本地文件（边下边解密落盘，不将整文件载入内存）
    pub async fn get_to_file(
        &self,
        key: impl Into<String>,
        local_path: impl AsRef<Path>,
        opt: Option<ObjectGetOptions>,
    ) -> CosResult<()> {
        let mut file = tokio::fs::File::create(local_path.as_ref())
            .await
            .map_err(CosError::Io)?;
        self.get_to_writer(key, &mut file, opt).await
    }

    /// 初始化加密分片上传
    pub async fn initiate_multipart_upload(
        &self,
        key: impl Into<String>,
        opt: Option<InitiateMultipartUploadOptions>,
        crypto_ctx: &mut CryptoContext,
    ) -> CosResult<CosResponse<InitiateMultipartUploadResult>> {
        let align = 16u64;
        if crypto_ctx.part_size == 0 || !crypto_ctx.part_size.is_multiple_of(align) {
            return Err(CosError::InvalidParameter(format!(
                "PartSize must be {align}-byte aligned, got {}",
                crypto_ctx.part_size
            )));
        }
        let cc = self.builder.content_cipher().await?;
        let mut opt = opt.unwrap_or_default();
        if opt.content_type.is_none() {
            opt.content_type = Some("application/octet-stream".into());
        }
        merge_crypto_metadata(&mut opt.metadata, crypto_metadata(cc.cipher_data()));
        let map = opt.metadata.get_or_insert_with(Default::default);
        if crypto_ctx.data_size > 0 {
            map.insert(META_DATA_SIZE.to_string(), crypto_ctx.data_size.to_string());
        }
        map.insert(META_PART_SIZE.to_string(), crypto_ctx.part_size.to_string());
        crypto_ctx.content_cipher = Some(cc);
        self.inner.initiate_multipart_upload(key, Some(opt)).await
    }

    /// 加密上传分片（`SeekIV((partNumber-1)*PartSize)`）
    pub async fn upload_part(
        &self,
        key: impl Into<String>,
        upload_id: impl Into<String>,
        part_number: u32,
        data: impl Into<Bytes>,
        opt: Option<UploadPartOptions>,
        crypto_ctx: &CryptoContext,
    ) -> CosResult<CosResponse<UploadPartResponse>> {
        let cc = crypto_ctx.content_cipher.as_ref().ok_or_else(|| {
            CosError::InvalidParameter(
                "ContentCipher is nil; call initiate_multipart_upload first".into(),
            )
        })?;
        if crypto_ctx.part_size == 0 {
            return Err(CosError::InvalidParameter(
                "CryptoContext PartSize is zero".into(),
            ));
        }
        let plain = data.into();
        let offset = (part_number as u64 - 1) * crypto_ctx.part_size;
        let seeked = cc.clone_seeked(offset);
        let cipher = Bytes::from(seeked.encrypt(&plain)?);
        self.inner
            .upload_part(key, upload_id, part_number, cipher, opt)
            .await
    }

    /// 从本地文件区间加密上传分片
    #[allow(clippy::too_many_arguments)]
    pub async fn upload_part_file(
        &self,
        key: impl Into<String>,
        upload_id: impl Into<String>,
        part_number: u32,
        local_path: impl AsRef<Path>,
        range: FilePartRange,
        opt: Option<UploadPartOptions>,
        crypto_ctx: &CryptoContext,
    ) -> CosResult<CosResponse<UploadPartResponse>> {
        use tokio::io::{AsyncReadExt, AsyncSeekExt};
        let mut file = tokio::fs::File::open(local_path.as_ref())
            .await
            .map_err(CosError::Io)?;
        file.seek(std::io::SeekFrom::Start(range.offset))
            .await
            .map_err(CosError::Io)?;
        let mut buf = vec![0u8; range.size as usize];
        file.read_exact(&mut buf).await.map_err(CosError::Io)?;
        self.upload_part(key, upload_id, part_number, buf, opt, crypto_ctx)
            .await
    }

    /// Complete 加密分片上传
    pub async fn complete_multipart_upload(
        &self,
        key: impl Into<String>,
        upload_id: impl Into<String>,
        req: CompleteMultipartUploadRequest,
        opt: Option<CompleteMultipartUploadOptions>,
    ) -> CosResult<CosResponse<CompleteMultipartUploadResult>> {
        self.inner
            .complete_multipart_upload(key, upload_id, req, opt)
            .await
    }

    /// 中止分片上传
    pub async fn abort_multipart_upload(
        &self,
        key: impl Into<String>,
        upload_id: impl Into<String>,
    ) -> CosResult<CosResponse<()>> {
        self.inner.abort_multipart_upload(key, upload_id).await
    }
}

fn prepare_put_options(
    opt: Option<ObjectPutOptions>,
    cc: &ContentCipher,
    plain_len: u64,
) -> ObjectPutOptions {
    let mut opt = opt.unwrap_or_default();
    merge_crypto_metadata(&mut opt.metadata, crypto_metadata(cc.cipher_data()));
    let map = opt.metadata.get_or_insert_with(Default::default);
    map.insert(
        META_UNENCRYPTED_CONTENT_LENGTH.to_string(),
        plain_len.to_string(),
    );
    if let Some(md5) = opt.content_md5.take() {
        map.insert(META_UNENCRYPTED_CONTENT_MD5.to_string(), md5);
    }
    opt
}

fn is_encrypted_meta(meta: Option<&BTreeMap<String, String>>) -> bool {
    meta.and_then(|m| m.get(META_KEY))
        .is_some_and(|v| !v.is_empty())
}

fn envelope_from_metadata(meta: &BTreeMap<String, String>) -> CosResult<Envelope> {
    let decode = |key: &str| -> CosResult<Vec<u8>> {
        let Some(raw) = meta.get(key) else {
            return Ok(Vec::new());
        };
        if raw.is_empty() {
            return Ok(Vec::new());
        }
        B64.decode(raw.as_bytes())
            .map_err(|e| CosError::InvalidParameter(format!("invalid {key} base64: {e}")))
    };
    Ok(Envelope {
        cipher_key: decode(META_KEY)?,
        iv: decode(META_START)?,
        mat_desc: meta.get(META_MATDESC).cloned().unwrap_or_default(),
        wrap_alg: meta.get(META_WRAP_ALG).cloned().unwrap_or_default(),
        cek_alg: meta.get(META_CEK_ALG).cloned().unwrap_or_default(),
    })
}

fn parse_bytes_range(range: &str) -> Option<(u64, Option<u64>)> {
    let s = range.trim().strip_prefix("bytes=")?;
    let (a, b) = s.split_once('-')?;
    let start: u64 = a.parse().ok()?;
    let end = if b.is_empty() {
        None
    } else {
        Some(b.parse().ok()?)
    };
    Some((start, end))
}
