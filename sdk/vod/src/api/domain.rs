//! 域名管理相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/266/31753>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// CreateVodDomain 添加点播加速域名。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/61482>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn create_vod_domain(
        &self,
        request: crate::CreateVodDomainRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("CreateVodDomain", request);
        self.execute_no_data(req).await
    }

    /// DeleteVodDomain 删除点播加速域名。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/61481>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_vod_domain(
        &self,
        request: crate::DeleteVodDomainRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteVodDomain", request);
        self.execute_no_data(req).await
    }

    /// DescribeCdnLogs 查询 CDN 日志下载链接列表。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/47706>
    ///
    /// 本接口支持通过请求中的 `Offset` / `Limit` 分页拉取。
    pub async fn describe_cdn_logs(
        &self,
        request: crate::DescribeCdnLogsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeCdnLogsResponse>> {
        let req = new_sdk_request("DescribeCdnLogs", request);
        self.execute(req).await
    }

    /// DescribeVodDomains 查询点播域名列表。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/54176>
    ///
    /// 本接口支持通过请求中的 `Offset` / `Limit` 分页拉取。
    pub async fn describe_vod_domains(
        &self,
        request: crate::DescribeVodDomainsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeVodDomainsResponse>> {
        let req = new_sdk_request("DescribeVodDomains", request);
        self.execute(req).await
    }

    /// ModifyVodDomainAccelerateConfig 开启或者关闭点播域名加速地域。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/61480>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_vod_domain_accelerate_config(
        &self,
        request: crate::ModifyVodDomainAccelerateConfigRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyVodDomainAccelerateConfig", request);
        self.execute_no_data(req).await
    }

    /// SetVodDomainCertificate 设置点播域名 HTTPS 证书。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/102015>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn set_vod_domain_certificate(
        &self,
        request: crate::SetVodDomainCertificateRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("SetVodDomainCertificate", request);
        self.execute_no_data(req).await
    }

    /// ModifyVodDomainConfig 修改域名配置。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/61479>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_vod_domain_config(
        &self,
        request: crate::ModifyVodDomainConfigRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyVodDomainConfig", request);
        self.execute_no_data(req).await
    }

    /// CreateDomainVerifyRecord 生成域名解析记录。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/97950>
    pub async fn create_domain_verify_record(
        &self,
        request: crate::CreateDomainVerifyRecordRequest,
    ) -> SdkResult<SdkResponse<crate::CreateDomainVerifyRecordResponse>> {
        let req = new_sdk_request("CreateDomainVerifyRecord", request);
        self.execute(req).await
    }

    /// VerifyDomainRecord 验证域名解析。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/97948>
    pub async fn verify_domain_record(
        &self,
        request: crate::VerifyDomainRecordRequest,
    ) -> SdkResult<SdkResponse<crate::VerifyDomainRecordResponse>> {
        let req = new_sdk_request("VerifyDomainRecord", request);
        self.execute(req).await
    }
}
