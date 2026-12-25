//! 域名相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/1427/56194>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// CreateDomain 添加域名
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/56184>
    pub async fn create_domain(
        &self,
        request: crate::CreateDomainRequest,
    ) -> SdkResult<SdkResponse<crate::CreateDomainResponse>> {
        let req = new_sdk_request("CreateDomain", request);
        self.execute(req).await
    }

    /// CreateSubdomainValidateTXTValue 创建添加子域名 Zone 域解析时所需要的 TXT 记录值
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/113012>
    pub async fn create_subdomain_validate_txt_value(
        &self,
        request: crate::CreateSubdomainValidateTXTValueRequest,
    ) -> SdkResult<SdkResponse<crate::CreateSubdomainValidateTXTValueResponse>> {
        let req = new_sdk_request("CreateSubdomainValidateTXTValue", request);
        self.execute(req).await
    }

    /// DescribeSubdomainValidateStatus 查看添加子域名 Zone 域解析 TXT 记录值验证状态
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/113011>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn describe_subdomain_validate_status(
        &self,
        request: crate::DescribeSubdomainValidateStatusRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DescribeSubdomainValidateStatus", request);
        self.execute_no_data(req).await
    }

    /// DeleteDomain 删除域名
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/56178>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_domain(
        &self,
        request: crate::DeleteDomainRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteDomain", request);
        self.execute_no_data(req).await
    }

    /// DeleteShareDomain 按账号删除域名共享
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/56175>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_share_domain(
        &self,
        request: crate::DeleteShareDomainRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteShareDomain", request);
        self.execute_no_data(req).await
    }

    /// DescribeDomainLogList 获取域名日志
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/56171>
    pub async fn describe_domain_log_list(
        &self,
        request: crate::DescribeDomainLogListRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDomainLogListResponse>> {
        let req = new_sdk_request("DescribeDomainLogList", request);
        self.execute(req).await
    }

    /// DescribeDomainPreview 获取域名概览信息
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/86553>
    pub async fn describe_domain_preview(
        &self,
        request: crate::DescribeDomainPreviewRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDomainPreviewResponse>> {
        let req = new_sdk_request("DescribeDomainPreview", request);
        self.execute(req).await
    }

    /// DescribeDomainPurview 获取域名权限
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/56170>
    pub async fn describe_domain_purview(
        &self,
        request: crate::DescribeDomainPurviewRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDomainPurviewResponse>> {
        let req = new_sdk_request("DescribeDomainPurview", request);
        self.execute(req).await
    }

    /// DescribeDomainShareInfo 获取域名共享信息
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/56169>
    pub async fn describe_domain_share_info(
        &self,
        request: crate::DescribeDomainShareInfoRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDomainShareInfoResponse>> {
        let req = new_sdk_request("DescribeDomainShareInfo", request);
        self.execute(req).await
    }

    /// DescribeDomainShareUserList 获取指定域名的已共享列表
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/110866>
    pub async fn describe_domain_share_user_list(
        &self,
        request: crate::DescribeDomainShareUserListRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDomainShareUserListResponse>> {
        let req = new_sdk_request("DescribeDomainShareUserList", request);
        self.execute(req).await
    }

    /// DescribeDomainWhois 获取域名Whois信息
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/86552>
    pub async fn describe_domain_whois(
        &self,
        request: crate::DescribeDomainWhoisRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDomainWhoisResponse>> {
        let req = new_sdk_request("DescribeDomainWhois", request);
        self.execute(req).await
    }

    /// ModifyDomainLock 锁定域名
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/56163>
    pub async fn modify_domain_lock(
        &self,
        request: crate::ModifyDomainLockRequest,
    ) -> SdkResult<SdkResponse<crate::ModifyDomainLockResponse>> {
        let req = new_sdk_request("ModifyDomainLock", request);
        self.execute(req).await
    }

    /// ModifyDomainOwner 域名过户
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/56162>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_domain_owner(
        &self,
        request: crate::ModifyDomainOwnerRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyDomainOwner", request);
        self.execute_no_data(req).await
    }

    /// ModifyDomainRemark 设置域名备注
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/56161>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_domain_remark(
        &self,
        request: crate::ModifyDomainRemarkRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyDomainRemark", request);
        self.execute_no_data(req).await
    }

    /// ModifyDomainStatus 修改域名状态
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/56160>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_domain_status(
        &self,
        request: crate::ModifyDomainStatusRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyDomainStatus", request);
        self.execute_no_data(req).await
    }

    /// ModifyDomainUnlock 域名锁定解锁
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/56159>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_domain_unlock(
        &self,
        request: crate::ModifyDomainUnlockRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyDomainUnlock", request);
        self.execute_no_data(req).await
    }

    /// ModifySubdomainStatus 暂停子域名的解析记录
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/61272>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_subdomain_status(
        &self,
        request: crate::ModifySubdomainStatusRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifySubdomainStatus", request);
        self.execute_no_data(req).await
    }

    /// DescribeDomain 获取域名信息
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/56173>
    pub async fn describe_domain(
        &self,
        request: crate::DescribeDomainRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDomainResponse>> {
        let req = new_sdk_request("DescribeDomain", request);
        self.execute(req).await
    }

    /// DescribeDomainFilterList 获取域名筛选列表
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/93276>
    pub async fn describe_domain_filter_list(
        &self,
        request: crate::DescribeDomainFilterListRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDomainFilterListResponse>> {
        let req = new_sdk_request("DescribeDomainFilterList", request);
        self.execute(req).await
    }

    /// DescribeDomainList 获取域名列表
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/56172>
    pub async fn describe_domain_list(
        &self,
        request: crate::DescribeDomainListRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDomainListResponse>> {
        let req = new_sdk_request("DescribeDomainList", request);
        self.execute(req).await
    }

    /// DescribeDomainLogFilterFile 获取域名操作日志导出文件下载地址
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/133101>
    pub async fn describe_domain_log_filter_file(
        &self,
        request: crate::DescribeDomainLogFilterFileRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDomainLogFilterFileResponse>> {
        let req = new_sdk_request("DescribeDomainLogFilterFile", request);
        self.execute(req).await
    }
}
