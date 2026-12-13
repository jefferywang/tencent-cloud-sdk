//! 别称域名相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/1552/80731>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// CreateAliasDomain 创建别称域名。
    /// 该功能仅企业版套餐支持，并且该功能当前仍在内测中，如需使用，请[联系我们](https://cloud.tencent.com/online-service?from=connect-us)。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/81247>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn create_alias_domain(
        &self,
        request: crate::CreateAliasDomainRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("CreateAliasDomain", request);
        self.execute_no_data(req).await
    }

    /// DeleteAliasDomain 删除别称域名。
    /// 该功能仅企业版套餐支持，并且该功能当前仍在内测中，如需使用，请[联系我们](https://cloud.tencent.com/online-service?from=connect-us)。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/81246>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_alias_domain(
        &self,
        request: crate::DeleteAliasDomainRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteAliasDomain", request);
        self.execute_no_data(req).await
    }

    /// DescribeAliasDomains 查询别称域名信息列表。
    /// 该功能仅企业版套餐支持，并且该功能当前仍在内测中，如需使用，请[联系我们](https://cloud.tencent.com/online-service?from=connect-us)。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/81245>
    pub async fn describe_alias_domains(
        &self,
        request: crate::DescribeAliasDomainsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeAliasDomainsResponse>> {
        let req = new_sdk_request("DescribeAliasDomains", request);
        self.execute(req).await
    }

    /// ModifyAliasDomain 修改别称域名。
    /// 该功能仅企业版套餐支持，并且该功能当前仍在内测中，如需使用，请[联系我们](https://cloud.tencent.com/online-service?from=connect-us)。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/81244>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_alias_domain(
        &self,
        request: crate::ModifyAliasDomainRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyAliasDomain", request);
        self.execute_no_data(req).await
    }

    /// ModifyAliasDomainStatus 修改别称域名状态。
    /// 该功能仅企业版套餐支持，并且该功能当前仍在内测中，如需使用，请[联系我们](https://cloud.tencent.com/online-service?from=connect-us)。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/81243>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_alias_domain_status(
        &self,
        request: crate::ModifyAliasDomainStatusRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyAliasDomainStatus", request);
        self.execute_no_data(req).await
    }
}
