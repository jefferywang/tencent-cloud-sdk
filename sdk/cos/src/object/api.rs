use std::{
    collections::BTreeMap,
    path::Path,
    sync::{Arc, Mutex},
    time::Duration,
};

use bytes::Bytes;
use futures_util::StreamExt;
use http::Method;
use tencent_cloud_common::Credential;
use url::Url;

use crate::{
    CosError, CosRequest, CosResponse, CosResult, PresignedURLOptions, RequestParts, Validate,
    build_post_object_auth, ensure_non_empty_str, get_presigned_url,
    helper::{
        Crc64Hasher, cal_crc64, cal_crc64_file, crc64_combine, md5_base64, url_encode,
        url_encode_path, verify_crc64,
    },
    object::{
        CopyObjectResult, DeleteMultipleObjectsRequest, DeleteMultipleObjectsResult,
        ObjectAppendResponse, ObjectCopyOptions, ObjectDeleteOptions, ObjectDeleteResponse,
        ObjectGetOptions, ObjectGetResponse, ObjectGetSymlinkOptions, ObjectGetSymlinkResponse,
        ObjectHeadOptions, ObjectHeadResponse, ObjectPutOptions, ObjectPutResponse,
        ObjectPutSymlinkOptions, ObjectPutSymlinkResponse, ObjectRenameOptions, ObjectRetention,
        ObjectService, OptionsObjectOptions, OptionsObjectResponse, PostObjectOptions,
        PostObjectResponse, RestoreObjectRequest,
    },
};

impl<'a> ObjectService<'a> {
    /// 下载对象（流式）
    ///
    /// 对应 COS API: GET Object
    ///
    /// 官方文档: <https://cloud.tencent.com/document/product/436/7753>
    ///
    /// 返回 [`ObjectGetResponse`]。当 [`CosConfig::enable_crc`](crate::CosConfig::enable_crc)
    /// 为 `true` 且未使用 `Range` 时，通过
    /// [`bytes`](ObjectGetResponse::bytes) / [`text`](ObjectGetResponse::text) /
    /// [`write_to`](ObjectGetResponse::write_to) 消费 body 会校验 CRC64。
    pub async fn get(
        &self,
        key: impl Into<String>,
        opt: Option<ObjectGetOptions>,
    ) -> CosResult<ObjectGetResponse> {
        let has_range = opt.as_ref().and_then(|o| o.range.as_ref()).is_some();
        let enable_crc = self.client.config.enable_crc && !has_range;

        let url = self.client.make_bucket_url(&key.into())?;
        let request = self.client.build_request(url, Method::GET, opt.as_ref())?;

        let resp = self.client.send(&request).await?;
        let resp = crate::ensure_success(resp).await?;
        Ok(ObjectGetResponse::new(resp, enable_crc))
    }

    /// 下载对象到本地文件（流式写入）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/7753>
    ///
    /// 当 [`CosConfig::enable_crc`](crate::CosConfig::enable_crc) 为 `true` 且未使用
    /// `Range` 时，会在写盘过程中计算 CRC64，并与响应头 `x-cos-hash-crc64ecma` 比对。
    pub async fn get_to_file(
        &self,
        key: impl Into<String>,
        local_path: impl AsRef<Path>,
        opt: Option<ObjectGetOptions>,
    ) -> CosResult<CosResponse<()>> {
        let resp = self.get(key, opt).await?;
        let status_code = resp.status().as_u16();
        let resp_headers = resp.headers().clone();

        let mut file = tokio::fs::File::create(local_path.as_ref())
            .await
            .map_err(CosError::Io)?;
        resp.write_to(&mut file).await?;

        CosResponse::from_header_map(status_code, &resp_headers)
    }

    /// 获取对象 URL（不包含签名）
    pub fn get_object_url(&self, key: impl Into<String>) -> CosResult<Url> {
        self.client.make_bucket_url(&key.into())
    }

    /// 追加上传对象
    ///
    /// 对应 COS API: APPEND Object
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/7741>
    ///
    /// 首次追加使用 `position = 0`，之后使用响应头
    /// [`ObjectAppendResponse::next_append_position`]。对象属性为 `appendable` 时才能继续追加；
    /// 对 `normal` 对象追加会返回 409。选项字段与 [`put`](Self::put) 类似（元数据 / ACL 等）。
    ///
    /// APPEND 使用 POST，但仍会按幂等策略重试 5xx 与网络错误。若重试时服务端返回 409，
    /// 且 HEAD 得到的对象长度等于 `position + data.len()`，视为上次追加已成功。
    ///
    /// 当 [`CosConfig::enable_crc`](crate::CosConfig::enable_crc) 为 `true` 时：
    /// `position = 0` 将本次内容 CRC64 与响应头比对；`position > 0` 时先 HEAD 取已有对象
    /// CRC，再与本次内容合并后比对。服务端未返回 CRC 头时跳过。
    ///
    /// # Arguments
    /// * `key` - 对象键
    /// * `position` - 追加起始字节偏移
    /// * `data` - 本次追加的内容
    /// * `opt` - 可选请求头（Content-Type、ACL、自定义元数据等）
    pub async fn append(
        &self,
        key: impl Into<String>,
        position: u64,
        data: impl Into<Bytes>,
        opt: Option<ObjectPutOptions>,
    ) -> CosResult<CosResponse<ObjectAppendResponse>> {
        let key = key.into();
        let data = data.into();
        let chunk_len = data.len() as u64;
        let expected_len = position.saturating_add(chunk_len);
        let expected_crc = self.append_expected_crc(&key, position, &data).await;

        let mut url = self.client.make_bucket_url(&key)?;
        url.query_pairs_mut()
            .append_key_only("append")
            .append_pair("position", &position.to_string());

        let mut request = self.client.build_request(url, Method::POST, opt.as_ref())?;
        request.body = Some(data);
        request.retry_server_errors = true;

        let resp = match self.client.execute(request).await {
            Ok(resp) => resp,
            Err(err) if is_append_conflict(&err) => {
                self.recover_append_conflict(&key, expected_len, expected_crc, err)
                    .await?
            }
            Err(err) => return Err(err),
        };
        if let Some(expected_crc) = expected_crc {
            verify_crc64(true, resp.headers.crc64, expected_crc)?;
        }
        Ok(resp)
    }

    /// 上传对象
    ///
    /// 对应 COS API: PUT Object
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/7749>
    ///
    /// 可通过 [`ObjectPutOptions::return_body`] 携带
    /// [ReturnBody](https://cloud.tencent.com/document/product/436/97529)；成功时
    /// [`ObjectPutResponse::return_body`] 为 JSON，HTTP 203 表示上传成功但 ReturnBody 失败。
    ///
    /// 当 [`CosConfig::enable_crc`](crate::CosConfig::enable_crc) 为 `true` 时，会将本地
    /// CRC64 与响应头 `x-cos-hash-crc64ecma` 比对。
    pub async fn put(
        &self,
        key: impl Into<String>,
        data: impl Into<Bytes>,
        opt: Option<ObjectPutOptions>,
    ) -> CosResult<CosResponse<ObjectPutResponse>> {
        let data = data.into();
        let local_crc = self.client.config.enable_crc.then(|| cal_crc64(&data));

        let url = self.client.make_bucket_url(&key.into())?;
        let mut request = self.client.build_request(url, Method::PUT, opt.as_ref())?;
        request.body = Some(data);
        let resp = self.client.execute(request).await?;
        if let Some(local_crc) = local_crc {
            verify_crc64(true, resp.headers.crc64, local_crc)?;
        }
        Ok(resp)
    }

    /// 流式上传本地文件
    ///
    /// 对应 COS API: PUT Object
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/7749>
    ///
    /// 以流式方式边读边传，不会把整个文件读入内存，适合大文件。会根据文件大小自动
    /// 设置 `Content-Length`。
    ///
    /// 注意：流式请求体无法重放，因此此方法**不参与重试**（与 [`put`](Self::put) 不同）。
    ///
    /// 当 [`CosConfig::enable_crc`](crate::CosConfig::enable_crc) 为 `true` 时，会边读边算
    /// 本地文件 CRC64，上传后再与响应头比对（仅读一次磁盘）。
    pub async fn put_file(
        &self,
        key: impl Into<String>,
        local_path: impl AsRef<Path>,
        opt: Option<ObjectPutOptions>,
    ) -> CosResult<CosResponse<ObjectPutResponse>> {
        let local_path = local_path.as_ref();
        let file = tokio::fs::File::open(local_path)
            .await
            .map_err(CosError::Io)?;
        let len = file.metadata().await.map_err(CosError::Io)?.len();

        let crc_hasher = self
            .client
            .config
            .enable_crc
            .then(|| Arc::new(Mutex::new(Some(Crc64Hasher::new()))));

        let stream = tokio_util::io::ReaderStream::with_capacity(file, 256 * 1024);
        let body = if let Some(hasher_slot) = crc_hasher.clone() {
            reqwest::Body::wrap_stream(stream.map(move |chunk| {
                if let Ok(bytes) = &chunk
                    && let Some(hasher) = hasher_slot
                        .lock()
                        .unwrap_or_else(|p| p.into_inner())
                        .as_mut()
                {
                    hasher.update(bytes);
                }
                chunk
            }))
        } else {
            reqwest::Body::wrap_stream(stream)
        };

        let url = self.client.make_bucket_url(&key.into())?;
        let mut parts = RequestParts::from_options(opt.as_ref())?;
        parts.insert_header("content-length", &len)?;

        let request = CosRequest::builder()
            .url(url)
            .method(Method::PUT)
            .headers(parts.headers)
            .query(parts.query)
            .stream(body)
            .build();

        let resp = self.client.execute_streaming(request).await?;
        if let Some(hasher_slot) = crc_hasher
            && let Some(hasher) = hasher_slot.lock().unwrap_or_else(|p| p.into_inner()).take()
        {
            verify_crc64(true, resp.headers.crc64, hasher.finalize())?;
        }
        Ok(resp)
    }

    /// HEAD Object 接口请求可以判断指定对象是否存在和有权限，并在指定对象可访问时获取其元数据。
    /// 该 API 的请求者需要对目标对象有读取权限，或者目标对象向所有人开放了读取权限（公有读）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/7745>
    pub async fn head(
        &self,
        key: impl Into<String>,
        opts: Option<ObjectHeadOptions>,
    ) -> CosResult<CosResponse<ObjectHeadResponse>> {
        let url = self.client.make_bucket_url(&key.into())?;
        let request = self
            .client
            .build_request(url, Method::HEAD, opts.as_ref())?;
        self.client.execute(request).await
    }

    /// 判断对象是否存在
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/7745>
    pub async fn is_exist(
        &self,
        key: impl Into<String>,
        opts: Option<ObjectHeadOptions>,
    ) -> CosResult<bool> {
        match self.head(key, opts).await {
            Ok(_) => Ok(true),
            Err(CosError::Server(ref resp)) if resp.status_code == 404 => Ok(false),
            Err(e) => Err(e),
        }
    }

    /// DELETE Object 接口请求可以删除一个指定的对象（Object）。该 API 的请求者需要对存储桶有写入权限。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/7743>
    ///
    /// Rapid 目录递归删除见 [`ObjectDeleteOptions::delete_recursive`]
    ///（[文档](https://cloud.tencent.com/document/product/436/139730)）。
    pub async fn delete(
        &self,
        key: impl Into<String>,
        opt: Option<ObjectDeleteOptions>,
    ) -> CosResult<CosResponse<ObjectDeleteResponse>> {
        let url = self.client.make_bucket_url(&key.into())?;
        let request = self
            .client
            .build_request(url, Method::DELETE, opt.as_ref())?;
        self.client.execute(request).await
    }

    /// RenameObject：同桶内原子重命名对象（仅 Rapid）
    ///
    /// 对应 COS API: RenameObject
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/139754>
    ///
    /// `source_key` 与 `dest_key` 类型须一致（均以 `/` 结尾表示目录对象，否则为文件对象）。
    /// SDK 会将源键编码后写入 `x-cos-rename-source`。
    pub async fn rename(
        &self,
        dest_key: impl Into<String>,
        source_key: impl Into<String>,
        opt: Option<ObjectRenameOptions>,
    ) -> CosResult<CosResponse<()>> {
        let url = self.client.make_bucket_url(&dest_key.into())?;
        let source = source_key.into();
        let rename_source = format!("/{}", url_encode_path(source.trim_start_matches('/')));

        let mut parts = RequestParts::from_options(opt.as_ref())?;
        parts.insert_header("x-cos-rename-source", &rename_source)?;

        let request = CosRequest::builder()
            .url(url)
            .method(Method::PUT)
            .headers(parts.headers)
            .query(parts.query)
            .maybe_body(parts.body)
            .build();

        self.client.execute(request).await
    }

    /// 创建软链接（PUT Symlink）
    ///
    /// 对应 COS API: PUT Symlink
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/109082>
    ///
    /// `key` 为软链接对象键；`target` 为同桶内源对象的存储路径（写入
    /// `x-cos-symlink-target`，SDK 会按 COS 规范做 URL 编码）。
    /// 创建时不检查源对象是否存在或是否可访问。软链接只能为标准存储。
    pub async fn put_symlink(
        &self,
        key: impl Into<String>,
        target: impl Into<String>,
        opt: Option<ObjectPutSymlinkOptions>,
    ) -> CosResult<CosResponse<ObjectPutSymlinkResponse>> {
        let target = target.into();
        ensure_non_empty_str(&target, "symlink_target")?;

        let mut url = self.client.make_bucket_url(&key.into())?;
        url.query_pairs_mut().append_key_only("symlink");

        let mut parts = RequestParts::from_options(opt.as_ref())?;
        parts.insert_header("x-cos-symlink-target", &url_encode(&target))?;

        let request = CosRequest::builder()
            .url(url)
            .method(Method::PUT)
            .headers(parts.headers)
            .query(parts.query)
            .maybe_body(parts.body)
            .build();

        self.client.execute(request).await
    }

    /// 获取软链接本身（GET Symlink）
    ///
    /// 对应 COS API: GET Symlink
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/109082>
    ///
    /// 返回响应头中的源对象路径 [`ObjectGetSymlinkResponse::symlink_target`]。
    /// 通过软链接下载源文件内容请使用普通 [`get`](Self::get) / [`head`](Self::head)。
    pub async fn get_symlink(
        &self,
        key: impl Into<String>,
        opt: Option<ObjectGetSymlinkOptions>,
    ) -> CosResult<CosResponse<ObjectGetSymlinkResponse>> {
        let mut url = self.client.make_bucket_url(&key.into())?;
        url.query_pairs_mut().append_key_only("symlink");

        let request = self.client.build_request(url, Method::GET, opt.as_ref())?;
        self.client.execute(request).await
    }

    /// 使用客户端当前凭证生成预签名 URL
    ///
    /// 官方文档：
    /// - [生成预签名 URL](https://cloud.tencent.com/document/product/436/35153)
    /// - [预签名授权下载](https://cloud.tencent.com/document/product/436/14116)
    ///
    /// 使用 [`CosClient`](crate::CosClient) 当前凭证与已配置的 `bucket_url`。
    /// 临时密钥会自动附带 `x-cos-security-token`。
    /// Rapid CreateSession 场景请使用 [`get_session_presigned_url`](Self::get_session_presigned_url)。
    ///
    /// # Arguments
    /// * `method` - HTTP 方法，例如 `GET` / `PUT` / `HEAD` / `DELETE`
    /// * `object_key` - 对象键
    /// * `expire` - 签名有效期
    /// * `opt` - 额外查询参数、签名头等
    pub fn get_presigned_url(
        &self,
        method: &str,
        object_key: &str,
        expire: Duration,
        opt: Option<&PresignedURLOptions>,
    ) -> CosResult<String> {
        ensure_non_empty_str(method, "method")?;
        ensure_non_empty_str(object_key, "object_key")?;
        let credential = self.client.credential()?;
        self.presign_url(&credential, method, object_key, expire, opt)
    }

    /// 使用 Rapid CreateSession 临时凭证生成预签名 URL
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/139738>
    ///
    /// `credentials` 通常来自 [`CreateSessionResult`](crate::bucket::CreateSessionResult)；
    /// 底层复用 [`crate::get_presigned_url`]，会自动附带 `x-cos-security-token`。
    /// 使用客户端自身凭证时请调用 [`get_presigned_url`](Self::get_presigned_url)。
    pub fn get_session_presigned_url(
        &self,
        credentials: &Credential,
        method: &str,
        object_key: &str,
        expire: Duration,
        opt: Option<&PresignedURLOptions>,
    ) -> CosResult<String> {
        self.presign_url(credentials, method, object_key, expire, opt)
    }

    fn presign_url(
        &self,
        credentials: &Credential,
        method: &str,
        object_key: &str,
        expire: Duration,
        opt: Option<&PresignedURLOptions>,
    ) -> CosResult<String> {
        let base = self.client.bucket_url()?;
        let base_url = base.as_str().trim_end_matches('/');
        Ok(get_presigned_url(
            credentials,
            method,
            base_url,
            object_key,
            expire,
            opt,
        ))
    }

    /// 批量删除对象
    ///
    /// 对应 COS API: DELETE Multiple Objects
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/8289>
    ///
    /// 单次请求最多删除 1000 个对象。Quiet 模式下响应仅包含删除失败的对象；
    /// Verbose 模式（默认）包含每个对象的删除结果。
    ///
    /// SDK 会自动计算并设置 `Content-MD5` 请求头。
    pub async fn delete_multiple(
        &self,
        req: DeleteMultipleObjectsRequest,
    ) -> CosResult<CosResponse<DeleteMultipleObjectsResult>> {
        req.validate()?;

        let mut url = self.client.bucket_url()?.clone();
        url.query_pairs_mut().append_key_only("delete");

        let mut parts = RequestParts::default();
        parts.set_xml_body(&req)?;
        let content_md5 = md5_base64(parts.body.as_deref().unwrap_or_default());
        parts.insert_header("content-md5", &content_md5)?;

        let request = CosRequest::builder()
            .url(url)
            .method(Method::POST)
            .headers(parts.headers)
            .query(parts.query)
            .maybe_body(parts.body)
            .build();

        self.client.execute(request).await
    }

    /// 获取对象锁定保留配置
    ///
    /// 对应 COS API: GET Object Retention
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/55292>
    pub async fn get_retention(
        &self,
        key: impl Into<String>,
    ) -> CosResult<CosResponse<ObjectRetention>> {
        let mut url = self.client.make_bucket_url(&key.into())?;
        url.query_pairs_mut().append_key_only("retention");
        let request = self.client.simple_request(url, Method::GET);
        self.client.execute(request).await
    }

    /// 设置对象锁定保留配置
    ///
    /// 对应 COS API: PUT Object Retention
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/95768>
    ///
    /// 存储桶须已开启对象锁定；`mode` 仅支持 `COMPLIANCE`。
    pub async fn put_retention(
        &self,
        key: impl Into<String>,
        retention: ObjectRetention,
    ) -> CosResult<CosResponse<()>> {
        retention.validate()?;

        let mut url = self.client.make_bucket_url(&key.into())?;
        url.query_pairs_mut().append_key_only("retention");

        let mut parts = RequestParts::default();
        parts.set_xml_body(&retention)?;

        let request = CosRequest::builder()
            .url(url)
            .method(Method::PUT)
            .headers(parts.headers)
            .query(parts.query)
            .maybe_body(parts.body)
            .build();

        self.client.execute(request).await
    }

    /// 恢复归档 / 深度归档 / 智能分层归档层对象
    ///
    /// 对应 COS API: POST Object restore
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/12633>
    ///
    /// 对归档存储或深度归档存储对象发起恢复（解冻），生成临时可读副本；
    /// 也可用于恢复智能分层存储归档层或深度归档层对象（恢复后直接回到标准层，无需指定 `days`）。
    ///
    /// SDK 会自动计算并设置 `Content-MD5` 请求头。成功时通常返回 HTTP 202。
    ///
    /// # Arguments
    /// * `key` - 对象键
    /// * `req` - 恢复参数（天数、取回模式）
    /// * `version_id` - 启用版本控制时指定要恢复的版本；不指定则恢复最新版本
    pub async fn restore(
        &self,
        key: impl Into<String>,
        req: RestoreObjectRequest,
        version_id: Option<String>,
    ) -> CosResult<CosResponse<()>> {
        req.validate()?;

        let mut url = self.client.make_bucket_url(&key.into())?;
        url.query_pairs_mut().append_key_only("restore");
        if let Some(version_id) = version_id {
            url.query_pairs_mut().append_pair("versionId", &version_id);
        }

        let mut parts = RequestParts::default();
        parts.set_xml_body(&req)?;
        let content_md5 = md5_base64(parts.body.as_deref().unwrap_or_default());
        parts.insert_header("content-md5", &content_md5)?;

        let request = CosRequest::builder()
            .url(url)
            .method(Method::POST)
            .headers(parts.headers)
            .query(parts.query)
            .maybe_body(parts.body)
            .build();

        self.client.execute(request).await
    }

    /// CORS 预检请求
    ///
    /// 对应 COS API: OPTIONS Object
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/8288>
    ///
    /// 用于跨域资源共享（CORS）的预检（Preflight）请求。当浏览器发起 CORS 请求时，
    /// 浏览器会判断是否有必要发起预检请求并自动发出。预检请求**不携带 Authorization
    /// 签名**。
    ///
    /// 如果指定存储桶存在 CORS 配置且预检条件符合，COS 正常返回，允许浏览器继续
    /// CORS 请求；否则返回 HTTP 403 Forbidden。
    pub async fn options(
        &self,
        key: impl Into<String>,
        opts: OptionsObjectOptions,
    ) -> CosResult<CosResponse<OptionsObjectResponse>> {
        let url = self.client.make_bucket_url(&key.into())?;
        let request = self
            .client
            .build_request(url, Method::OPTIONS, Some(&opts))?;

        CosResponse::parse(self.client.send_unsigned(&request).await?).await
    }

    /// 复制对象
    ///
    /// 对应 COS API: PUT Object - Copy
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/10881>
    ///
    /// 创建一个已存在 COS 的对象的副本，即将一个对象从源路径复制到目标路径。
    /// 建议对象大小为 1MB \~ 5GB，超过 5GB 的对象请使用分块复制 Upload Part - Copy。
    ///
    /// # Arguments
    /// * `key` - 目标对象键
    /// * `copy_source` - 源对象 URL（不含 `https://`），格式：
    ///   `<BucketName-APPID>.cos.<Region>.myqcloud.com/<SourceObjectKey>`，
    ///   对象键需 URL 编码，可通过 `?versionId=<ID>` 指定版本
    /// * `opt` - 可选的复制选项（元数据指令、条件复制、ACL、SSE 等）
    pub async fn copy(
        &self,
        key: impl Into<String>,
        copy_source: impl Into<String>,
        opt: Option<ObjectCopyOptions>,
    ) -> CosResult<CosResponse<CopyObjectResult>> {
        let url = self.client.make_bucket_url(&key.into())?;
        let mut request = self.client.build_request(url, Method::PUT, opt.as_ref())?;
        let headers = request.headers.get_or_insert_with(http::HeaderMap::new);
        headers.insert(
            "x-cos-copy-source",
            copy_source
                .into()
                .parse()
                .map_err(|e| CosError::InvalidConfig(format!("invalid x-cos-copy-source: {e}")))?,
        );
        self.client.execute(request).await
    }

    /// 表单上传对象
    ///
    /// 对应 COS API: POST Object
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/14690>
    ///
    /// 以 HTML 表单（multipart/form-data）形式上传不超过 5GB 的对象。
    /// POST Object 使用独立的 policy 签名方式（非 Authorization 头部签名）。
    ///
    /// # Arguments
    /// * `key` - 对象键，支持 `${filename}` 占位符（会被实际文件名替换）
    /// * `data` - 对象内容
    /// * `filename` - 文件名（用于 multipart 中 file 字段的 filename）
    /// * `opt` - 可选的上传选项
    ///
    /// 当 [`CosConfig::enable_crc`](crate::CosConfig::enable_crc) 为 `true` 时，会将本地
    /// CRC64 与响应头 `x-cos-hash-crc64ecma` 比对。
    ///
    /// Policy 会约束当前桶名（可从标准 COS / Rapid Host 解析时）和 `key`。
    ///
    /// 若设置了 [`PostObjectOptions::success_action_redirect`]，成功时返回 HTTP 303，
    /// [`CosResponse::status_code`] 为 303，[`PostObjectResponse::location`] 为重定向 URL。
    pub async fn post(
        &self,
        key: impl Into<String>,
        data: impl Into<Bytes>,
        filename: impl Into<String>,
        opt: Option<PostObjectOptions>,
    ) -> CosResult<CosResponse<PostObjectResponse>> {
        let key = key.into();
        let filename = filename.into();
        let data: Bytes = data.into();
        let local_crc = self.client.config.enable_crc.then(|| cal_crc64(&data));
        let parts = RequestParts::from_options(opt.as_ref())?;
        let form_fields = parts.form;
        let bucket = post_policy_bucket(self.client)?;

        let url = self.client.bucket_url()?.clone();
        let resp = self
            .client
            .send_post_form(url, {
                let key = key.clone();
                let filename = filename.clone();
                let data = data.clone();
                let form_fields = form_fields.clone();
                let bucket = bucket.clone();
                move |credential, auth_time| {
                    let key = key.clone();
                    let filename = filename.clone();
                    let data = data.clone();
                    let form_fields = form_fields.clone();
                    let bucket = bucket.clone();
                    async move {
                        let file_part = post_bytes_part(data, filename);
                        build_post_object_form(
                            &key,
                            file_part,
                            &form_fields,
                            &credential,
                            &auth_time,
                            bucket.as_deref(),
                        )
                    }
                }
            })
            .await?;

        let resp = CosResponse::parse_post_object(resp).await?;
        if let Some(local_crc) = local_crc {
            verify_crc64(true, resp.headers.crc64, local_crc)?;
        }
        Ok(resp)
    }

    /// 以流式方式用 POST Object 上传本地文件
    ///
    /// 对应 COS API: POST Object
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/14690>
    ///
    /// 不会把整个文件读入内存。每次重试都会重新打开文件并重建表单。
    /// multipart 中的 `filename` 取本地路径的文件名；若路径没有文件名则使用对象键。
    ///
    /// 当 [`CosConfig::enable_crc`](crate::CosConfig::enable_crc) 为 `true` 时，会先计算
    /// 本地文件 CRC64，上传后再与响应头比对。
    pub async fn post_file(
        &self,
        key: impl Into<String>,
        local_path: impl AsRef<Path>,
        opt: Option<PostObjectOptions>,
    ) -> CosResult<CosResponse<PostObjectResponse>> {
        let key = key.into();
        let local_path = local_path.as_ref().to_path_buf();
        let filename = local_path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| key.clone());
        let local_crc = if self.client.config.enable_crc {
            Some(cal_crc64_file(&local_path).await.map_err(CosError::Io)?)
        } else {
            None
        };
        let parts = RequestParts::from_options(opt.as_ref())?;
        let form_fields = parts.form;
        let bucket = post_policy_bucket(self.client)?;

        let url = self.client.bucket_url()?.clone();
        let resp = self
            .client
            .send_post_form(url, {
                let key = key.clone();
                let filename = filename.clone();
                let local_path = local_path.clone();
                let form_fields = form_fields.clone();
                let bucket = bucket.clone();
                move |credential, auth_time| {
                    let key = key.clone();
                    let filename = filename.clone();
                    let local_path = local_path.clone();
                    let form_fields = form_fields.clone();
                    let bucket = bucket.clone();
                    async move {
                        let file_part = post_path_part(&local_path, filename).await?;
                        build_post_object_form(
                            &key,
                            file_part,
                            &form_fields,
                            &credential,
                            &auth_time,
                            bucket.as_deref(),
                        )
                    }
                }
            })
            .await?;

        let resp = CosResponse::parse_post_object(resp).await?;
        if let Some(local_crc) = local_crc {
            verify_crc64(true, resp.headers.crc64, local_crc)?;
        }
        Ok(resp)
    }
}

impl<'a> ObjectService<'a> {
    async fn append_expected_crc(&self, key: &str, position: u64, data: &[u8]) -> Option<u64> {
        if !self.client.config.enable_crc {
            return None;
        }
        let chunk_crc = cal_crc64(data);
        if position == 0 {
            return Some(chunk_crc);
        }
        let head = self.head(key, None).await.ok()?;
        head.headers
            .crc64
            .map(|prev| crc64_combine(prev, chunk_crc, data.len() as u64))
    }

    async fn recover_append_conflict(
        &self,
        key: &str,
        expected_len: u64,
        expected_crc: Option<u64>,
        original: CosError,
    ) -> CosResult<CosResponse<ObjectAppendResponse>> {
        let Ok(head) = self.head(key, None).await else {
            return Err(original);
        };
        if head.headers.content_length != Some(expected_len) {
            return Err(original);
        }
        if let Some(expected_crc) = expected_crc
            && head.headers.crc64.is_some()
        {
            verify_crc64(true, head.headers.crc64, expected_crc)?;
        }
        Ok(CosResponse {
            status_code: 200,
            headers: head.headers.clone(),
            data: ObjectAppendResponse {
                next_append_position: Some(expected_len),
                etag: head.headers.etag.clone(),
            },
        })
    }
}

fn is_append_conflict(err: &CosError) -> bool {
    matches!(err, CosError::Server(resp) if resp.status_code == 409)
}

fn post_bytes_part(data: Bytes, filename: String) -> reqwest::multipart::Part {
    let len = data.len() as u64;
    reqwest::multipart::Part::stream_with_length(reqwest::Body::from(data), len).file_name(filename)
}

async fn post_path_part(path: &Path, filename: String) -> CosResult<reqwest::multipart::Part> {
    let file = tokio::fs::File::open(path).await.map_err(CosError::Io)?;
    let len = file.metadata().await.map_err(CosError::Io)?.len();
    let stream = tokio_util::io::ReaderStream::with_capacity(file, 256 * 1024);
    Ok(
        reqwest::multipart::Part::stream_with_length(reqwest::Body::wrap_stream(stream), len)
            .file_name(filename),
    )
}

fn build_post_object_form(
    key: &str,
    file_part: reqwest::multipart::Part,
    form_fields: &BTreeMap<String, String>,
    credential: &Credential,
    auth_time: &crate::AuthTime,
    bucket: Option<&str>,
) -> CosResult<reqwest::multipart::Form> {
    let auth = build_post_object_auth(credential, auth_time, form_fields, bucket, key)?;

    let mut form = reqwest::multipart::Form::new().text("key", key.to_string());
    for (name, value) in auth.fields {
        form = form.text(name, value);
    }
    for (name, value) in form_fields {
        form = form.text(name.clone(), value.clone());
    }
    Ok(form.part("file", file_part))
}

/// 从标准 COS / Rapid Host 解析桶名，供 POST policy 约束 `bucket`。
/// 自定义域名无法解析时返回 `None`，此时 policy 仍约束 `key`。
fn post_policy_bucket(client: &crate::CosClient) -> CosResult<Option<String>> {
    let host = client
        .bucket_url()?
        .host_str()
        .ok_or_else(|| CosError::InvalidConfig("bucket_url missing host".into()))?;
    Ok(parse_bucket_name_from_cos_host(host))
}

fn parse_bucket_name_from_cos_host(host: &str) -> Option<String> {
    let host = host.split(':').next().unwrap_or(host);
    let parts: Vec<&str> = host.split('.').collect();
    if parts.len() < 5 {
        return None;
    }
    if !matches!(
        parts[1],
        "cos" | "cosrapid" | "cos-internal" | "cos-website"
    ) {
        return None;
    }
    let domain = parts[3..].join(".");
    if domain != "myqcloud.com" && domain != "tencentcos.cn" {
        return None;
    }
    Some(parts[0].to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_bucket_name_from_cos_host() {
        assert_eq!(
            parse_bucket_name_from_cos_host(
                "examplebucket-1250000000.cos.ap-guangzhou.myqcloud.com"
            )
            .as_deref(),
            Some("examplebucket-1250000000")
        );
        assert_eq!(
            parse_bucket_name_from_cos_host(
                "examplebucket-x--1250000000.cosrapid.ap-shanghai.myqcloud.com"
            )
            .as_deref(),
            Some("examplebucket-x--1250000000")
        );
        assert!(parse_bucket_name_from_cos_host("cdn.example.com").is_none());
    }

    fn test_client(credential: Credential) -> crate::CosClient {
        crate::CosClient::builder()
            .credential(credential)
            .base_url(
                crate::BaseUrl::from_bucket_info(
                    "examplebucket-1250000000",
                    crate::Region::Guangzhou,
                    true,
                )
                .unwrap(),
            )
            .build()
            .unwrap()
    }

    #[test]
    fn test_get_object_url_builds_unsigned_url() {
        let client = test_client(Credential::new("AKID_TEST", "SECRET_TEST"));
        let url = client.object().get_object_url("dir/file.txt").unwrap();
        assert_eq!(
            url.as_str(),
            "https://examplebucket-1250000000.cos.ap-guangzhou.myqcloud.com/dir/file.txt"
        );
    }

    #[test]
    fn test_get_presigned_url_uses_client_credential() {
        let client = test_client(Credential::new("AKID_TEST", "SECRET_TEST"));
        let url = client
            .object()
            .get_presigned_url("GET", "dir/file.txt", Duration::from_secs(3600), None)
            .unwrap();
        assert!(url.starts_with(
            "https://examplebucket-1250000000.cos.ap-guangzhou.myqcloud.com/dir/file.txt?"
        ));
        assert!(url.contains("q-ak=AKID_TEST"));
        assert!(url.contains("q-signature="));
        assert!(!url.contains("x-cos-security-token="));
    }

    #[test]
    fn test_get_presigned_url_includes_session_token() {
        let cred = Credential::builder()
            .secret_id("AKID_TMP")
            .secret_key("SECRET_TMP")
            .token("SESSION_TOKEN")
            .build();
        let client = test_client(cred);
        let url = client
            .object()
            .get_presigned_url("PUT", "upload.bin", Duration::from_secs(120), None)
            .unwrap();
        assert!(url.contains("q-ak=AKID_TMP"));
        assert!(url.contains("x-cos-security-token=SESSION_TOKEN"));
    }

    #[test]
    fn test_get_presigned_url_rejects_empty_key() {
        let client = test_client(Credential::new("AKID_TEST", "SECRET_TEST"));
        let err = client
            .object()
            .get_presigned_url("GET", "", Duration::from_secs(60), None)
            .unwrap_err();
        assert!(err.to_string().contains("object_key"));
    }
}
