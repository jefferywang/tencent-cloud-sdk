//! 实例启动模板相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/213/15689>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// CreateLaunchTemplate 本接口（CreateLaunchTemplate）用于创建实例启动模板。
    /// 实例启动模板是一种配置数据并可用于创建实例，其内容包含创建实例所需的配置，比如实例类型，数据盘和系统盘的类型和大小，以及安全组等信息。
    /// 初次创建实例模板后，其模板版本为默认版本1，新版本的创建可使用 [CreateLaunchTemplateVersion](https://cloud.tencent.com/document/product/213/66326) 创建，版本号递增。默认情况下，在[RunInstances](https://cloud.tencent.com/document/product/213/15730) 中指定实例启动模板，若不指定模板版本号，则使用默认版本。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/66327>
    pub async fn create_launch_template(
        &self,
        request: crate::CreateLaunchTemplateRequest,
    ) -> SdkResult<SdkResponse<crate::CreateLaunchTemplateResponse>> {
        let req = new_sdk_request("CreateLaunchTemplate", request).with_client_token_retry();
        self.execute(req).await
    }

    /// CreateLaunchTemplateVersion
    /// 本接口（CreateLaunchTemplateVersion）根据指定的实例模板ID以及对应的模板版本号创建新的实例启动模板，若未指定模板版本号则使用默认版本号。每个实例启动模板最多创建30个版本。
    /// 新实例模板中未显式指定的参数值，使用指定版本号对应参数值覆盖。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/66326>
    pub async fn create_launch_template_version(
        &self,
        request: crate::CreateLaunchTemplateVersionRequest,
    ) -> SdkResult<SdkResponse<crate::CreateLaunchTemplateVersionResponse>> {
        let req = new_sdk_request("CreateLaunchTemplateVersion", request).with_client_token_retry();
        self.execute(req).await
    }

    /// DeleteLaunchTemplate 本接口（DeleteLaunchTemplate）用于删除一个实例启动模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/66325>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_launch_template(
        &self,
        request: crate::DeleteLaunchTemplateRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteLaunchTemplate", request);
        self.execute_no_data(req).await
    }

    /// DeleteLaunchTemplateVersions 本接口（DeleteLaunchTemplateVersions）用于删除一个或者多个实例启动模板版本。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/66324>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_launch_template_versions(
        &self,
        request: crate::DeleteLaunchTemplateVersionsRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteLaunchTemplateVersions", request);
        self.execute_no_data(req).await
    }

    /// DescribeLaunchTemplateVersions 本接口（DescribeLaunchTemplateVersions）用于查询实例模板版本信息。 –
    /// 不支持参数`LaunchTemplateVersions`与以下参数同时指定，包括
    /// `MaxVersion`、`MinVersion`、`Limit`、`Offset`和`DefaultVersion`。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/66323>
    pub async fn describe_launch_template_versions(
        &self,
        request: crate::DescribeLaunchTemplateVersionsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeLaunchTemplateVersionsResponse>> {
        let req = new_sdk_request("DescribeLaunchTemplateVersions", request);
        self.execute(req).await
    }

    /// DescribeLaunchTemplates 本接口（DescribeLaunchTemplates）用于查询一个或者多个实例启动模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/66322>
    pub async fn describe_launch_templates(
        &self,
        request: crate::DescribeLaunchTemplatesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeLaunchTemplatesResponse>> {
        let req = new_sdk_request("DescribeLaunchTemplates", request);
        self.execute(req).await
    }

    /// ModifyLaunchTemplateDefaultVersion 本接口（ModifyLaunchTemplateDefaultVersion）用于修改实例启动模板默认版本。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/66321>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_launch_template_default_version(
        &self,
        request: crate::ModifyLaunchTemplateDefaultVersionRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyLaunchTemplateDefaultVersion", request);
        self.execute_no_data(req).await
    }
}
