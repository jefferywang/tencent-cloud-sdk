use bytes::Bytes;
use futures_util::StreamExt;
use http::Method;
use reqwest::Response;
use tokio::io::AsyncWriteExt;

use crate::{
    CosError, CosRequest, CosResponse, CosResult, ErrorResponse, RequestParts,
    helper::{get_content_length, get_crc64, get_etag, get_request_id},
    object::{ObjectGetOptions, ObjectPutOptions, ObjectService},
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
        let RequestParts {
            headers,
            query,
            body,
        } = RequestParts::from_options(opt.as_ref())?;

        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(headers)
            .query(&query)
            .maybe_body(body)
            .build();

        let resp = self.client.send(&request).await?;
        if !resp.status().is_success() {
            return Err(ErrorResponse::from_response(resp).await);
        }
        Ok(resp)
    }

    /// 下载对象到本地文件（流式写入）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/7753>
    pub async fn get_to_file(
        &self,
        key: impl Into<String>,
        local_path: impl Into<String>,
        opt: Option<ObjectGetOptions>,
    ) -> CosResult<CosResponse<()>> {
        let resp = self.get(key, opt).await?;
        let status_code = resp.status().as_u16();
        let resp_headers = resp.headers().clone();

        // 流式写入文件
        let mut file = tokio::fs::File::create(local_path.into())
            .await
            .map_err(CosError::Io)?;
        let mut stream = resp.bytes_stream();
        while let Some(chunk) = stream.next().await {
            let chunk = chunk.map_err(CosError::Http)?;
            file.write_all(&chunk).await.map_err(CosError::Io)?;
        }
        file.flush().await.map_err(CosError::Io)?;

        Ok(CosResponse {
            data: (),
            status_code,
            request_id: get_request_id(&resp_headers),
            content_length: get_content_length(&resp_headers),
            etag: get_etag(&resp_headers),
            crc64: get_crc64(&resp_headers),
        })
    }

    /// 上传对象
    ///
    /// 对应 COS API: PUT Object
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/7749>
    pub async fn put(
        &self,
        key: impl Into<String>,
        data: Bytes,
        opt: Option<ObjectPutOptions>,
    ) -> CosResult<CosResponse<()>> {
        let url = self.client.make_bucket_url(&key.into())?;

        let RequestParts {
            headers,
            query,
            body: _,
        } = RequestParts::from_options(opt.as_ref())?;

        let request = CosRequest::builder()
            .url(url)
            .method(Method::PUT)
            .headers(headers)
            .query(&query)
            .body(data)
            .build();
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
        local_path: &str,
        opt: Option<ObjectPutOptions>,
    ) -> CosResult<CosResponse<()>> {
        let file = tokio::fs::File::open(local_path)
            .await
            .map_err(CosError::Io)?;
        // 流式 body 长度未知，必须显式提供 Content-Length，否则 COS 简单上传会失败。
        let len = file.metadata().await.map_err(CosError::Io)?.len();
        let stream = tokio_util::io::ReaderStream::new(file);
        let body = reqwest::Body::wrap_stream(stream);

        let mut opt = opt.unwrap_or_default();
        opt.content_length = Some(len);

        let url = self.client.make_bucket_url(&key.into())?;
        let RequestParts {
            headers,
            query,
            body: _,
        } = RequestParts::from_options(Some(&opt))?;

        let request = CosRequest::builder()
            .url(url)
            .method(Method::PUT)
            .headers(headers)
            .query(&query)
            .stream(body)
            .build();

        self.client.execute_empty_streaming(request).await
    }
}
