//! 仪表盘与仪表盘订阅相关接口。

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// 创建仪表盘（CreateDashboard）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/127511>
    pub async fn create_dashboard(
        &self,
        request: crate::CreateDashboardRequest,
    ) -> SdkResult<SdkResponse<crate::CreateDashboardResponse>> {
        let req = new_sdk_request("CreateDashboard", request);
        self.execute(req).await
    }

    /// 删除仪表盘（DeleteDashboard）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/127510>
    pub async fn delete_dashboard(
        &self,
        request: crate::DeleteDashboardRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteDashboard", request);
        self.execute_no_data(req).await
    }

    /// 修改仪表盘（ModifyDashboard）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/127509>
    pub async fn modify_dashboard(
        &self,
        request: crate::ModifyDashboardRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyDashboard", request);
        self.execute_no_data(req).await
    }

    /// 获取仪表盘（DescribeDashboards）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/95636>
    pub async fn describe_dashboards(
        &self,
        request: crate::DescribeDashboardsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDashboardsResponse>> {
        let req = new_sdk_request("DescribeDashboards", request);
        self.execute(req).await
    }

    /// 创建仪表盘订阅（CreateDashboardSubscribe）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/105781>
    pub async fn create_dashboard_subscribe(
        &self,
        request: crate::CreateDashboardSubscribeRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("CreateDashboardSubscribe", request);
        self.execute_no_data(req).await
    }

    /// 删除仪表盘订阅（DeleteDashboardSubscribe）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/105780>
    pub async fn delete_dashboard_subscribe(
        &self,
        request: crate::DeleteDashboardSubscribeRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteDashboardSubscribe", request);
        self.execute_no_data(req).await
    }

    /// 修改仪表盘订阅（ModifyDashboardSubscribe）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/105778>
    pub async fn modify_dashboard_subscribe(
        &self,
        request: crate::ModifyDashboardSubscribeRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyDashboardSubscribe", request);
        self.execute_no_data(req).await
    }

    /// 获取仪表盘订阅列表，支持分页（DescribeDashboardSubscribes）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/105779>
    pub async fn describe_dashboard_subscribes(
        &self,
        request: crate::DescribeDashboardSubscribesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDashboardSubscribesResponse>> {
        let req = new_sdk_request("DescribeDashboardSubscribes", request);
        self.execute(req).await
    }

    /// 预览仪表盘订阅（SearchDashboardSubscribe）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/105777>
    pub async fn search_dashboard_subscribe(
        &self,
        request: crate::SearchDashboardSubscribeRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("SearchDashboardSubscribe", request);
        self.execute_no_data(req).await
    }
}
