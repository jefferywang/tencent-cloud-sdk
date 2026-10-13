use futures_util::StreamExt;
use http::Method;
use reqwest::Response;
use tokio::io::AsyncWriteExt;
use url::Url;

use crate::{
    CosError, CosRequest, CosResponse, CosResult, ErrorResponse, RequestParts,
    helper::{get_content_length, get_crc64, get_etag, get_request_id},
    object::{ObjectGetOptions, ObjectService},
};

impl<'a> ObjectService<'a> {
    /// 下载对象（流式）
    ///
    /// 对应 COS API: GET Object
    ///
    /// 返回完整的 HTTP 响应，调用方可以流式读取 body
    pub async fn get(
        &self,
        key: impl Into<String>,
        opt: Option<ObjectGetOptions>,
    ) -> CosResult<Response> {
        let url = self.client.make_bucket_url(&key.into())?;
        let url = Url::parse(&url)?;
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
}
