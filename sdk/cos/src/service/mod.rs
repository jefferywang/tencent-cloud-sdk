mod models;
use http::Method;
pub use models::*;
use url::Url;

use crate::{CosClient, CosRequest, CosResponse, CosResult, RequestParts};

/// Service 服务 - 提供账号级别的 API
///
/// 通过 `client.service()` 获取
pub struct ServiceService<'a> {
    pub(crate) client: &'a CosClient,
}

impl<'a> ServiceService<'a> {
    /// 获取该账号下所有存储桶列表
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/8291>
    pub async fn get(
        &self,
        opt: Option<ServiceGetOptions>,
    ) -> CosResult<CosResponse<ServiceGetResult>> {
        let url = Url::parse(self.client.service_url())?;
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

        self.client.execute(request).await
    }
}
