mod models;
use http::Method;
pub use models::*;

use crate::{CosClient, CosResponse, CosResult};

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
        let url = self.client.service_url().clone();
        let request = self.client.build_request(url, Method::GET, opt.as_ref())?;
        self.client.execute(request).await
    }
}
