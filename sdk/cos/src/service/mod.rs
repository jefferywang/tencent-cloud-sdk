//! 账号（Service）级 API
//!
//! 通过 [`CosClient::service`](crate::CosClient::service) 获取。默认走
//! `service.cos.myqcloud.com`，一般无需额外配置 `bucket_url`。
//!
//! # 能力清单
//!
//! | 方法 | 说明 |
//! |------|------|
//! | [`ServiceService::get`] | 列出账号下的存储桶 |
//!
//! # 简单用法
//!
//! ```no_run
//! use tencent_cloud_common::Credential;
//! use tencent_cloud_cos::service::ServiceGetOptions;
//! use tencent_cloud_cos::{BaseUrl, CosClient};
//!
//! # async fn example() -> tencent_cloud_cos::CosResult<()> {
//! let client = CosClient::builder()
//!     .credential(
//!         Credential::builder()
//!             .secret_id("AKIDxxxxxxxx")
//!             .secret_key("xxxxxxxx")
//!             .build(),
//!     )
//!     .base_url(BaseUrl::service_only(true))
//!     .build()?;
//!
//! let resp = client
//!     .service()
//!     .get(Some(ServiceGetOptions::builder().region("ap-shanghai").build()))
//!     .await?;
//! for bucket in &resp.data.buckets.bucket {
//!     println!("{}", bucket.name);
//! }
//! # Ok(())
//! # }
//! ```
//!
//! 官方文档：<https://cloud.tencent.com/document/product/436/8291>

mod models;
use http::Method;
pub use models::*;

use crate::{CosClient, CosResponse, CosResult};

/// 账号级服务
///
/// 通过 [`CosClient::service`](crate::CosClient::service) 获取。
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
