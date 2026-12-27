//! 投递 COS、SCF、DLC 任务相关接口的请求、响应与数据类型。

use bon::Builder;
use serde::{Deserialize, Serialize};

use super::common::Filter;

/// `CreateShipper` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/58747>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateShipperRequest {
    /// 创建的投递规则所属的日志主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub topic_id: String,
    /// COS 存储桶，如 `examplebucket-1250000000`。
    #[builder(into)]
    pub bucket: String,
    /// 投递规则投递的新的目录前缀。仅支持 `0-9A-Za-z-_/`，最大支持 256 个字符。
    #[builder(into)]
    pub prefix: String,
    /// 投递规则的名字。最大支持 255 个字符。
    #[builder(into)]
    pub shipper_name: String,
    /// 投递的时间间隔，单位：秒，默认 `300`，范围 300 ～ 900。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub interval: Option<u64>,
    /// 投递的文件的最大值，单位：MB，默认 `256`，范围 5 ～ 256。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub max_size: Option<u64>,
    /// 投递日志的过滤规则，匹配的日志进行投递。
    ///
    /// 各规则之间是 and 关系，最多 5 个，数组为空则表示不过滤而全部投递。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filter_rules: Option<Vec<FilterRuleInfo>>,
    /// 投递日志的分区规则，支持 strftime 的时间格式表示，如 `%Y%m%d`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub partition: Option<String>,
    /// 投递日志的压缩配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub compress: Option<CompressInfo>,
    /// 投递日志的内容格式配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub content: Option<ContentInfo>,
    /// 投递文件命名配置。`0`：随机数命名（默认）；`1`：投递时间命名。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filename_mode: Option<u64>,
    /// 投递数据范围的开始时间点，秒级时间戳，不能超出日志主题的生命周期起点。默认为新建投递任务的时间。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub start_time: Option<i64>,
    /// 投递数据范围的结束时间点，秒级时间戳，不能填写未来时间。默认为持续投递，即无限。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub end_time: Option<i64>,
    /// 对象存储类型，默认值为 `STANDARD`。
    ///
    /// 参考值：`STANDARD`、`STANDARD_IA`、`ARCHIVE`、`DEEP_ARCHIVE`、`MAZ_STANDARD`、`MAZ_STANDARD_IA`、
    /// `INTELLIGENT_TIERING`、`MAZ_INTELLIGENT_TIERING`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub storage_type: Option<String>,
    /// 角色访问描述名，如 `qcs::cam::uin/${uin}:roleName/xxxtest`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub role_arn: Option<String>,
    /// 外部 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub external_id: Option<String>,
    /// 用于生成投递到 COS 的文件路径中的时间变量的时区，如 `UTC+08:00`，可选值见官方文档。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub time_zone: Option<String>,
    /// 对写入 COS 的原始数据进行预过滤处理。
    #[serde(rename = "DSLFilter", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dsl_filter: Option<String>,
}

/// `CreateShipper` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/58747>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateShipperResponse {
    /// 投递任务 ID。
    pub shipper_id: Option<String>,
}

/// `DeleteShipper` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/58746>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteShipperRequest {
    /// 投递规则 ID。通过 `DescribeShippers` 获取。
    #[builder(into)]
    pub shipper_id: String,
}

/// `ModifyShipper` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/58743>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyShipperRequest {
    /// 投递规则 ID。通过 `DescribeShippers` 获取。
    #[builder(into)]
    pub shipper_id: String,
    /// COS 存储桶，如 `examplebucket-1250000000`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub bucket: Option<String>,
    /// 投递规则投递的新的目录前缀。仅支持 `0-9A-Za-z-_/`，最大支持 256 个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub prefix: Option<String>,
    /// 投递规则的开关状态。`true`：开启投递任务；`false`：关闭投递任务。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub status: Option<bool>,
    /// 投递规则的名字。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub shipper_name: Option<String>,
    /// 投递的时间间隔，单位：秒，默认 `300`，范围 300 ～ 900。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub interval: Option<u64>,
    /// 投递的文件的最大值，单位：MB，默认 `256`，范围 5 ～ 256。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub max_size: Option<u64>,
    /// 投递日志的过滤规则，匹配的日志进行投递。
    ///
    /// 各规则之间是 and 关系，最多 5 个，数组为空则表示不过滤而全部投递。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filter_rules: Option<Vec<FilterRuleInfo>>,
    /// 投递日志的分区规则，支持 strftime 的时间格式表示，如 `%Y%m%d`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub partition: Option<String>,
    /// 投递日志的压缩配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub compress: Option<CompressInfo>,
    /// 投递日志的内容格式配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub content: Option<ContentInfo>,
    /// 投递文件命名配置。`0`：随机数命名；`1`：投递时间命名。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filename_mode: Option<u64>,
    /// 对象存储类型，默认值为 `STANDARD`。
    ///
    /// 参考值：`STANDARD`、`STANDARD_IA`、`ARCHIVE`、`DEEP_ARCHIVE`、`MAZ_STANDARD`、`MAZ_STANDARD_IA`、
    /// `INTELLIGENT_TIERING`、`MAZ_INTELLIGENT_TIERING`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub storage_type: Option<String>,
    /// 角色访问描述名，如 `qcs::cam::uin/${uin}:roleName/xxxtest`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub role_arn: Option<String>,
    /// 外部 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub external_id: Option<String>,
    /// 用于生成投递到 COS 的文件路径中的时间变量的时区，如 `UTC+08:00`，可选值见官方文档。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub time_zone: Option<String>,
    /// 对写入 COS 的原始数据进行预过滤处理。
    #[serde(rename = "DSLFilter", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dsl_filter: Option<String>,
}

/// `DescribeShippers` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/58744>
#[derive(Debug, Clone, Default, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeShippersRequest {
    /// 过滤条件。每次请求的 Filters 的上限为 10，Filter.Values 的上限为 10。
    ///
    /// - `shipperName`：按照投递规则名称过滤
    /// - `shipperId`：按照投递规则 ID 过滤
    /// - `topicId`：按照日志主题过滤
    /// - `taskStatus`：按照任务运行状态过滤。`0`：停止；`1`：运行中；`2`：异常
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
    /// 分页的偏移量，默认值为 `0`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页单页的限制数目，默认值为 `20`，最大值 `100`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 过滤字段是否为精确匹配。`0`：`shipperName` 模糊匹配（默认）；`1`：`shipperName` 精确匹配。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub precise_search: Option<u64>,
}

/// `DescribeShippers` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/58744>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeShippersResponse {
    /// 投递规则列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub shippers: Vec<ShipperInfo>,
    /// 本次查询获取到的总数。
    pub total_count: Option<u64>,
}

/// `DescribeShipperTasks` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/58745>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeShipperTasksRequest {
    /// 投递规则 ID。通过 `DescribeShippers` 获取。
    #[builder(into)]
    pub shipper_id: String,
    /// 查询的开始时间戳，毫秒，支持最近 3 天的查询，必须小于 `end_time`。
    pub start_time: i64,
    /// 查询的结束时间戳，毫秒，必须大于 `start_time`。
    pub end_time: i64,
}

/// `DescribeShipperTasks` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/58745>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeShipperTasksResponse {
    /// 投递任务列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tasks: Vec<ShipperTaskInfo>,
}

/// `RetryShipperTask` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/58742>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct RetryShipperTaskRequest {
    /// 投递规则 ID。通过 `DescribeShippers` 获取。
    #[builder(into)]
    pub shipper_id: String,
    /// 投递任务 ID。通过 `DescribeShipperTasks` 获取。
    #[builder(into)]
    pub task_id: String,
}

/// `CreateDeliverCloudFunction` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/101967>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateDeliverCloudFunctionRequest {
    /// 投递规则属于的日志主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub topic_id: String,
    /// 投递的云函数名字。仅支持事件函数。
    #[builder(into)]
    pub function_name: String,
    /// 命名空间。
    #[builder(into)]
    pub namespace: String,
    /// 函数版本，如 `$LATEST`。
    #[builder(into)]
    pub qualifier: String,
    /// 投递最长等待时间，单位：秒，默认 `60`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub timeout: Option<u64>,
    /// 投递最大消息数，默认为 `100`，支持范围 `[1, 10000]`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub max_msg_num: Option<u64>,
}

/// `CreateDlcDeliver` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/125886>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateDlcDeliverRequest {
    /// 日志主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub topic_id: String,
    /// 名称，长度不超过 64 字符，以字母开头，接受 `0-9`、`a-z`、`A-Z`、`_`、`-` 和中文字符。
    #[builder(into)]
    pub name: String,
    /// 投递类型。`0`：批投递；`1`：实时投递。
    pub deliver_type: u64,
    /// 投递时间范围的开始时间，秒级时间戳。
    pub start_time: i64,
    /// DLC 配置信息。
    pub dlc_info: DlcInfo,
    /// 投递文件大小，单位：MB。`deliver_type` 为 `0` 时必填，范围 5 ～ 256。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub max_size: Option<u64>,
    /// 投递间隔，单位：秒。`deliver_type` 为 `0` 时必填，范围 300 ～ 900。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub interval: Option<u64>,
    /// 投递时间范围的结束时间，秒级时间戳。为空表示不限时，不为空时需要大于 `start_time`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub end_time: Option<i64>,
    /// 是否开启投递服务日志。`1`：关闭；`2`：开启（默认）。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub has_services_log: Option<u64>,
    /// 自动创建 DLC 字段，默认 `false`。开启后日志中有新增字段时，系统自动将其投递至 DLC。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub auto_create_field: Option<bool>,
    /// 将投递失败的日志存储至 DLC 表。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dlc_fail_handle: Option<DlcFailHandle>,
    /// 日志预过滤，对写入的原始数据进行预过滤处理。
    #[serde(rename = "DSLFilter", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dsl_filter: Option<String>,
}

/// `CreateDlcDeliver` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/125886>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateDlcDeliverResponse {
    /// 配置 ID。
    pub task_id: Option<String>,
}

/// `DeleteDlcDeliver` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/125885>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteDlcDeliverRequest {
    /// 日志主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub topic_id: String,
    /// 任务 ID。
    #[builder(into)]
    pub task_id: String,
}

/// `ModifyDlcDeliver` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/125883>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyDlcDeliverRequest {
    /// 日志主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub topic_id: String,
    /// 任务 ID。
    #[builder(into)]
    pub task_id: String,
    /// 名称，长度不超过 64 字符，以字母开头，接受 `0-9`、`a-z`、`A-Z`、`_`、`-` 和中文字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 投递类型。`0`：批投递；`1`：实时投递。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub deliver_type: Option<u64>,
    /// 投递时间范围的开始时间，秒级时间戳。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub start_time: Option<i64>,
    /// 投递时间范围的结束时间，秒级时间戳。为空表示不限时。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub end_time: Option<i64>,
    /// 投递文件大小，单位：MB。`deliver_type` 为 `0` 时必填，范围 5 ～ 256。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub max_size: Option<u64>,
    /// 投递间隔，单位：秒。`deliver_type` 为 `0` 时必填，范围 300 ～ 900。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub interval: Option<u64>,
    /// DLC 配置信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dlc_info: Option<DlcInfo>,
    /// 是否开启投递服务日志。`1`：关闭；`2`：开启（默认）。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub has_services_log: Option<u64>,
    /// 任务状态。`1`：运行；`2`：停止。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub status: Option<u64>,
    /// 自动创建 DLC 字段，默认 `false`。开启后日志中有新增字段时，系统自动将其投递至 DLC。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub auto_create_field: Option<bool>,
    /// 将投递失败的日志存储至 DLC 表。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dlc_fail_handle: Option<DlcFailHandle>,
    /// 日志预过滤，对写入的原始数据进行预过滤处理。
    #[serde(rename = "DSLFilter", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dsl_filter: Option<String>,
}

/// `DescribeDlcDelivers` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/125884>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDlcDeliversRequest {
    /// 日志主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub topic_id: String,
    /// 过滤条件。每次请求的 Filters 的上限为 10，Filter.Values 的上限为 10。
    ///
    /// - `taskId`：按照任务 ID 过滤
    /// - `name`：按照任务名称过滤
    /// - `tableName`：按照数据表过滤
    /// - `statusFlag`：按照状态过滤。`1`：RUNNING；`2`：STOPPED；`3`：FINISHED；`4`：FAILED
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
    /// 分页的偏移量，默认值为 `0`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页单页限制数目，默认值为 `20`，最大值 `100`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeDlcDelivers` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/125884>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDlcDeliversResponse {
    /// 投递 DLC 任务配置列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub infos: Vec<DlcDeliverInfo>,
    /// 符合条件的配置总数。
    pub total: Option<u64>,
}

/// 投递日志的过滤规则
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct FilterRuleInfo {
    /// 过滤规则 Key。
    #[builder(into)]
    pub key: String,
    /// 过滤规则。
    #[builder(into)]
    pub regex: String,
    /// 过滤规则 Value。
    #[builder(into)]
    pub value: String,
}

/// 投递日志的压缩配置
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CompressInfo {
    /// 压缩格式，支持 `gzip`、`lzop`、`snappy` 和 `none`（不压缩）。
    #[builder(into)]
    pub format: String,
}

/// 投递日志的内容格式配置
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ContentInfo {
    /// 内容格式，支持 `json`、`csv`、`parquet`。
    #[builder(into)]
    pub format: String,
    /// csv 格式内容描述。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub csv: Option<CsvInfo>,
    /// json 格式内容描述。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub json: Option<JsonInfo>,
    /// parquet 格式内容描述。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub parquet: Option<ParquetInfo>,
}

/// csv 内容描述
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CsvInfo {
    /// csv 首行是否打印 key。
    pub print_key: bool,
    /// 每列 key 的名字。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    #[builder(into)]
    pub keys: Vec<String>,
    /// 各字段间的分隔符。
    #[builder(into)]
    pub delimiter: String,
    /// 若字段内容中包含分隔符，则使用该转义符包裹该字段，只能填写单引号、双引号、空字符串。
    #[builder(into)]
    pub escape_char: String,
    /// 对于上面指定的不存在字段使用该内容填充。
    #[builder(into)]
    pub non_existing_field: String,
}

/// JSON 类型描述
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct JsonInfo {
    /// 启用标志。
    pub enable_tag: bool,
    /// 元数据信息列表。
    ///
    /// - `SOURCE`：日志采集的源 IP
    /// - `FILENAME`：日志采集的文件名
    /// - `TIMESTAMP`：日志时间戳（毫秒级别 Unix 时间戳）
    /// - `HOSTNAME`：日志来源机器名称，需使用 2.7.4 及以上版本的 LogListener 才会采集该字段
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    #[builder(into)]
    pub meta_fields: Vec<String>,
    /// 投递 JSON 格式。`0`：字符串方式投递；`1`：以结构化方式投递。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub json_type: Option<u64>,
}

/// Parquet 内容
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ParquetInfo {
    /// Parquet 键值描述数组。
    #[builder(into)]
    pub parquet_key_info: Vec<ParquetKeyInfo>,
}

/// Parquet 内容描述
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ParquetKeyInfo {
    /// 键值名称。
    #[builder(into)]
    pub key_name: String,
    /// 数据类型，目前支持 `string`、`boolean`、`int32`、`int64`、`float`、`double`。
    #[builder(into)]
    pub key_type: String,
    /// 解析失败赋值信息。
    #[builder(into)]
    pub key_non_existing_field: String,
}

/// 投递 COS 规则
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ShipperInfo {
    /// 投递规则 ID。
    pub shipper_id: Option<String>,
    /// 日志主题 ID。
    pub topic_id: Option<String>,
    /// 投递的 bucket 地址。
    pub bucket: Option<String>,
    /// 投递的前缀目录。
    pub prefix: Option<String>,
    /// 投递规则的名字。
    pub shipper_name: Option<String>,
    /// 投递的时间间隔，单位：秒。
    pub interval: Option<u64>,
    /// 投递的文件的最大值，单位：MB。
    pub max_size: Option<u64>,
    /// 是否生效。
    pub status: Option<bool>,
    /// 投递日志的过滤规则。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub filter_rules: Vec<FilterRuleInfo>,
    /// 投递日志的分区规则，支持 strftime 的时间格式表示。
    pub partition: Option<String>,
    /// 投递日志的压缩配置。
    pub compress: Option<CompressInfo>,
    /// 投递日志的内容格式配置。
    pub content: Option<ContentInfo>,
    /// 投递日志的创建时间。格式：`YYYY-MM-DD HH:MM:SS`。
    pub create_time: Option<String>,
    /// 投递文件命名配置。`0`：随机数命名（默认）；`1`：投递时间命名。
    pub filename_mode: Option<u64>,
    /// 投递数据范围的开始时间点，秒级时间戳。
    pub start_time: Option<i64>,
    /// 投递数据范围的结束时间点，秒级时间戳。
    pub end_time: Option<i64>,
    /// 历史数据投递的进度，仅当选择的数据中有历史数据时才有效。
    pub progress: Option<f64>,
    /// 历史数据全部投递完成剩余的时间，单位：秒，仅当选择的数据中有历史数据时才有效。
    pub remain_time: Option<i64>,
    /// 历史任务状态。
    ///
    /// `0`：实时任务；`1`：任务准备中；`2`：任务运行中；`3`：任务运行异常；`4`：任务运行结束。
    pub history_status: Option<u64>,
    /// 对象存储类型，默认值为 `STANDARD`。
    pub storage_type: Option<String>,
    /// 角色访问描述名。
    pub role_arn: Option<String>,
    /// 外部 ID。
    pub external_id: Option<String>,
    /// 任务运行状态。`0`：停止；`1`：运行中；`2`：异常。
    pub task_status: Option<u64>,
    /// 用于生成投递到 COS 的文件路径中的时间变量的时区，如 `UTC+08:00`。
    pub time_zone: Option<String>,
    /// 对写入 COS 的原始数据进行预过滤处理。
    #[serde(rename = "DSLFilter")]
    pub dsl_filter: Option<String>,
}

/// 投递 COS 任务信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ShipperTaskInfo {
    /// 投递任务 ID。
    pub task_id: Option<String>,
    /// 投递信息 ID。
    pub shipper_id: Option<String>,
    /// 日志主题 ID。
    pub topic_id: Option<String>,
    /// 本批投递的日志的开始时间戳，毫秒。
    pub range_start: Option<i64>,
    /// 本批投递的日志的结束时间戳，毫秒。
    pub range_end: Option<i64>,
    /// 本次投递任务的开始时间戳，毫秒。
    pub start_time: Option<i64>,
    /// 本次投递任务的结束时间戳，毫秒。
    pub end_time: Option<i64>,
    /// 本次投递的结果。`success`：任务成功；`running`：任务处理中；`failed`：任务失败。
    pub status: Option<String>,
    /// 结果的详细信息。
    pub message: Option<String>,
}

/// 数据湖计算服务（DLC）导入配置信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DlcInfo {
    /// DLC 表信息。
    pub table_info: DlcTableInfo,
    /// DLC 数据字段信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    #[builder(into)]
    pub field_infos: Vec<DlcFiledInfo>,
    /// DLC 分区信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    #[builder(into)]
    pub partition_infos: Vec<DlcPartitionInfo>,
    /// DLC 分区额外信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub partition_extra: Option<DlcPartitionExtra>,
}

/// 数据湖计算服务（DLC）数据表配置信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DlcTableInfo {
    /// 数据目录。
    #[builder(into)]
    pub data_directory: String,
    /// 数据库。
    #[builder(into)]
    pub database_name: String,
    /// 数据表。
    #[builder(into)]
    pub table_name: String,
}

/// 数据湖计算服务（DLC）数据字段配置信息
///
/// 类型名沿用官方拼写 `DlcFiledInfo`。
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DlcFiledInfo {
    /// CLS 日志中的字段名。
    #[builder(into)]
    pub cls_field: String,
    /// 数据湖计算服务表的列名。
    #[builder(into)]
    pub dlc_field: String,
    /// 数据湖计算服务字段类型，如 `int`、`string`、`struct`，参考 DLC Column 中的 Type 定义。
    #[builder(into)]
    pub dlc_field_type: String,
    /// 解析失败填充字段。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub fill_field: Option<String>,
    /// 是否禁用。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub disable: Option<bool>,
}

/// 数据湖计算服务（DLC）数据分区配置
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DlcPartitionInfo {
    /// CLS 日志中的字段名。
    #[builder(into)]
    pub cls_field: String,
    /// DLC 表的列名。
    #[builder(into)]
    pub dlc_field: String,
    /// 字段类型，如 `int`、`string`、`array`，参考 DLC Column 中的 Type 定义。
    #[builder(into)]
    pub dlc_field_type: String,
}

/// 数据湖计算服务（DLC）数据分区额外信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DlcPartitionExtra {
    /// 时间格式，如 `%Y-%m-%d %H:%M:%S.%f`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub time_format: Option<String>,
    /// 时间时区，如 `UTC+08:00`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub time_zone: Option<String>,
}

/// DLC 投递失败处理信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DlcFailHandle {
    /// 是否将投递失败的日志存储至 DLC 表，默认 `false`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub store_to_dlc: Option<bool>,
    /// DLC 表信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dlc_fail_table_info: Option<DlcFailTableInfo>,
}

/// DLC 失败日志存储表信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DlcFailTableInfo {
    /// DLC 的表名称。
    #[builder(into)]
    pub table_name: String,
    /// 表中的字段名称，字段类型必须是 String 类型。
    #[builder(into)]
    pub field_name: String,
}

/// 投递 DLC 任务配置信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DlcDeliverInfo {
    /// 任务 ID。
    pub task_id: Option<String>,
    /// 账号 ID。
    pub uin: Option<u64>,
    /// 日志主题 ID。
    pub topic_id: Option<String>,
    /// 任务名称。
    pub name: Option<String>,
    /// 投递类型。
    ///
    /// 官方在此处的说明为 `0`：实时投递；`1`：历史投递，与创建接口的说明（`0`：批投递；`1`：实时投递）不同。
    pub deliver_type: Option<u64>,
    /// 投递文件大小，单位：MB。
    pub max_size: Option<u64>,
    /// 投递间隔，单位：秒。
    pub interval: Option<u64>,
    /// 投递时间范围的开始时间，秒级时间戳。
    pub start_time: Option<i64>,
    /// 投递时间范围的结束时间，秒级时间戳。
    pub end_time: Option<i64>,
    /// DLC 配置信息。
    pub dlc_info: Option<DlcInfo>,
    /// 是否开启投递服务日志。`1`：关闭；`2`：开启。
    pub has_services_log: Option<u64>,
    /// 任务状态。
    pub status: Option<u64>,
    /// 任务进度，历史投递任务生效。
    pub progress: Option<u64>,
    /// 日志主题类型。`0`：标准主题；`1`：指标主题。
    pub biz_type: Option<u64>,
    /// 任务创建时间，秒级时间戳。
    pub create_time: Option<i64>,
    /// 任务修改时间，秒级时间戳。
    pub update_time: Option<i64>,
    /// 自动创建 DLC 字段，默认 `false`。
    pub auto_create_field: Option<bool>,
    /// 将投递失败的日志存储至 DLC 表。
    pub dlc_fail_handle: Option<DlcFailHandle>,
    /// 日志预过滤，对写入的原始数据进行预过滤处理。
    #[serde(rename = "DSLFilter")]
    pub dsl_filter: Option<String>,
}
