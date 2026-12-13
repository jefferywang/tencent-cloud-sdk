//! 证书相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/1552/80731>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// ApplyFreeCertificate 申请免费证书时，如果您需要通过使用 DNS
    /// 委派验证或者文件验证进行申请，您可以调用该接口来进行发起证书申请并根据申请方式来获取对应的验证内容。调用接口的顺序如下： 第一步：调用
    /// ApplyFreeCertificate，指定申请免费证书的校验方式，获取验证内容； 第二步：为相应域名按照验证内容配置；
    /// 第三步：调用CheckFreeCertificateVerification 验证，验证通过后即完成免费证书申请； 第四步：调用ModifyHostsCertificate，下发域名证书为使用
    /// EdgeOne 免费证书配置。 申请方式的介绍可参考文档：[免费证书申请说明](https://cloud.tencent.com/document/product/1552/90437)
    /// 说明： – 仅 CNAME 接入模式可调用该接口来指定免费证书申请方式。NS/DNSPod 托管接入模式都是使用自动验证来申请免费证书，无需调用该接口。 –
    /// 如果您需要切换免费证书验证方式，您可以重新调用本接口通过修改 VerificationMethod 字段来进行变更。 –
    /// 同个域名只能申请一本免费证书，在调用本接口后，后台会触发申请免费证书相关任务，您需要在2 天内，完成域名验证信息的相关配置，然后完成证书验证。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/124807>
    pub async fn apply_free_certificate(
        &self,
        request: crate::ApplyFreeCertificateRequest,
    ) -> SdkResult<SdkResponse<crate::ApplyFreeCertificateResponse>> {
        let req = new_sdk_request("ApplyFreeCertificate", request);
        self.execute(req).await
    }

    /// CheckFreeCertificateVerification
    /// 该接口用于验证免费证书并获取免费证书申请结果。如果验证通过，可通过该接口查询到对应域名申请的免费证书信息，如果申请失败，该接口将返回对应的验证失败信息。
    /// 在触发[申请免费证书接口](https://cloud.tencent.com/document/product/1552/90437)后，您可以通过本接口检查免费证书申请结果。在免费证书申请成功后，
    /// 还需要通过[配置域名证书](https://cloud.tencent.com/document/product/1552/80764)接口配置，才能将免费证书部署至加速域上。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/124806>
    pub async fn check_free_certificate_verification(
        &self,
        request: crate::CheckFreeCertificateVerificationRequest,
    ) -> SdkResult<SdkResponse<crate::CheckFreeCertificateVerificationResponse>> {
        let req = new_sdk_request("CheckFreeCertificateVerification", request);
        self.execute(req).await
    }

    /// ModifyHostsCertificate 完成域名创建之后，您可以为域名配置自有证书，也可以使用 EdgeOne 为您提供的
    /// [免费证书](https://cloud.tencent.com/document/product/1552/90437)。 如果您需要配置自有证书，请先将证书上传至
    /// [SSL证书控制台](https://console.cloud.tencent.com/certoverview)，然后在本接口中传入对应的证书 ID。详情参考 [部署自有证书至
    /// EdgeOne 域名 ](https://cloud.tencent.com/document/product/1552/88874)。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/80764>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_hosts_certificate(
        &self,
        request: crate::ModifyHostsCertificateRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyHostsCertificate", request);
        self.execute_no_data(req).await
    }
}
