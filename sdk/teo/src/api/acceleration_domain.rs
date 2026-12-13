//! 加速域名管理相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/1552/80731>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// BindSharedCNAME 用于加速域名绑定或解绑共享 CNAME，该功能白名单内测中。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/101363>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn bind_shared_cname(
        &self,
        request: crate::BindSharedCNAMERequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("BindSharedCNAME", request);
        self.execute_no_data(req).await
    }

    /// CreateAccelerationDomain 在创建完站点之后，您可以通过本接口创建加速域名。 CNAME
    /// 模式接入时，若您未完成站点归属权校验，本接口将为您返回域名归属权验证信息，您可以单独对域名进行归属权验证，详情参考
    /// [站点/域名归属权验证](https://cloud.tencent.com/document/product/1552/70789)。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/86338>
    pub async fn create_acceleration_domain(
        &self,
        request: crate::CreateAccelerationDomainRequest,
    ) -> SdkResult<SdkResponse<crate::CreateAccelerationDomainResponse>> {
        let req = new_sdk_request("CreateAccelerationDomain", request);
        self.execute(req).await
    }

    /// CreateSharedCNAME 用于创建共享 CNAME，该功能白名单内测中。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/97762>
    pub async fn create_shared_cname(
        &self,
        request: crate::CreateSharedCNAMERequest,
    ) -> SdkResult<SdkResponse<crate::CreateSharedCNAMEResponse>> {
        let req = new_sdk_request("CreateSharedCNAME", request);
        self.execute(req).await
    }

    /// DeleteAccelerationDomains 批量删除加速域名
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/86337>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_acceleration_domains(
        &self,
        request: crate::DeleteAccelerationDomainsRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteAccelerationDomains", request);
        self.execute_no_data(req).await
    }

    /// DeleteSharedCNAME 用于删除共享 CNAME，该功能白名单内测中。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/101362>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_shared_cname(
        &self,
        request: crate::DeleteSharedCNAMERequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteSharedCNAME", request);
        self.execute_no_data(req).await
    }

    /// DescribeAccelerationDomains
    /// 您可以通过本接口查看站点下的域名信息，包括加速域名、源站以及域名状态等信息。您可以查看站点下全部域名的信息，也可以指定过滤条件查询对应的域名信息。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/86336>
    pub async fn describe_acceleration_domains(
        &self,
        request: crate::DescribeAccelerationDomainsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeAccelerationDomainsResponse>> {
        let req = new_sdk_request("DescribeAccelerationDomains", request);
        self.execute(req).await
    }

    /// DescribeSharedCNAME 查询共享CNAME列表，支持模糊搜索、分页、排序等。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/130048>
    pub async fn describe_shared_cname(
        &self,
        request: crate::DescribeSharedCNAMERequest,
    ) -> SdkResult<SdkResponse<crate::DescribeSharedCNAMEResponse>> {
        let req = new_sdk_request("DescribeSharedCNAME", request);
        self.execute(req).await
    }

    /// ModifyAccelerationDomain 修改加速域名信息
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/86335>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_acceleration_domain(
        &self,
        request: crate::ModifyAccelerationDomainRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyAccelerationDomain", request);
        self.execute_no_data(req).await
    }

    /// ModifyAccelerationDomainStatuses 批量修改加速域名状态
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/86334>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_acceleration_domain_statuses(
        &self,
        request: crate::ModifyAccelerationDomainStatusesRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyAccelerationDomainStatuses", request);
        self.execute_no_data(req).await
    }

    /// ModifySharedCNAME 用于修改共享 CNAME。当前仅支持修改共享 CNAME 的描述和设置 IP SSL类型的共享CNAME关联IP SSL 域名，共享 CNAME
    /// 本身创建后不支持修改。该功能白名单内测中。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/130047>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_shared_cname(
        &self,
        request: crate::ModifySharedCNAMERequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifySharedCNAME", request);
        self.execute_no_data(req).await
    }
}
