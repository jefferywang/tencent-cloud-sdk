//! 维修任务相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/213/15689>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// DescribeTaskInfo 本接口 (DescribeTaskInfo) 用于查询云服务器维修任务列表及详细信息。 –
    /// 可以根据实例ID、实例名称或任务状态等信息来查询维修任务列表。过滤信息详情可参考入参说明。 – 如果参数为空，返回当前用户一定数量（`Limit`所指定的数量，默认为20）的维修任务列表。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/87933>
    pub async fn describe_task_info(
        &self,
        request: crate::DescribeTaskInfoRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeTaskInfoResponse>> {
        let req = new_sdk_request("DescribeTaskInfo", request);
        self.execute(req).await
    }

    /// RepairTaskControl 本接口（RepairTaskControl）用于对待授权状态的维修任务进行授权操作。 –
    /// 仅当任务状态处于`待授权`状态时，可通过此接口对待授权的维修任务进行授权。 – 调用时需指定产品类型、实例ID、维修任务ID、操作类型。 –
    /// 可授权立即处理，或提前预约计划维护时间之前的指定时间进行处理（预约时间需晚于当前时间至少5分钟，且在48小时之内）。 – 针对不同类型的维修任务，提供的可选授权处理策略可参见
    /// [维修任务类型与处理策略](https://cloud.tencent.com/document/product/213/67789)。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/88101>
    pub async fn repair_task_control(
        &self,
        request: crate::RepairTaskControlRequest,
    ) -> SdkResult<SdkResponse<crate::RepairTaskControlResponse>> {
        let req = new_sdk_request("RepairTaskControl", request);
        self.execute(req).await
    }
}
