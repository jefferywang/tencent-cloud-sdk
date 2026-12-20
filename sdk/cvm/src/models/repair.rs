//! 维修任务相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// `DescribeTaskInfoRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/87933>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
pub struct DescribeTaskInfoRequest {
    /// 返回数量，最大值为100。关于`Limit`的更进一步介绍请参考 API [简介](https://cloud.tencent.com/document/api/213/15688)中的相关小节。
    #[builder(into)]
    pub limit: i64,
    /// 偏移量。关于`Offset`的更进一步介绍请参考 API [简介](https://cloud.tencent.com/document/api/213/15688)中的相关小节。
    #[builder(into)]
    pub offset: i64,
    /// 按照指定的产品类型查询，支持取值： – `CVM`：云服务器 – `CDH`：专用宿主机 – `CPM2.0`：裸金属云服务器 未传入或为空时，默认查询全部产品类型。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub product: Option<String>,
    /// 按照一个或多个任务状态ID进行过滤。 `TaskStatus`（任务状态ID）与任务状态中文名的对应关系如下： – &#96;1&#96;：待授权 – &#96;2&#96;：处理中 –
    /// &#96;3&#96;：已结束 – &#96;4&#96;：已预约 – &#96;5&#96;：已取消 – &#96;6&#96;：已避免 各任务状态的具体含义，可参考 [任务状态](https://cloud.tencent.com/document/product/213/67789#.E4.BB.BB.E5.8A.A1.E7.8A.B6.E6.80.81)。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub task_status: Option<Vec<i64>>,
    /// 按照一个或多个任务类型ID进行过滤。 `TaskTypeId`（任务类型ID）与任务类型中文名的对应关系如下： – &#96;101&#96;：实例运行隐患 –
    /// &#96;102&#96;：实例运行异常 – &#96;103&#96;：实例硬盘异常 – &#96;104&#96;：实例网络连接异常 – &#96;105&#96;：实例运行预警 –
    /// &#96;106&#96;：实例硬盘预警 – &#96;107&#96;：实例维护升级 各任务类型的具体含义，可参考 [维修任务分类](https://cloud.tencent.com/document/product/213/67789#.E7.BB.B4.E4.BF.AE.E4.BB.BB.E5.8A.A1.E5.88.86.E7.B1.BB)。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub task_type_ids: Option<Vec<i64>>,
    /// 按照一个或者多个任务ID查询。任务ID形如：&#96;rep-xxxxxxxx&#96;。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub task_ids: Option<Vec<String>>,
    /// 按照一个或者多个实例ID查询。实例ID形如：&#96;ins-xxxxxxxx&#96;，可通过 [DescribeInstances](https://cloud.tencent.com/document/api/213/15728) 接口返回值中的`InstanceId`获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_ids: Option<Vec<String>>,
    /// 按照一个或者多个实例名称查询。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub aliases: Option<Vec<String>>,
    /// 时间查询区间的起始位置，会根据任务创建时间`CreateTime`进行过滤，格式为&#96;YYYY-MM-DD
    /// hh:mm:ss&#96;。未传入时默认为当天&#96;00:00:00&#96;。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub start_date: Option<String>,
    /// 时间查询区间的终止位置，会根据任务创建时间`CreateTime`进行过滤，格式为&#96;YYYY-MM-DD hh:mm:ss&#96;。未传入时默认为当前时刻。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub end_date: Option<String>,
    /// 指定返回维修任务列表的排序字段，目前支持： – `CreateTime`：任务创建时间 – `AuthTime`：任务授权时间 – `EndTime`：任务结束时间
    /// 未传入时或为空时，默认按`CreateTime`字段进行排序。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub order_field: Option<String>,
    /// 排序方式，目前支持： – &#96;0&#96;：升序（默认） – &#96;1&#96;：降序 未传入或为空时，默认按升序排序。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub order: Option<i64>,
}

/// `DescribeTaskInfoResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/87933>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
pub struct DescribeTaskInfoResponse {
    /// 查询返回的维修任务总数量。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: i64,
    /// 查询返回的维修任务列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub repair_task_info_set: Vec<RepairTaskInfo>,
}

/// `RepairTaskControlRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/88101>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
pub struct RepairTaskControlRequest {
    /// 待授权任务实例对应的产品类型，支持取值： – `CVM`：云服务器 – `CDH`：专用宿主机 – `CPM2.0`：裸金属云服务器
    #[builder(into)]
    pub product: String,
    /// 指定待操作的实例ID列表，仅允许对列表中的实例ID相关的维修任务发起授权，可通过 [DescribeTaskInfo](https://cloud.tencent.com/document/api/213/87933) 接口返回值中的`InstanceId`获取。
    #[builder(into)]
    pub instance_ids: Vec<String>,
    /// 指定待操作的维修任务ID，可通过 [DescribeTaskInfo](https://cloud.tencent.com/document/api/213/87933) 接口返回值中的`TaskId`获取。
    #[builder(into)]
    pub task_id: String,
    /// 操作类型，当前只支持传入`AuthorizeRepair`。
    #[builder(into)]
    pub operate: String,
    /// 预约授权时间，形如&#96;2023-01-01 12:00:00&#96;。预约时间需晚于当前时间至少5分钟，且在48小时之内。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub order_auth_time: Option<String>,
    /// 附加的授权处理策略，不传或为空时，按默认授权方式进行处理。对于支持弃盘迁移授权的维修任务，当且仅当传入`LossyLocal`时，代表本次授权可允许发起弃盘迁移。 注意： 1.
    /// 指定`TaskSubMethod`为`LossyLocal`调用接口发起**弃盘迁移授权**时，本地盘实例的**所有本地盘数据都会清空**，相当于**重新部署本地盘实例**。 2.
    /// 对于非本地盘实例，或不支持弃盘迁移选项的任务，指定`TaskSubMethod`为`LossyLocal`时接口不会报错，不过后端会自动忽略该参数。 3.
    /// 特别的：如果本地盘实例系统盘是CBS云盘，并且&#96;/etc/fstab&#96;里之前配置了本地盘的自动挂载项，建议可根据业务侧的实际需求，评估是否在对应挂载项追加上`nofail`参数（代表对应挂载点挂载失败不阻塞开机流程）或注释对应的挂载路径。否则授权弃盘迁移后，对应本地盘数据已清空，自动挂载失败会导致实例开机流程失败进入救援模式。具体可参考
    /// [Linux 实例：/etc/fstab 配置错误导致无法登录](https://cloud.tencent.com/document/product/213/72039)。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub task_sub_method: Option<String>,
}

/// `RepairTaskControlResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/88101>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
pub struct RepairTaskControlResponse {
    /// 已完成授权的维修任务ID。
    pub task_id: Option<String>,
}

/// 描述维修任务的相关信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
pub struct RepairTaskInfo {
    /// 维修任务ID
    pub task_id: Option<String>,
    /// 实例ID
    pub instance_id: Option<String>,
    /// 实例名称
    pub alias: Option<String>,
    /// 任务类型ID，与任务类型中文名的对应关系如下： – &#96;101&#96;：实例运行隐患 – &#96;102&#96;：实例运行异常 – &#96;103&#96;：实例硬盘异常 –
    /// &#96;104&#96;：实例网络连接异常 – &#96;105&#96;：实例运行预警 – &#96;106&#96;：实例硬盘预警 – &#96;107&#96;：实例维护升级
    /// 各任务类型的具体含义，可参考 [维修任务分类](https://cloud.tencent.com/document/product/213/67789#.E7.BB.B4.E4.BF.AE.E4.BB.BB.E5.8A.A1.E5.88.86.E7.B1.BB)。
    pub task_type_id: Option<u64>,
    /// 任务类型中文名
    pub task_type_name: Option<String>,
    /// 任务状态ID，与任务状态中文名的对应关系如下： – &#96;1&#96;：待授权 – &#96;2&#96;：处理中 – &#96;3&#96;：已结束 – &#96;4&#96;：已预约
    /// – &#96;5&#96;：已取消 – &#96;6&#96;：已避免 各任务状态的具体含义，可参考 [任务状态](https://cloud.tencent.com/document/product/213/67789#.E4.BB.BB.E5.8A.A1.E7.8A.B6.E6.80.81)。
    pub task_status: Option<u64>,
    /// 设备状态ID，与设备状态中文名的对应关系如下： – &#96;1&#96;：故障中 – &#96;2&#96;：处理中 – &#96;3&#96;：正常 – &#96;4&#96;：已预约 –
    /// &#96;5&#96;：已取消 – &#96;6&#96;：已避免
    pub device_status: Option<u64>,
    /// 操作状态ID，与操作状态中文名的对应关系如下： – &#96;1&#96;：未授权 – &#96;2&#96;：已授权 – &#96;3&#96;：已处理 – &#96;4&#96;：已预约
    /// – &#96;5&#96;：已取消 – &#96;6&#96;：已避免
    pub operate_status: Option<u64>,
    /// 任务创建时间
    pub create_time: Option<String>,
    /// 任务授权时间
    pub auth_time: Option<String>,
    /// 任务结束时间
    pub end_time: Option<String>,
    /// 任务详情
    pub task_detail: Option<String>,
    /// 可用区
    pub zone: Option<String>,
    /// 地域
    pub region: Option<String>,
    /// 所在私有网络ID
    pub vpc_id: Option<String>,
    /// 所在私有网络名称
    pub vpc_name: Option<String>,
    /// 所在子网ID
    pub subnet_id: Option<String>,
    /// 所在子网名称
    pub subnet_name: Option<String>,
    /// 实例公网IP
    pub wan_ip: Option<String>,
    /// 实例内网IP
    pub lan_ip: Option<String>,
    /// 产品类型，支持取值： – `CVM`：云服务器 – `CDH`：专用宿主机 – `CPM2.0`：裸金属云服务器
    pub product: Option<String>,
    /// 任务子类型
    pub task_sub_type: Option<String>,
    /// 任务授权类型，当前`AuthType`和维修任务提供的授权选项的对应关系如下： – &#96;"1"&#96;：仅提供【在线迁移授权】 – &#96;"2"&#96;：仅提供【停机授权】 –
    /// &#96;"3"&#96;：仅提供【在线换盘授权】 – &#96;"4"&#96;：提供【停机换盘授权】（默认）、【弃盘迁移授权】（可选） –
    /// &#96;"5"&#96;：提供【停机授权】（默认）、【弃盘迁移授权】（可选） – &#96;"6"&#96;：仅提供【在线维护授权】 –
    /// &#96;"7"&#96;：提供【在线维护授权】（默认）、【停机授权】（可选） – &#96;"8"&#96;：仅提供【弃盘迁移授权】
    pub auth_type: Option<u64>,
    /// 授权渠道，支持取值： – `Waiting_auth`：待授权 – `Customer_auth`：客户操作授权 – `System_mandatory_auth`：系统默认授权 –
    /// `Pre_policy_auth`：预置策略授权
    pub auth_source: Option<String>,
}
