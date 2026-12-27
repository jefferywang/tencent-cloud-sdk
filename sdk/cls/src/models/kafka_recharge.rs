//! Kafka 数据订阅相关接口的请求、响应与数据类型。

use bon::Builder;
use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Serialize};

/// `CreateKafkaRecharge` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/94448>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateKafkaRechargeRequest {
    /// 导入 CLS 目标 topic_id。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub topic_id: String,
    /// Kafka 导入配置名称。
    #[builder(into)]
    pub name: String,
    /// 导入 Kafka 类型。`0`：腾讯云 CKafka；`1`：用户自建 Kafka。
    pub kafka_type: u64,
    /// 用户需要导入的 Kafka 相关 topic 列表，多个 topic 之间使用半角逗号隔开。
    #[builder(into)]
    pub user_kafka_topics: String,
    /// 导入数据位置。`-2`：最早（默认）；`-1`：最晚。
    pub offset: i64,
    /// 日志导入规则。
    pub log_recharge_rule: LogRechargeRuleInfo,
    /// 腾讯云 CKafka 实例 ID，`kafka_type` 为 `0` 时必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub kafka_instance: Option<String>,
    /// 服务地址，`kafka_type` 为 `1` 时必填，如 `192.168.0.1:9095`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub server_addr: Option<String>,
    /// `server_addr` 是否为加密连接，`kafka_type` 为 `1` 时必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub is_encryption_addr: Option<bool>,
    /// 加密访问协议，`kafka_type` 为 `1` 并且 `is_encryption_addr` 为 `true` 时必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub protocol: Option<KafkaProtocolInfo>,
    /// 用户 Kafka 消费组名称。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub consumer_group_name: Option<String>,
    /// 网络信息参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub network_info: Option<NetworkInfo>,
    /// 用户 Kafka 拓展信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub user_kafka_meta: Option<UserKafkaMeta>,
}

/// `CreateKafkaRecharge` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/94448>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateKafkaRechargeResponse {
    /// Kafka 导入配置 ID。
    pub id: Option<String>,
}

/// `DeleteKafkaRecharge` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/94447>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteKafkaRechargeRequest {
    /// Kafka 导入配置 ID。通过 `DescribeKafkaRecharges` 获取。
    #[builder(into)]
    pub id: String,
    /// 导入 CLS 目标日志主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub topic_id: String,
}

/// `ModifyKafkaRecharge` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/94445>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyKafkaRechargeRequest {
    /// 导入配置 ID。通过 `DescribeKafkaRecharges` 获取。
    #[builder(into)]
    pub id: String,
    /// 导入 CLS 目标 topic_id。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub topic_id: String,
    /// Kafka 导入配置名称。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 导入 Kafka 类型。`0`：腾讯云 CKafka；`1`：用户自建 Kafka。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub kafka_type: Option<u64>,
    /// 腾讯云 CKafka 实例 ID，`kafka_type` 为 `0` 时必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub kafka_instance: Option<String>,
    /// 服务地址，`kafka_type` 为 `1` 时必填，如 `192.168.0.1:9095`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub server_addr: Option<String>,
    /// `server_addr` 是否为加密连接，`kafka_type` 为 `1` 时必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub is_encryption_addr: Option<bool>,
    /// 加密访问协议，`kafka_type` 为 `1` 并且 `is_encryption_addr` 为 `true` 时必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub protocol: Option<KafkaProtocolInfo>,
    /// 用户需要导入的 Kafka 相关 topic 列表，多个 topic 之间使用半角逗号隔开。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub user_kafka_topics: Option<String>,
    /// 用户 Kafka 消费组名称。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub consumer_group_name: Option<String>,
    /// 日志导入规则。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub log_recharge_rule: Option<LogRechargeRuleInfo>,
    /// 导入控制。`1`：暂停；`2`：启动。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub status_control: Option<u64>,
    /// 私有网络信息参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub network_info: Option<NetworkInfo>,
    /// 用户 Kafka 拓展信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub user_kafka_meta: Option<UserKafkaMeta>,
}

/// `DescribeKafkaRecharges` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/94446>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeKafkaRechargesRequest {
    /// 日志主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub topic_id: String,
    /// 导入配置 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub id: Option<String>,
    /// 状态。`1`：运行中；`2`：暂停；`3`：错误。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub status: Option<u64>,
}

/// `DescribeKafkaRecharges` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/94446>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeKafkaRechargesResponse {
    /// Kafka 导入配置信息列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub infos: Vec<KafkaRechargeInfo>,
    /// Kafka 导入信息总条数。
    pub total_count: Option<u64>,
}

/// `PreviewKafkaRecharge` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/94444>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct PreviewKafkaRechargeRequest {
    /// 预览类型。`1`：源数据预览；`2`：导出结果预览。
    pub preview_type: u64,
    /// 导入 Kafka 类型。`0`：腾讯云 CKafka；`1`：用户自建 Kafka。
    pub kafka_type: u64,
    /// 用户需要导入的 Kafka 相关 topic 列表，多个 topic 之间使用半角逗号隔开，最多支持 100 个。
    #[builder(into)]
    pub user_kafka_topics: String,
    /// 导入数据位置。`-2`：最早；`-1`：最晚。
    pub offset: i64,
    /// 腾讯云 CKafka 实例 ID，`kafka_type` 为 `0` 时有效且必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub kafka_instance: Option<String>,
    /// 服务地址，`kafka_type` 为 `1` 时必填，如 `192.168.0.1:9095`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub server_addr: Option<String>,
    /// `server_addr` 是否为加密连接，`kafka_type` 为 `1` 时有效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub is_encryption_addr: Option<bool>,
    /// 加密访问协议，`kafka_type` 为 `1` 并且 `is_encryption_addr` 为 `true` 时必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub protocol: Option<KafkaProtocolInfo>,
    /// 用户 Kafka 消费组。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub consumer_group_name: Option<String>,
    /// 日志导入规则。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub log_recharge_rule: Option<LogRechargeRuleInfo>,
    /// 网络连接参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub network_info: Option<NetworkInfo>,
    /// 用户 Kafka 拓展信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub user_kafka_meta: Option<UserKafkaMeta>,
}

/// `PreviewKafkaRecharge` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/94444>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PreviewKafkaRechargeResponse {
    /// 日志样例，`preview_type` 为 `2` 时返回。
    pub log_sample: Option<String>,
    /// 日志预览结果。
    pub log_data: Option<String>,
}

/// `CheckRechargeKafkaServer` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/94449>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CheckRechargeKafkaServerRequest {
    /// 导入 Kafka 类型。`0`：腾讯云 CKafka；`1`：用户自建 Kafka。
    pub kafka_type: u64,
    /// 腾讯云 CKafka 实例 ID，`kafka_type` 为 `0` 时必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub kafka_instance: Option<String>,
    /// 服务地址，`kafka_type` 为 `1` 时必填，如 `192.168.0.1:9095`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub server_addr: Option<String>,
    /// `server_addr` 是否为加密连接，默认值 `false`，`kafka_type` 为 `1` 时生效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub is_encryption_addr: Option<bool>,
    /// 加密访问协议，`kafka_type` 为 `1` 并且 `is_encryption_addr` 为 `true` 时必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub protocol: Option<KafkaProtocolInfo>,
    /// 网络信息参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub network_info: Option<NetworkInfo>,
    /// 用户 Kafka 拓展信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub user_kafka_meta: Option<UserKafkaMeta>,
}

/// `CheckRechargeKafkaServer` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/94449>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CheckRechargeKafkaServerResponse {
    /// Kafka 集群可访问状态。
    ///
    /// - `0`：可正常访问
    /// - `-1`：broker 连接失败
    /// - `-2`：SASL 鉴权失败
    /// - `-3`：CKafka 角色未授权
    /// - `-4`：topic 列表不存在
    /// - `-5`：topic 内暂无数据
    /// - `-6`：用户没有 CKafka 权限
    /// - `-7`：消费组已经存在
    /// - `-8`：Kafka 实例不存在或已销毁
    /// - `-9`：Broker 列表为空
    /// - `-10`：Broker 地址格式不正确
    /// - `-11`：Broker 端口非整型
    pub status: Option<i64>,
}

/// Kafka 访问协议
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct KafkaProtocolInfo {
    /// 协议类型，使用加密连接时必填。建议使用 `sasl_ssl`，此协议会进行连接加密同时需要用户认证。
    ///
    /// - `plaintext`：纯文本无加密协议
    /// - `sasl_ssl`：SASL 认证 + SSL 加密
    /// - `ssl`：纯 SSL/TLS 加密协议
    /// - `sasl_plaintext`：SASL 认证 + 非加密通道
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub protocol: Option<String>,
    /// 加密类型，支持 `PLAIN`、`SCRAM-SHA-256` 或 `SCRAM-SHA-512`。
    ///
    /// `protocol` 为 `sasl_plaintext` 或 `sasl_ssl` 时必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub mechanism: Option<String>,
    /// 用户名。`protocol` 为 `sasl_plaintext` 或 `sasl_ssl` 时必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub user_name: Option<String>,
    /// 用户密码。`protocol` 为 `sasl_plaintext` 或 `sasl_ssl` 时必填。敏感字段，受 [`SecretString`] 保护。
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "tencent_cloud_common::serialize_option_secret"
    )]
    #[builder(into)]
    pub password: Option<SecretString>,
    /// 是否开启客户端证书验证。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub enable_client_certificate: Option<u64>,
    /// 是否开启服务端证书验证。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub enable_server_certificate: Option<u64>,
    /// 云托管 CA 证书 ID。
    #[serde(rename = "CACertificateId", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ca_certificate_id: Option<String>,
    /// 云托管服务端证书 ID。
    #[serde(rename = "SVRCertificateId", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub svr_certificate_id: Option<String>,
}

impl KafkaProtocolInfo {
    /// 暴露用户密码明文。
    ///
    /// **注意**：调用后不要将返回值长期保存或克隆到非 zeroize 容器中。
    pub fn password(&self) -> Option<&str> {
        self.password.as_ref().map(|v| v.expose_secret())
    }
}

/// 用户 Kafka 扩展信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct UserKafkaMeta {
    /// 用户 Kafka 版本。
    ///
    /// 支持 `0.10.2.0`、`1.0.0`、`2.0.0`、`2.2.0`、`2.4.0`、`2.6.0`、`2.7.0`、`2.8.0`、`3.0.0`、`3.2.0`。
    #[builder(into)]
    pub kafka_version: String,
}

/// 网络打通信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct NetworkInfo {
    /// 网络类型。`0`：公网；`1`：内网。
    pub network_type: u64,
    /// 私有网络 ID。
    #[serde(rename = "VpcID", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub vpc_id: Option<String>,
    /// 私有网络所属用户 AppId。
    #[serde(rename = "AppID", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub app_id: Option<u64>,
    /// 网络服务类型。`0`：CVM；`3`：专线网关；`11`：云联网；`1025`：CLB。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub virtual_gateway_type: Option<u64>,
    /// 专线网关 ID 或者云联网 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub vpc_gateway_index: Option<String>,
    /// 私有域名映射地址。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub private_domain_names: Option<Vec<PrivateDomainNames>>,
}

/// 私有域名信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PrivateDomainNames {
    /// 域名地址。
    #[builder(into)]
    pub domain_name: String,
    /// IP 地址。
    #[builder(into)]
    pub ip_addr: String,
}

/// 日志导入规则
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct LogRechargeRuleInfo {
    /// 导入类型。`json_log`：JSON 格式日志；`minimalist_log`：单行全文；`fullregex_log`：单行完全正则。
    #[builder(into)]
    pub recharge_type: String,
    /// 解析编码格式。`0`：UTF-8（默认值）；`1`：GBK。
    pub encoding_format: u64,
    /// 使用默认时间状态，默认 `true`。
    ///
    /// - `true`：使用系统当前时间或 Kafka 消息时间戳作为日志时间戳
    /// - `false`：使用日志中的时间字段作为日志时间戳
    pub default_time_switch: bool,
    /// 整条日志匹配规则，只有 `recharge_type` 为 `fullregex_log` 时有效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub log_regex: Option<String>,
    /// 解析失败日志是否上传。`true`：上传；`false`：不上传。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub un_match_log_switch: Option<bool>,
    /// 解析失败日志的键名称。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub un_match_log_key: Option<String>,
    /// 解析失败日志时间来源。`0`：系统当前时间；`1`：Kafka 消息时间戳。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub un_match_log_time_src: Option<u64>,
    /// 默认时间来源。`0`：系统当前时间；`1`：Kafka 消息时间戳。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub default_time_src: Option<u64>,
    /// 时间字段，日志中代表时间的字段名。
    ///
    /// `default_time_switch` 为 `false`，且 `recharge_type` 为 `json_log` 或 `fullregex_log` 时不能为空。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub time_key: Option<String>,
    /// 时间提取正则表达式，若匹配到多个字段，将使用第一个。
    ///
    /// `default_time_switch` 为 `false`，且 `recharge_type` 为 `minimalist_log` 时不能为空。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub time_regex: Option<String>,
    /// 时间字段格式，如 `%Y-%m-%d %H:%M:%S`。`default_time_switch` 为 `false` 时不能为空。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub time_format: Option<String>,
    /// 时间字段时区，如 `GMT+08:00`、`UTC+08:00`，可选值见官方文档。
    ///
    /// `default_time_switch` 为 `false` 时不能为空。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub time_zone: Option<String>,
    /// 元数据信息。Kafka 导入支持 `kafka_topic`、`kafka_partition`、`kafka_offset`、`kafka_timestamp`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub metadata: Option<Vec<String>>,
    /// 日志 Key 列表，`recharge_type` 为 `full_regex_log`、`delimiter_log` 时必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub keys: Option<Vec<String>>,
    /// JSON 解析模式，开启首层数据解析。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub parse_array: Option<bool>,
    /// 分隔符解析模式的分隔符，解析格式为分隔符提取时必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub delimiter: Option<String>,
    /// JSON 嵌套展开配置，仅 `recharge_type` 为 `json_log` 时生效，不传表示不开启。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub json_expand: Option<JsonExpandInfo>,
}

/// JSON 嵌套展开配置
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct JsonExpandInfo {
    /// 是否开启 JSON 嵌套展开功能。开启后将对指定 JSON 字段进行扁平化展开处理。
    pub switch: bool,
    /// 待展开的 JSON 字段名列表，支持 1 ～ 3 个字段。
    ///
    /// 每个字段名长度不超过 128 个字符，不可为空字符串，不可重复。
    #[builder(into)]
    pub fields: Vec<String>,
    /// 展开后是否丢弃原始的嵌套字段，默认 `true`。
    ///
    /// - `true`：丢弃原始字段，只保留展开后的平铺字段
    /// - `false`：保留原始字段，同时增加展开后的平铺字段
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub drop_original: Option<bool>,
    /// 展开后的字段与已有字段发生冲突时的处理策略。
    ///
    /// - `keep_outer`：保留外层（已存在）字段，默认值
    /// - `keep_inner`：保留内层（新展开）字段
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub conflict_policy: Option<String>,
}

/// Kafka 导入配置信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct KafkaRechargeInfo {
    /// Kafka 数据订阅配置的 ID。
    pub id: Option<String>,
    /// 日志主题 ID。
    pub topic_id: Option<String>,
    /// Kafka 导入任务名称。
    pub name: Option<String>,
    /// 导入 Kafka 类型。`0`：腾讯云 CKafka；`1`：用户自建 Kafka。
    pub kafka_type: Option<u64>,
    /// 腾讯云 CKafka 实例 ID，`kafka_type` 为 `0` 时必填。
    pub kafka_instance: Option<String>,
    /// 服务地址。
    pub server_addr: Option<String>,
    /// `server_addr` 是否为加密连接。
    pub is_encryption_addr: Option<bool>,
    /// 加密访问协议，`is_encryption_addr` 为 `true` 时必填。
    pub protocol: Option<KafkaProtocolInfo>,
    /// 用户需要导入的 Kafka 相关 topic 列表，多个 topic 之间使用半角逗号隔开。
    pub user_kafka_topics: Option<String>,
    /// 用户 Kafka 消费组名称。
    pub consumer_group_name: Option<String>,
    /// 状态。`1`：运行中；`2`：暂停。
    pub status: Option<u64>,
    /// 导入数据位置。`-2`：最早（默认）；`-1`：最晚。
    pub offset: Option<i64>,
    /// 创建时间。格式：`YYYY-MM-DD HH:MM:SS`。
    pub create_time: Option<String>,
    /// 更新时间。格式：`YYYY-MM-DD HH:MM:SS`。
    pub update_time: Option<String>,
    /// 日志导入规则。
    pub log_recharge_rule: Option<LogRechargeRuleInfo>,
    /// 私有网络信息。
    pub network_info: Option<NetworkInfo>,
    /// 用户 Kafka 拓展信息。
    pub user_kafka_meta: Option<UserKafkaMeta>,
}
