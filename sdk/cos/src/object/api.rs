use std::path::Path;

use bytes::Bytes;
use futures_util::StreamExt;
use http::Method;
use reqwest::Response;
use tokio::io::AsyncWriteExt;
use url::Url;

use crate::{
    CosError, CosRequest, CosResponse, CosResult, FromResponseHeaders, RequestParts, ResponseMeta,
    ensure_success,
    object::{
        CopyObjectResult, ObjectCopyOptions, ObjectDeleteResponse, ObjectGetOptions,
        ObjectHeadOptions, ObjectHeadResponse, ObjectPutOptions, ObjectService,
        OptionsObjectOptions, OptionsObjectResponse, detect_sse,
    },
};

impl<'a> ObjectService<'a> {
    /// 下载对象（流式）
    ///
    /// 对应 COS API: GET Object
    ///
    /// 官方文档: <https://cloud.tencent.com/document/product/436/7753>
    ///
    /// 返回完整的 HTTP 响应，调用方可以流式读取 body
    pub async fn get(
        &self,
        key: impl Into<String>,
        opt: Option<ObjectGetOptions>,
    ) -> CosResult<Response> {
        let url = self.client.make_bucket_url(&key.into())?;
        let request = self.client.build_request(url, Method::GET, opt.as_ref())?;

        let resp = self.client.send(&request).await?;
        ensure_success(resp).await
    }

    /// 下载对象到本地文件（流式写入）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/7753>
    pub async fn get_to_file(
        &self,
        key: impl Into<String>,
        local_path: impl AsRef<Path>,
        opt: Option<ObjectGetOptions>,
    ) -> CosResult<CosResponse<()>> {
        let resp = self.get(key, opt).await?;
        let status_code = resp.status().as_u16();
        let resp_headers = resp.headers().clone();

        // 流式写入文件
        let mut file = tokio::fs::File::create(local_path.as_ref())
            .await
            .map_err(CosError::Io)?;
        let mut stream = resp.bytes_stream();
        while let Some(chunk) = stream.next().await {
            let chunk = chunk.map_err(CosError::Http)?;
            file.write_all(&chunk).await.map_err(CosError::Io)?;
        }
        file.flush().await.map_err(CosError::Io)?;

        CosResponse::from_header_map(status_code, &resp_headers)
    }

    /// 获取对象 URL（不包含签名）
    pub async fn get_object_url(&self, key: impl Into<String>) -> CosResult<Url> {
        let url = self.client.make_bucket_url(&key.into())?;
        Ok(url)
    }

    /// 上传对象
    ///
    /// 对应 COS API: PUT Object
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/7749>
    pub async fn put(
        &self,
        key: impl Into<String>,
        data: impl Into<Bytes>,
        opt: Option<ObjectPutOptions>,
    ) -> CosResult<CosResponse<()>> {
        let url = self.client.make_bucket_url(&key.into())?;
        let mut request = self.client.build_request(url, Method::PUT, opt.as_ref())?;
        request.body = Some(data.into());
        self.client.execute_empty(request).await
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
    pub async fn put_file(
        &self,
        key: impl Into<String>,
        local_path: impl AsRef<Path>,
        opt: Option<ObjectPutOptions>,
    ) -> CosResult<CosResponse<()>> {
        let local_path = local_path.as_ref();
        let file = tokio::fs::File::open(local_path)
            .await
            .map_err(CosError::Io)?;
        let len = file.metadata().await.map_err(CosError::Io)?.len();
        let stream = tokio_util::io::ReaderStream::new(file);
        let body = reqwest::Body::wrap_stream(stream);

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

        self.client.execute_empty_streaming(request).await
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
        let resp = ensure_success(self.client.send(&request).await?).await?;
        let status_code = resp.status().as_u16();
        let meta = ResponseMeta::from_headers(resp.headers())?;
        let mut data = ObjectHeadResponse::from_headers(resp.headers())?;
        data.sse = detect_sse(resp.headers())?;
        Ok(CosResponse {
            data,
            status_code,
            headers: meta,
        })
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
    pub async fn delete(
        &self,
        key: impl Into<String>,
        version_id: Option<String>,
    ) -> CosResult<CosResponse<ObjectDeleteResponse>> {
        let mut url = self.client.make_bucket_url(&key.into())?;
        if let Some(version_id) = version_id {
            url.query_pairs_mut().append_pair("versionId", &version_id);
        }
        let request = self.client.simple_request(url, Method::DELETE);
        self.client.execute_headers(request).await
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

        let resp = ensure_success(self.client.send_unsigned(&request).await?).await?;
        let status_code = resp.status().as_u16();
        let meta = ResponseMeta::from_headers(resp.headers())?;
        let data = OptionsObjectResponse::from_headers(resp.headers())?;
        Ok(CosResponse {
            data,
            status_code,
            headers: meta,
        })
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
        // x-cos-copy-source 是必填头部，直接插入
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
}
