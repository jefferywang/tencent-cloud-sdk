//! 多个分组共用的数据类型。

use bon::Builder;
use serde::{Deserialize, Serialize};

use super::collect_types::AdvanceFilterRuleInfo;

/// 创建资源实例时同时绑定的标签对说明
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Tag {
    /// 标签键。
    #[builder(into)]
    pub key: String,
    /// 标签值。
    #[builder(into)]
    pub value: String,
}

/// 过滤器
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct Filter {
    /// 需要过滤的字段。
    #[builder(into)]
    pub key: String,
    /// 需要过滤的值。
    #[builder(into)]
    pub values: Vec<String>,
}

/// 元数据信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MetaTagInfo {
    /// 元数据 key。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub key: Option<String>,
    /// 元数据 value。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub value: Option<String>,
}

/// 日志提取规则
///
/// 用于日志采集配置，也用于 COS、AWS S3 数据导入。
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ExtractRuleInfo {
    /// 时间字段的 key 名字，`time_key` 和 `time_format` 必须成对出现。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub time_key: Option<String>,
    /// 时间字段的格式，参考 C 语言的 `strftime` 函数对于时间的格式说明，如 `%Y-%m-%d %H:%M:%S`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub time_format: Option<String>,
    /// 分隔符类型日志的分隔符，只有日志类型为 `delimiter_log` 时有效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub delimiter: Option<String>,
    /// 整条日志匹配规则，只有日志类型为 `fullregex_log` 时有效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub log_regex: Option<String>,
    /// 行首匹配规则，只有日志类型为 `multiline_log` 或 `fullregex_log` 时有效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub begin_regex: Option<String>,
    /// 取的每个字段的 key 名字，为空的 key 代表丢弃这个字段。限制 100 个。
    ///
    /// 只有日志类型为 `delimiter_log` 时有效，`json_log` 的日志使用 JSON 本身的 key。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub keys: Option<Vec<String>>,
    /// 日志过滤规则列表（旧版），需要过滤日志的 key 及其对应的 regex。
    ///
    /// 2.9.3 及以上版本 LogListener 建议使用 `advance_filter_rules`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filter_key_regex: Option<Vec<KeyRegexInfo>>,
    /// 解析失败日志是否上传，`true` 表示上传，`false` 表示不上传。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub un_match_up_load_switch: Option<bool>,
    /// 失败日志的 key，当 `un_match_up_load_switch` 为 `true` 时必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub un_match_log_key: Option<String>,
    /// 增量采集模式下的回溯数据量，默认 `-1`（全量采集）。
    ///
    /// 其他非负数表示增量采集（从最新的位置往前采集的字节数），最大支持 `1073741824`（1G）。COS 导入不支持此字段。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub backtracking: Option<i64>,
    /// 是否为 GBK 编码。`0`：否（表示 UTF-8 编码），`1`：是。COS 导入不支持此字段。
    #[serde(rename = "IsGBK", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub is_gbk: Option<i64>,
    /// 是否为标准 JSON。`0`：否，`1`：是。
    ///
    /// 标准 JSON 指采集器使用业界标准开源解析器解析，非标 JSON 指使用 CLS 自研解析器解析，建议使用标准 JSON。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub json_standard: Option<i64>,
    /// syslog 传输协议，取值为 `tcp` 或者 `udp`。
    ///
    /// 只有在日志类型为 `service_syslog` 时生效，适用于创建、修改采集规则配置。COS 导入不支持此字段。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub protocol: Option<String>,
    /// syslog 系统日志采集指定采集器监听的地址和端口，形式：`[ip]:[port]`。
    ///
    /// 只有在日志类型为 `service_syslog` 时生效，适用于创建、修改采集规则配置。COS 导入不支持此字段。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub address: Option<String>,
    /// syslog 解析协议。
    ///
    /// - `rfc3164`：使用 RFC3164 协议解析日志
    /// - `rfc5424`：使用 RFC5424 协议解析日志
    /// - `auto`：自动匹配 rfc3164 或者 rfc5424 其中一种协议
    ///
    /// 只有在日志类型为 `service_syslog` 时生效，适用于创建、修改采集规则配置。COS 导入不支持此字段。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub parse_protocol: Option<String>,
    /// 元数据类型。COS 导入不支持此字段。
    ///
    /// - `0`：不使用元数据信息
    /// - `1`：使用机器组元数据
    /// - `2`：使用用户自定义元数据
    /// - `3`：使用采集配置路径
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub metadata_type: Option<i64>,
    /// 采集配置路径正则表达式。`metadata_type` 为 `3` 时必填。COS 导入不支持此字段。
    ///
    /// 用 `()` 标识路径中目标字段对应的正则表达式，解析时视为捕获组，并以 `TAG.{i}:{目标字段}` 的形式与日志一起上报。
    /// 可通过命名捕获组 `(?<{键名}>{正则})` 自定义键名。最多支持 5 个捕获组。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub path_regex: Option<String>,
    /// 用户自定义元数据信息。`metadata_type` 为 `2` 时必填。COS 导入不支持此字段。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub meta_tags: Option<Vec<MetaTagInfo>>,
    /// Windows 事件日志采集规则，只有在日志类型为 `windows_event_log` 时生效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub event_log_rules: Option<Vec<EventLog>>,
    /// 日志过滤规则列表（新版）。
    ///
    /// 2.9.3 以下版本 LogListener 不支持，请使用 `filter_key_regex`。
    /// 自建 K8S 采集配置（`CreateConfigExtra`、`ModifyConfigExtra`）不支持此字段。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub advance_filter_rules: Option<Vec<AdvanceFilterRuleInfo>>,
    /// 原始日志的键名称。COS 导入不支持此字段。
    ///
    /// 所有原始日志均以指定的键名称作为 Key、原始日志内容作为 Value 进行上传，为空时表示不开启原始日志上传。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub raw_log_key: Option<String>,
    /// 采集范围。空数组表示采集全部 Unit，非空数组表示采集指定 Unit。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub units: Option<Vec<String>>,
    /// 是否采集内核日志，默认值 `true`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub include_kernel: Option<bool>,
    /// 是否使用 journal 原始时间，默认值 `false`。`true`：用 journal 原始时间，`false`：用采集时间。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub use_journal_time: Option<bool>,
    /// 字段间分隔符数组（长度等于 `keys` 的长度），每个元素是前一字段结尾到当前字段开头的分隔串。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub keys_delimiter: Option<Vec<String>>,
    /// 字段标志位数组（长度等于 `keys` 的长度），`0`：普通字段，`1`：包含子字段需二次拆分。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub keys_flag: Option<Vec<i64>>,
}

/// 需要过滤日志的 key，及其对应的 regex
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct KeyRegexInfo {
    /// 需要过滤日志的 key。
    #[builder(into)]
    pub key: String,
    /// key 对应的过滤规则 regex。
    #[builder(into)]
    pub regex: String,
}

/// Windows 事件日志采集配置
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct EventLog {
    /// 事件通道。
    ///
    /// - `Application`：应用日志
    /// - `Security`：安全日志
    /// - `Setup`：启动日志
    /// - `System`：系统日志
    /// - `ALL`：所有日志
    #[builder(into)]
    pub event_channel: String,
    /// 时间字段（`timestamp`）支持的类型。`1`：用户自定义时间，`2`：当前时间。
    pub time_type: u64,
    /// 秒级时间戳。选择自定义时间类型时需要指定。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub timestamp: Option<u64>,
    /// 事件 ID 过滤列表，为空表示不做过滤。
    ///
    /// 支持正向过滤单个值（例：`20`）或范围（例：`0-20`），也支持反向过滤单个值（例：`-20`）。
    /// 多个过滤项之间可由逗号隔开，例：`1-200,-100` 表示采集 1-200 范围内除了 100 以外的事件日志。
    #[serde(rename = "EventIDs", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub event_ids: Option<Vec<String>>,
}
