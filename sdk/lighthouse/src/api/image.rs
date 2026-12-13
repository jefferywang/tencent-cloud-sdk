//! 镜像相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/1207/47579>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// CancelShareBlueprintAcrossAccounts 本接口（CancelShareBlueprintAcrossAccounts）用于取消镜像跨账号共享。
    /// 指定的镜像ID必须为自定义镜像，且指定账号ID必须已进行共享。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/101339>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn cancel_share_blueprint_across_accounts(
        &self,
        request: crate::CancelShareBlueprintAcrossAccountsRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("CancelShareBlueprintAcrossAccounts", request);
        self.execute_no_data(req).await
    }

    /// CreateBlueprint 本接口 (CreateBlueprint) 用于创建镜像。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/54385>
    pub async fn create_blueprint(
        &self,
        request: crate::CreateBlueprintRequest,
    ) -> SdkResult<SdkResponse<crate::CreateBlueprintResponse>> {
        let req = new_sdk_request("CreateBlueprint", request);
        self.execute(req).await
    }

    /// DeleteBlueprints 本接口 (DeleteBlueprints) 用于删除镜像。可删除的镜像应满足如下条件：
    /// 1、删除镜像接口需要镜像状态为NORMAL（正常）、ISOLATED（已隔离）、CREATEFAILED（创建失败）、SYNCING_FAILED（目的地域同步失败），其他状态下的镜像不支持删除操作。镜像状态，可通过[DescribeBlueprints](https://cloud.tencent.com/document/product/1207/47689)接口返回值中的BlueprintState获取。
    /// 2、仅支持删除自定义镜像。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/54384>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_blueprints(
        &self,
        request: crate::DeleteBlueprintsRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteBlueprints", request);
        self.execute_no_data(req).await
    }

    /// DescribeBlueprintInstances 本接口（DescribeBlueprintInstances）用于查询镜像实例信息。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/55532>
    pub async fn describe_blueprint_instances(
        &self,
        request: crate::DescribeBlueprintInstancesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeBlueprintInstancesResponse>> {
        let req = new_sdk_request("DescribeBlueprintInstances", request);
        self.execute(req).await
    }

    /// DescribeBlueprints 本接口（DescribeBlueprints）用于查询镜像信息。该接口返回的镜像类型有：自定义镜像、共享镜像、公共镜像。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/47689>
    pub async fn describe_blueprints(
        &self,
        request: crate::DescribeBlueprintsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeBlueprintsResponse>> {
        let req = new_sdk_request("DescribeBlueprints", request);
        self.execute(req).await
    }

    /// DescribeBlueprintsShareAcrossAccountInfos
    /// 本接口（DescribeBlueprintsShareAcrossAccountInfos）用于查询一个或多个镜像的跨账号共享信息。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/132389>
    pub async fn describe_blueprints_share_across_account_infos(
        &self,
        request: crate::DescribeBlueprintsShareAcrossAccountInfosRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeBlueprintsShareAcrossAccountInfosResponse>> {
        let req = new_sdk_request("DescribeBlueprintsShareAcrossAccountInfos", request);
        self.execute(req).await
    }

    /// DescribeImagesToShare 本接口 (DescribeImagesToShare) 用于查询CVM的自定义镜像列表共享到轻量应用服务器。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/122472>
    pub async fn describe_images_to_share(
        &self,
        request: crate::DescribeImagesToShareRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeImagesToShareResponse>> {
        let req = new_sdk_request("DescribeImagesToShare", request);
        self.execute(req).await
    }

    /// InquirePriceCreateBlueprint 本接口 (InquirePriceCreateBlueprint) 用于创建镜像询价。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/55531>
    pub async fn inquire_price_create_blueprint(
        &self,
        request: crate::InquirePriceCreateBlueprintRequest,
    ) -> SdkResult<SdkResponse<crate::InquirePriceCreateBlueprintResponse>> {
        let req = new_sdk_request("InquirePriceCreateBlueprint", request);
        self.execute(req).await
    }

    /// ModifyBlueprintAttribute 本接口 (ModifyBlueprintAttribute) 用于修改镜像属性。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/54383>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_blueprint_attribute(
        &self,
        request: crate::ModifyBlueprintAttributeRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyBlueprintAttribute", request);
        self.execute_no_data(req).await
    }

    /// ModifyImageSharePermission 本接口 (ModifyImageSharePermission) 用于共享和取消共享CVM自定义镜像到轻量应用服务器服务。
    /// CVM镜像共享到轻量应用服务器镜像需要满足如下条件： 1.已共享过的镜像不支持再次共享。 2.外部导入的镜像不支持共享。 3.整机镜像不支持共享。 4.镜像要支持Cloudinit才支持共享。
    /// 5.镜像的Platform和OsName要满足。 6.NORMAL状态的镜像才支持共享。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/122471>
    pub async fn modify_image_share_permission(
        &self,
        request: crate::ModifyImageSharePermissionRequest,
    ) -> SdkResult<SdkResponse<crate::ModifyImageSharePermissionResponse>> {
        let req = new_sdk_request("ModifyImageSharePermission", request);
        self.execute(req).await
    }

    /// ShareBlueprintAcrossAccounts 本接口（ShareBlueprintAcrossAccounts）用于跨账号共享镜像。 仅支持共享自定义镜像，
    /// 且用于共享的镜像状态必须为NORMAL。 共享的账号必须为主账号。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/101338>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn share_blueprint_across_accounts(
        &self,
        request: crate::ShareBlueprintAcrossAccountsRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ShareBlueprintAcrossAccounts", request);
        self.execute_no_data(req).await
    }

    /// SyncBlueprint 本接口 (SyncBlueprint) 用于将自定义镜像同步到其它地域。 支持向多个地域同步。最多10个地域。 不支持向源地域同步。
    /// 只支持NORMAL状态的镜像进行同步。 不支持中国大陆地域和非中国大陆地域之间同步。
    /// 可以通过[DescribeBlueprints](https://cloud.tencent.com/document/api/1207/47689)查询镜像状态，当镜像状态为NORMAL时表示源地域同步结束。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/119880>
    pub async fn sync_blueprint(
        &self,
        request: crate::SyncBlueprintRequest,
    ) -> SdkResult<SdkResponse<crate::SyncBlueprintResponse>> {
        let req = new_sdk_request("SyncBlueprint", request);
        self.execute(req).await
    }
}
