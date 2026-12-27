//! 控制台定制（DataSight 控制台、控制台分享、云产品指标订阅）相关接口。

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// 创建 DataSight 控制台（CreateConsole）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/129856>
    pub async fn create_console(
        &self,
        request: crate::CreateConsoleRequest,
    ) -> SdkResult<SdkResponse<crate::CreateConsoleResponse>> {
        let req = new_sdk_request("CreateConsole", request);
        self.execute(req).await
    }

    /// 删除 DataSight 控制台（DeleteConsole）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/129855>
    pub async fn delete_console(
        &self,
        request: crate::DeleteConsoleRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteConsole", request);
        self.execute_no_data(req).await
    }

    /// 编辑 DataSight 控制台（ModifyConsole）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/129853>
    pub async fn modify_console(
        &self,
        request: crate::ModifyConsoleRequest,
    ) -> SdkResult<SdkResponse<crate::ModifyConsoleResponse>> {
        let req = new_sdk_request("ModifyConsole", request);
        self.execute(req).await
    }

    /// 查询 DataSight 控制台实例列表（DescribeConsoles）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/129854>
    pub async fn describe_consoles(
        &self,
        request: crate::DescribeConsolesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeConsolesResponse>> {
        let req = new_sdk_request("DescribeConsoles", request);
        self.execute(req).await
    }

    /// 创建控制台分享（CreateConsoleSharing）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/109800>
    pub async fn create_console_sharing(
        &self,
        request: crate::CreateConsoleSharingRequest,
    ) -> SdkResult<SdkResponse<crate::CreateConsoleSharingResponse>> {
        let req = new_sdk_request("CreateConsoleSharing", request);
        self.execute(req).await
    }

    /// 删除控制台分享（DeleteConsoleSharing）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/109799>
    pub async fn delete_console_sharing(
        &self,
        request: crate::DeleteConsoleSharingRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteConsoleSharing", request);
        self.execute_no_data(req).await
    }

    /// 批量查询控制台分享列表（DescribeConsoleSharingList）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/109798>
    pub async fn describe_console_sharing_list(
        &self,
        request: crate::DescribeConsoleSharingListRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeConsoleSharingListResponse>> {
        let req = new_sdk_request("DescribeConsoleSharingList", request);
        self.execute(req).await
    }

    /// 修改控制台分享，目前仅允许修改有效期（ModifyConsoleSharing）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/109797>
    pub async fn modify_console_sharing(
        &self,
        request: crate::ModifyConsoleSharingRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyConsoleSharing", request);
        self.execute_no_data(req).await
    }

    /// 创建指标订阅配置（CreateMetricSubscribe）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/126723>
    pub async fn create_metric_subscribe(
        &self,
        request: crate::CreateMetricSubscribeRequest,
    ) -> SdkResult<SdkResponse<crate::CreateMetricSubscribeResponse>> {
        let req = new_sdk_request("CreateMetricSubscribe", request);
        self.execute(req).await
    }

    /// 删除指标订阅配置（DeleteMetricSubscribe）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/126722>
    pub async fn delete_metric_subscribe(
        &self,
        request: crate::DeleteMetricSubscribeRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteMetricSubscribe", request);
        self.execute_no_data(req).await
    }

    /// 预览指标订阅配置（DescribeMetricSubscribePreview）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/126720>
    pub async fn describe_metric_subscribe_preview(
        &self,
        request: crate::DescribeMetricSubscribePreviewRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeMetricSubscribePreviewResponse>> {
        let req = new_sdk_request("DescribeMetricSubscribePreview", request);
        self.execute(req).await
    }

    /// 修改指标订阅配置（ModifyMetricSubscribe）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/126718>
    pub async fn modify_metric_subscribe(
        &self,
        request: crate::ModifyMetricSubscribeRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyMetricSubscribe", request);
        self.execute_no_data(req).await
    }

    /// 获取指标订阅的维度信息（DescribeMetricCorrectDimension）。
    ///
    /// 官方文档的输入、输出参数表均未列出业务字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/126721>
    pub async fn describe_metric_correct_dimension(
        &self,
        request: crate::DescribeMetricCorrectDimensionRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DescribeMetricCorrectDimension", request);
        self.execute_no_data(req).await
    }

    /// 获取指标订阅配置（DescribeMetricSubscribes）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/126719>
    pub async fn describe_metric_subscribes(
        &self,
        request: crate::DescribeMetricSubscribesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeMetricSubscribesResponse>> {
        let req = new_sdk_request("DescribeMetricSubscribes", request);
        self.execute(req).await
    }
}
