//! 高层加密 Upload / Download / MultiUpload

use std::path::{Path, PathBuf};

use bon::Builder;

use super::object::{CryptoContext, CryptoObjectService};
use crate::{
    CosError, CosResult, Validate,
    object::{
        CompleteMultipartUploadRequest, CompletedPart, DownloadResult, FilePartRange,
        UploadOptions, UploadOutcome, UploadPartOptions,
    },
};

const MIB: u64 = 1024 * 1024;
const MIN_PART_SIZE: u64 = MIB;
const MAX_PART_SIZE: u64 = 5 * 1024 * MIB;
const DEFAULT_PART_SIZE: u64 = 16 * MIB;
const MAX_PARTS: u64 = 10_000;

/// 加密高层上传选项
#[derive(Debug, Clone, Default, Builder)]
pub struct CryptoUploadOptions {
    /// 底层上传编排选项
    #[builder(default)]
    pub inner: UploadOptions,
}

impl Validate for CryptoUploadOptions {
    fn validate(&self) -> CosResult<()> {
        self.inner.validate()?;
        if let Some(ps) = self.inner.part_size
            && !ps.is_multiple_of(16)
        {
            return Err(CosError::InvalidParameter(format!(
                "crypto upload part_size must be 16-byte aligned, got {ps}"
            )));
        }
        Ok(())
    }
}

#[derive(Clone)]
struct Chunk {
    number: u32,
    offset: u64,
    size: u64,
}

impl<'a> CryptoObjectService<'a> {
    /// 高层加密上传本地文件（小文件 `put_file`，大文件加密分片）
    pub async fn upload(
        &self,
        key: impl Into<String>,
        local_path: impl AsRef<Path>,
        opt: Option<CryptoUploadOptions>,
    ) -> CosResult<UploadOutcome> {
        let key = key.into();
        let local_path = local_path.as_ref();
        let opt = opt.unwrap_or_default();
        opt.validate()?;

        let meta = tokio::fs::metadata(local_path)
            .await
            .map_err(CosError::Io)?;
        let total = meta.len();

        let threshold = opt.inner.part_size.unwrap_or(DEFAULT_PART_SIZE);
        if total <= threshold && total <= MAX_PART_SIZE {
            let resp = self
                .put_file(&key, local_path, opt.inner.put.clone())
                .await?;
            return Ok(UploadOutcome::Put(resp));
        }

        let part_size = choose_crypto_part_size(total, opt.inner.part_size)?;
        let chunks = split_chunks(total, part_size);
        let mut ctx = CryptoContext::new(total, part_size);
        let init = self
            .initiate_multipart_upload(&key, opt.inner.initiate.clone(), &mut ctx)
            .await?;
        let upload_id = init.data.upload_id.clone();

        let result = self
            .upload_parts_encrypted(
                &key,
                &upload_id,
                local_path,
                &chunks,
                &ctx,
                opt.inner.concurrency.unwrap_or(1),
                opt.inner.part.clone(),
            )
            .await;

        let completed = match result {
            Ok(parts) => parts,
            Err(e) => {
                let _ = self.abort_multipart_upload(&key, &upload_id).await;
                return Err(e);
            }
        };

        let req = CompleteMultipartUploadRequest::builder()
            .parts(completed)
            .build();
        match self
            .complete_multipart_upload(&key, &upload_id, req, opt.inner.complete.clone())
            .await
        {
            Ok(resp) => Ok(UploadOutcome::Multipart(resp)),
            Err(e) => {
                let _ = self.abort_multipart_upload(&key, &upload_id).await;
                Err(e)
            }
        }
    }

    /// [`upload`](Self::upload) 的别名
    pub async fn multi_upload(
        &self,
        key: impl Into<String>,
        local_path: impl AsRef<Path>,
        opt: Option<CryptoUploadOptions>,
    ) -> CosResult<UploadOutcome> {
        self.upload(key, local_path, opt).await
    }

    /// 高层加密下载到本地文件
    pub async fn download(
        &self,
        key: impl Into<String>,
        local_path: impl AsRef<Path>,
        _checkpoint_file: Option<PathBuf>,
    ) -> CosResult<DownloadResult> {
        let key = key.into();
        let local_path = local_path.as_ref();
        let head = self.inner.head(&key, None).await?;
        let content_length = head.headers.content_length.unwrap_or(0);
        let etag = head.headers.etag.clone();
        let crc64 = head.headers.crc64;
        let last_modified = head.headers.last_modified.clone();
        let version_id = head.data.version_id.clone();

        self.get_to_file(&key, local_path, None).await?;

        Ok(DownloadResult {
            content_length,
            etag,
            crc64,
            last_modified,
            version_id,
        })
    }

    #[allow(clippy::too_many_arguments)]
    async fn upload_parts_encrypted(
        &self,
        key: &str,
        upload_id: &str,
        local_path: &Path,
        chunks: &[Chunk],
        ctx: &CryptoContext,
        concurrency: usize,
        part_opt: Option<UploadPartOptions>,
    ) -> CosResult<Vec<CompletedPart>> {
        use futures_util::stream::{self, StreamExt};

        let concurrency = concurrency.max(1);
        let results: Vec<CosResult<CompletedPart>> = stream::iter(chunks.iter().cloned())
            .map(|chunk| {
                let part_opt = part_opt.clone();
                async move {
                    let resp = self
                        .upload_part_file(
                            key,
                            upload_id,
                            chunk.number,
                            local_path,
                            FilePartRange::new(chunk.offset, chunk.size),
                            part_opt,
                            ctx,
                        )
                        .await?;
                    Ok(CompletedPart::from_upload_part(
                        chunk.number,
                        chunk.size,
                        &resp,
                    ))
                }
            })
            .buffer_unordered(concurrency)
            .collect()
            .await;

        let mut parts = Vec::with_capacity(results.len());
        for r in results {
            parts.push(r?);
        }
        parts.sort_by_key(|p| p.part_number);
        Ok(parts)
    }
}

fn choose_crypto_part_size(total: u64, requested: Option<u64>) -> CosResult<u64> {
    let mut size = requested.unwrap_or_else(|| {
        let auto = ((total / 3) / 16 * 16).max(MIB);
        auto.clamp(MIN_PART_SIZE, MAX_PART_SIZE)
    });
    size = (size / 16) * 16;
    if size < MIN_PART_SIZE {
        size = MIN_PART_SIZE.div_ceil(16) * 16;
    }
    if size > MAX_PART_SIZE {
        size = (MAX_PART_SIZE / 16) * 16;
    }
    if size == 0 || !size.is_multiple_of(16) {
        return Err(CosError::InvalidParameter(
            "unable to choose 16-aligned part_size".into(),
        ));
    }
    let n = total.div_ceil(size);
    if n > MAX_PARTS {
        return Err(CosError::InvalidParameter(
            "too many parts (>10000); increase part_size".into(),
        ));
    }
    Ok(size)
}

fn split_chunks(total: u64, part_size: u64) -> Vec<Chunk> {
    let mut chunks = Vec::new();
    let full = total / part_size;
    for i in 0..full {
        chunks.push(Chunk {
            number: (i + 1) as u32,
            offset: i * part_size,
            size: part_size,
        });
    }
    let rem = total % part_size;
    if rem > 0 {
        chunks.push(Chunk {
            number: chunks.len() as u32 + 1,
            offset: chunks.len() as u64 * part_size,
            size: rem,
        });
    }
    chunks
}
