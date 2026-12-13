//! 版本管理相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/1552/80731>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// CreateConfigGroupVersion 在版本管理模式下，用于创建指定配置组的新版本。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/101867>
    pub async fn create_config_group_version(
        &self,
        request: crate::CreateConfigGroupVersionRequest,
    ) -> SdkResult<SdkResponse<crate::CreateConfigGroupVersionResponse>> {
        let req = new_sdk_request("CreateConfigGroupVersion", request);
        self.execute(req).await
    }

    /// DeployConfigGroupVersion 在版本管理模式下，用于版本发布，可通过 EnvId 将版本发布至测试环境或生产环境。版本管理功能内测中，当前仅白名单开放。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/101866>
    pub async fn deploy_config_group_version(
        &self,
        request: crate::DeployConfigGroupVersionRequest,
    ) -> SdkResult<SdkResponse<crate::DeployConfigGroupVersionResponse>> {
        let req = new_sdk_request("DeployConfigGroupVersion", request);
        self.execute(req).await
    }

    /// DescribeConfigGroupVersionDetail 在版本管理模式下，用于获取版本的详细信息，包括版本
    /// ID、描述、状态、创建时间、所属配置组信息以及版本配置文件的内容。版本管理功能内测中，当前仅白名单开放。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/101865>
    pub async fn describe_config_group_version_detail(
        &self,
        request: crate::DescribeConfigGroupVersionDetailRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeConfigGroupVersionDetailResponse>> {
        let req = new_sdk_request("DescribeConfigGroupVersionDetail", request);
        self.execute(req).await
    }

    /// DescribeConfigGroupVersions 在版本管理模式下，用于查询指定配置组的版本列表。版本管理功能内测中，当前仅白名单开放。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/101864>
    pub async fn describe_config_group_versions(
        &self,
        request: crate::DescribeConfigGroupVersionsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeConfigGroupVersionsResponse>> {
        let req = new_sdk_request("DescribeConfigGroupVersions", request);
        self.execute(req).await
    }

    /// DescribeDeployHistory 在版本管理模式下，用于查询生产/测试环境的版本发布历史。版本管理功能内测中，当前仅白名单开放。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/101863>
    pub async fn describe_deploy_history(
        &self,
        request: crate::DescribeDeployHistoryRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDeployHistoryResponse>> {
        let req = new_sdk_request("DescribeDeployHistory", request);
        self.execute(req).await
    }

    /// DescribeEnvironments 在版本管理模式下，用于查询环境信息，可获取环境 ID、类型、当前生效版本等。版本管理功能内测中，当前仅白名单开放。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/101862>
    pub async fn describe_environments(
        &self,
        request: crate::DescribeEnvironmentsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeEnvironmentsResponse>> {
        let req = new_sdk_request("DescribeEnvironments", request);
        self.execute(req).await
    }

    /// DummyParseZoneFullConfig 本接口用于定义站点完整配置的结构，仅供查阅。注意：调用本接口不返回实际数据。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/135905>
    pub async fn dummy_parse_zone_full_config(
        &self,
        request: crate::DummyParseZoneFullConfigRequest,
    ) -> SdkResult<SdkResponse<crate::DummyParseZoneFullConfigResponse>> {
        let req = new_sdk_request("DummyParseZoneFullConfig", request);
        self.execute(req).await
    }

    /// ModifyZoneWorkMode 本接口用于修改站点下各配置模块的工作模式。站点各配置模块可按照配置组维度开启「版本管理模式」或「即时生效模式」，详情请参考
    /// [版本管理](https://cloud.tencent.com/document/product/1552/113690)。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/127806>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_zone_work_mode(
        &self,
        request: crate::ModifyZoneWorkModeRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyZoneWorkMode", request);
        self.execute_no_data(req).await
    }
}
