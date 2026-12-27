//! 任务相关接口的请求、响应与数据类型。

use bon::Builder;
use serde::{Deserialize, Serialize};

/// 任务列表中的部分任务支持特定的附加信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TaskAttachInfo {
    /// 附加信息的键。升级任务为 `FastUpgradeStatus`，表示升级类型。
    pub attach_key: Option<String>,
    /// 附加信息的值。`FastUpgradeStatus` 的取值：`1` - 原地升级；`0` - 普通升级。
    pub attach_value: Option<String>,
}

/// 实例任务详情
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TaskDetail {
    /// 错误码。`0` 代表成功，其他对应不同的报错场景。
    pub code: Option<i64>,
    /// 错误信息。
    pub message: Option<String>,
    /// 实例任务 ID。
    pub job_id: Option<i64>,
    /// 实例任务进度。示例值：`100`
    pub progress: Option<i64>,
    /// 实例任务状态。
    ///
    /// - `UNDEFINED`：未定义
    /// - `INITIAL`：初始化
    /// - `RUNNING`：运行中
    /// - `SUCCEED`：执行成功
    /// - `FAILED`：执行失败
    /// - `KILLED`：已终止
    /// - `REMOVED`：已删除
    /// - `PAUSED`：已暂停
    /// - `WAITING`：等待中（可撤销）
    pub task_status: Option<String>,
    /// 实例任务类型。
    ///
    /// - `ROLLBACK`：数据库回档
    /// - `SQL OPERATION`：SQL 操作
    /// - `IMPORT DATA`：数据导入
    /// - `MODIFY PARAM`：参数设置
    /// - `INITIAL`：初始化云数据库实例
    /// - `REBOOT`：重启云数据库实例
    /// - `OPEN GTID`：开启云数据库实例 GTID
    /// - `UPGRADE RO`：只读实例升级
    /// - `BATCH ROLLBACK`：数据库批量回档
    /// - `UPGRADE MASTER`：主实例升级
    /// - `DROP TABLES`：删除云数据库库表
    /// - `SWITCH DR TO MASTER`：灾备实例提升为主
    pub task_type: Option<String>,
    /// 实例任务开始时间。
    pub start_time: Option<String>,
    /// 实例任务结束时间。
    pub end_time: Option<String>,
    /// 任务关联的实例 ID。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instance_ids: Vec<String>,
    /// 异步任务的请求 ID。
    pub async_request_id: Option<String>,
    /// 任务的附加信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub task_attach_info: Vec<TaskAttachInfo>,
}

/// `DescribeAsyncRequestInfo` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/20410>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeAsyncRequestInfoRequest {
    /// 异步任务的请求 ID。
    #[builder(into)]
    pub async_request_id: String,
}

/// `DescribeAsyncRequestInfo` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/20410>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeAsyncRequestInfoResponse {
    /// 任务执行结果。
    ///
    /// - `INITIAL`：初始化
    /// - `RUNNING`：运行中
    /// - `SUCCESS`：执行成功
    /// - `FAILED`：执行失败
    /// - `KILLED`：已终止
    /// - `REMOVED`：已删除
    /// - `PAUSED`：终止中
    /// - `UNDEFINED`：任务已创建但未开始执行；在 `WaitSwitch = true` 场景下，表示任务正在等待维护时间窗到来
    pub status: Option<String>,
    /// 任务执行信息描述。
    pub info: Option<String>,
}

/// `DescribeTasks` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15848>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeTasksRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv`，与云数据库控制台页面中显示的实例 ID 相同，
    /// 可使用查询实例列表接口获取，其值为输出参数中字段 `InstanceId` 的值。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_id: Option<String>,
    /// 异步任务请求 ID，执行云数据库相关操作返回的 `AsyncRequestId`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub async_request_id: Option<String>,
    /// 任务类型，不传值则查询所有任务类型。
    ///
    /// `1` - 数据库回档；`2` - SQL 操作；`3` - 数据导入；`5` - 参数设置；`6` - 初始化云数据库实例；
    /// `7` - 重启云数据库实例；`8` - 开启云数据库实例 GTID；`9` - 只读实例升级；`10` - 数据库批量回档；
    /// `11` - 主实例升级；`12` - 删除云数据库库表；`13` - 灾备实例提升为主。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub task_types: Option<Vec<i64>>,
    /// 任务状态，不传值则查询所有任务状态。
    ///
    /// `-1` - 未定义；`0` - 初始化；`1` - 运行中；`2` - 执行成功；`3` - 执行失败；`4` - 已终止；
    /// `5` - 已删除；`6` - 已暂停。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub task_status: Option<Vec<i64>>,
    /// 第一个任务的开始时间，用于范围查询，时间格式如：`2017-12-31 10:40:01`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub start_time_begin: Option<String>,
    /// 最后一个任务的开始时间，用于范围查询，时间格式如：`2017-12-31 10:40:01`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub start_time_end: Option<String>,
    /// 记录偏移量，默认值为 `0`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 单次请求返回的数量，默认值为 `20`，最大值为 `100`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeTasks` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15848>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeTasksResponse {
    /// 符合查询条件的实例总数。
    pub total_count: Option<u64>,
    /// 返回的实例任务信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub items: Vec<TaskDetail>,
}
