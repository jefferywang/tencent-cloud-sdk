//! 站点相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/1552/80731>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// CheckCnameStatus 当站点接入类型为 CNAME 接入类型时，要求该站点下的所有接入域名必须按照 EdgeOne 分配的指定 CNAME 域名完成 CNAME 记录配置。
    /// 您可以通过本接口获取 EdgeOne 为接入域名分配的指定 CNAME 域名，并且可以通过本接口完成对接入域名的 CNAME 配置状态的校验。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/94491>
    pub async fn check_cname_status(
        &self,
        request: crate::CheckCnameStatusRequest,
    ) -> SdkResult<SdkResponse<crate::CheckCnameStatusResponse>> {
        let req = new_sdk_request("CheckCnameStatus", request);
        self.execute(req).await
    }

    /// CreateZone EdgeOne 为您提供 CNAME、NS 和无域名接入三种接入方式，您需要先通过此接口完成站点创建。CNAME 和 NS 接入站点的场景可参考 [从零开始快速接入
    /// EdgeOne](https://cloud.tencent.com/document/product/1552/87601); 无域名接入的场景可参考
    /// [快速启用四层代理服务](https://cloud.tencent.com/document/product/1552/96051)。 >
    /// 建议您在账号下已存在套餐时调用本接口创建站点，请在入参时传入 PlanId ，直接将站点绑定至该套餐；不传入 PlanId 时，创建出来的站点会处于未激活状态，无法正常服务，您需要通过
    /// [BindZoneToPlan](https://cloud.tencent.com/document/product/1552/83042) 完成套餐绑定之后，站点才可正常提供服务
    /// 。若您当前没有可绑定的套餐时，请前往控制台购买套餐完成站点创建。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/80719>
    pub async fn create_zone(
        &self,
        request: crate::CreateZoneRequest,
    ) -> SdkResult<SdkResponse<crate::CreateZoneResponse>> {
        let req = new_sdk_request("CreateZone", request);
        self.execute(req).await
    }

    /// DeleteZone 删除站点。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/80717>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_zone(
        &self,
        request: crate::DeleteZoneRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteZone", request);
        self.execute_no_data(req).await
    }

    /// DescribeIdentifications 查询站点的验证信息。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/80714>
    pub async fn describe_identifications(
        &self,
        request: crate::DescribeIdentificationsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeIdentificationsResponse>> {
        let req = new_sdk_request("DescribeIdentifications", request);
        self.execute(req).await
    }

    /// DescribeZoneConfigImportResult 查询站点配置项导入结果接口，本接口用于站点配置导入接口（ImportZoneConfig）的结果查询。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/113231>
    pub async fn describe_zone_config_import_result(
        &self,
        request: crate::DescribeZoneConfigImportResultRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeZoneConfigImportResultResponse>> {
        let req = new_sdk_request("DescribeZoneConfigImportResult", request);
        self.execute(req).await
    }

    /// DescribeZones 该接口用于查询您有权限的站点信息。可根据不同查询条件筛选站点。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/80713>
    pub async fn describe_zones(
        &self,
        request: crate::DescribeZonesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeZonesResponse>> {
        let req = new_sdk_request("DescribeZones", request);
        self.execute(req).await
    }

    /// ExportZoneConfig 导出站点配置接口，本接口支持用户根据需要的配置项进行配置导出，导出的配置用于导入站点配置接口（ImportZoneConfig）进行配置导入。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/113230>
    pub async fn export_zone_config(
        &self,
        request: crate::ExportZoneConfigRequest,
    ) -> SdkResult<SdkResponse<crate::ExportZoneConfigResponse>> {
        let req = new_sdk_request("ExportZoneConfig", request);
        self.execute(req).await
    }

    /// IdentifyZone 用于验证站点所有权。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/80712>
    pub async fn identify_zone(
        &self,
        request: crate::IdentifyZoneRequest,
    ) -> SdkResult<SdkResponse<crate::IdentifyZoneResponse>> {
        let req = new_sdk_request("IdentifyZone", request);
        self.execute(req).await
    }

    /// ImportZoneConfig 导入站点配置接口，本接口支持站点配置文件的快速导入，发起导入后接口会返回对应的任务
    /// ID（TaskId），用户需通过查询站点配置导入结果接口（DescribeZoneConfigImportResult）获取本次导入任务执行的结果。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/113229>
    pub async fn import_zone_config(
        &self,
        request: crate::ImportZoneConfigRequest,
    ) -> SdkResult<SdkResponse<crate::ImportZoneConfigResponse>> {
        let req = new_sdk_request("ImportZoneConfig", request);
        self.execute(req).await
    }

    /// ModifyZone 修改站点信息。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/80709>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_zone(
        &self,
        request: crate::ModifyZoneRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyZone", request);
        self.execute_no_data(req).await
    }

    /// ModifyZoneStatus 用于开启，关闭站点。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/80707>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_zone_status(
        &self,
        request: crate::ModifyZoneStatusRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyZoneStatus", request);
        self.execute_no_data(req).await
    }
}
