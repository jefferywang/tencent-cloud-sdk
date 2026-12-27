//! 事件通知相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/266/31753>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// DescribeEventConfig 查询事件通知配置。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/55296>
    pub async fn describe_event_config(
        &self,
        request: crate::DescribeEventConfigRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeEventConfigResponse>> {
        let req = new_sdk_request("DescribeEventConfig", request);
        self.execute(req).await
    }

    /// DescribeEventsState 获取事件通知状态。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/48758>
    pub async fn describe_events_state(
        &self,
        request: crate::DescribeEventsStateRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeEventsStateResponse>> {
        let req = new_sdk_request("DescribeEventsState", request);
        self.execute(req).await
    }

    /// ModifyEventConfig 修改事件通知配置。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/55244>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_event_config(
        &self,
        request: crate::ModifyEventConfigRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyEventConfig", request);
        self.execute_no_data(req).await
    }

    /// ConfirmEvents 确认事件通知。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/33434>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn confirm_events(
        &self,
        request: crate::ConfirmEventsRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ConfirmEvents", request);
        self.execute_no_data(req).await
    }

    /// PullEvents 拉取事件通知。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/33433>
    pub async fn pull_events(
        &self,
        request: crate::PullEventsRequest,
    ) -> SdkResult<SdkResponse<crate::PullEventsResponse>> {
        let req = new_sdk_request("PullEvents", request);
        self.execute(req).await
    }
}
