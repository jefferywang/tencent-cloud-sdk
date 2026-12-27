//! 监控相关接口。

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// 查询云数据库物理机当天的监控信息（DescribeDeviceMonitorInfo）。
    ///
    /// 暂只支持内存 488G、硬盘 6T 的实例查询。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/32668>
    pub async fn describe_device_monitor_info(
        &self,
        request: crate::DescribeDeviceMonitorInfoRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDeviceMonitorInfoResponse>> {
        let req = new_sdk_request("DescribeDeviceMonitorInfo", request);
        self.execute(req).await
    }
}
