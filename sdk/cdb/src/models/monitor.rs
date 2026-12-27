//! 监控相关接口的请求、响应与数据类型。

use bon::Builder;
use serde::{Deserialize, Serialize};

/// 实例 CPU 平均使用率
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DeviceCpuRateInfo {
    /// CPU 核编号。
    pub cpu_core: Option<i64>,
    /// CPU 使用率。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub rate: Vec<i64>,
}

/// CPU 负载
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DeviceCpuInfo {
    /// 实例 CPU 平均使用率。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub rate: Vec<DeviceCpuRateInfo>,
    /// 实例 CPU 监控数据。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub load: Vec<i64>,
}

/// 实例磁盘监控数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DeviceDiskInfo {
    /// 平均每秒有百分之几的时间用于 IO 操作。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub io_ratio_per_sec: Vec<i64>,
    /// 平均每次设备 I/O 操作的等待时间 × 100，单位为毫秒。
    ///
    /// 例如：该值为 201，表示平均每次 I/O 操作等待时间为 201/100 = 2.01 毫秒。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub io_wait_time: Vec<i64>,
    /// 磁盘平均每秒完成的读操作次数总和 × 100。
    ///
    /// 例如：该值为 2002，表示磁盘平均每秒完成读操作为 2002/100 = 20.02 次。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub read: Vec<i64>,
    /// 磁盘平均每秒完成的写操作次数总和 × 100。
    ///
    /// 例如：该值为 30001，表示磁盘平均每秒完成写操作为 30001/100 = 300.01 次。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub write: Vec<i64>,
    /// 磁盘空间容量，每两个一组，第一个为已使用容量，第二个为磁盘总容量。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub capacity_ratio: Vec<i64>,
}

/// 实例所在物理机内存监控信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DeviceMemInfo {
    /// 总内存大小。`free` 命令中 `Mem:` 一行 `total` 的值，单位：KB。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total: Vec<i64>,
    /// 已使用内存。`free` 命令中 `Mem:` 一行 `used` 的值，单位：KB。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub used: Vec<i64>,
}

/// 实例所在物理机网络监控信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DeviceNetInfo {
    /// TCP 连接数。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub conn: Vec<i64>,
    /// 网卡入包量，单位：个/秒。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub package_in: Vec<i64>,
    /// 网卡出包量，单位：个/秒。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub package_out: Vec<i64>,
    /// 入流量，单位：kbps。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub flow_in: Vec<i64>,
    /// 出流量，单位：kbps。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub flow_out: Vec<i64>,
}

/// `DescribeDeviceMonitorInfo` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/32668>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDeviceMonitorInfoRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv`，与云数据库控制台页面中显示的实例 ID 相同。
    #[builder(into)]
    pub instance_id: String,
    /// 返回当天最近 `count` 个 5 分钟粒度的监控数据。
    ///
    /// 最小值 `1`，最大值 `288`，不传该参数默认返回当天所有 5 分钟粒度监控数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub count: Option<u64>,
}

/// `DescribeDeviceMonitorInfo` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/32668>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDeviceMonitorInfoResponse {
    /// 实例 CPU 监控数据。
    pub cpu: Option<DeviceCpuInfo>,
    /// 实例内存监控数据。
    pub mem: Option<DeviceMemInfo>,
    /// 实例网络监控数据。
    pub net: Option<DeviceNetInfo>,
    /// 实例磁盘监控数据。
    pub disk: Option<DeviceDiskInfo>,
}
