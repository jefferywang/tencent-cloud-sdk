//! 域名别名相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/1427/56194>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// CreateDomainAlias 创建域名别名
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/56183>
    pub async fn create_domain_alias(
        &self,
        request: crate::CreateDomainAliasRequest,
    ) -> SdkResult<SdkResponse<crate::CreateDomainAliasResponse>> {
        let req = new_sdk_request("CreateDomainAlias", request);
        self.execute(req).await
    }

    /// DeleteDomainAlias 删除域名别名
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/56177>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_domain_alias(
        &self,
        request: crate::DeleteDomainAliasRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteDomainAlias", request);
        self.execute_no_data(req).await
    }

    /// DescribeDomainAliasList 获取域名别名列表
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/65766>
    pub async fn describe_domain_alias_list(
        &self,
        request: crate::DescribeDomainAliasListRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDomainAliasListResponse>> {
        let req = new_sdk_request("DescribeDomainAliasList", request);
        self.execute(req).await
    }
}
