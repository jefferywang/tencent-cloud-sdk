//! 其他接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/400/41681>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// DeleteManager 删除管理人
    /// 官方文档：<https://cloud.tencent.com/document/product/400/52674>
    pub async fn delete_manager(
        &self,
        request: crate::DeleteManagerRequest,
    ) -> SdkResult<SdkResponse<crate::DeleteManagerResponse>> {
        let req = new_sdk_request("DeleteManager", request);
        self.execute(req).await
    }

    /// DescribeCompanies 获取公司列表
    /// 官方文档：<https://cloud.tencent.com/document/product/400/90375>
    pub async fn describe_companies(
        &self,
        request: crate::DescribeCompaniesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeCompaniesResponse>> {
        let req = new_sdk_request("DescribeCompanies", request);
        self.execute(req).await
    }

    /// DescribeManagerDetail 获取管理人详情
    /// 官方文档：<https://cloud.tencent.com/document/product/400/52673>
    pub async fn describe_manager_detail(
        &self,
        request: crate::DescribeManagerDetailRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeManagerDetailResponse>> {
        let req = new_sdk_request("DescribeManagerDetail", request);
        self.execute(req).await
    }

    /// DescribeManagers 获取管理人列表
    /// 官方文档：<https://cloud.tencent.com/document/product/400/52672>
    pub async fn describe_managers(
        &self,
        request: crate::DescribeManagersRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeManagersResponse>> {
        let req = new_sdk_request("DescribeManagers", request);
        self.execute(req).await
    }

    /// DescribePackages 获取权益包列表
    /// 官方文档：<https://cloud.tencent.com/document/product/400/81519>
    pub async fn describe_packages(
        &self,
        request: crate::DescribePackagesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribePackagesResponse>> {
        let req = new_sdk_request("DescribePackages", request);
        self.execute(req).await
    }

    /// SubmitAuditManager 提交管理人审核
    /// 官方文档：<https://cloud.tencent.com/document/product/400/52671>
    pub async fn submit_audit_manager(
        &self,
        request: crate::SubmitAuditManagerRequest,
    ) -> SdkResult<SdkResponse<crate::SubmitAuditManagerResponse>> {
        let req = new_sdk_request("SubmitAuditManager", request);
        self.execute(req).await
    }

    /// VerifyManager 审核管理人
    /// 官方文档：<https://cloud.tencent.com/document/product/400/52670>
    pub async fn verify_manager(
        &self,
        request: crate::VerifyManagerRequest,
    ) -> SdkResult<SdkResponse<crate::VerifyManagerResponse>> {
        let req = new_sdk_request("VerifyManager", request);
        self.execute(req).await
    }

    /// CreateCertificateByPackage 使用权益点创建证书
    /// 官方文档：<https://cloud.tencent.com/document/product/400/93094>
    pub async fn create_certificate_by_package(
        &self,
        request: crate::CreateCertificateByPackageRequest,
    ) -> SdkResult<SdkResponse<crate::CreateCertificateByPackageResponse>> {
        let req = new_sdk_request("CreateCertificateByPackage", request);
        self.execute(req).await
    }
}
