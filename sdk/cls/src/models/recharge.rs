//! COS、Elasticsearch、AWS S3 数据导入任务相关接口的请求、响应与数据类型。

use bon::Builder;
use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Serialize};

use super::common::{ExtractRuleInfo, Filter};

/// `SearchCosRechargeInfo` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/97126>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct SearchCosRechargeInfoRequest {
    /// 日志主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub topic_id: String,
    /// 日志集 ID。通过 `DescribeLogsets` 获取。
    #[builder(into)]
    pub logset_id: String,
    /// COS 导入任务名称，最大支持 128 个字节。
    #[builder(into)]
    pub name: String,
    /// COS 存储桶，如 `examplebucket-1250000000`。
    #[builder(into)]
    pub bucket: String,
    /// COS 存储桶所在地域，如 `ap-guangzhou`。
    #[builder(into)]
    pub bucket_region: String,
    /// COS 文件所在文件夹的前缀。默认为空，投递存储桶下所有的文件。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub prefix: Option<String>,
    /// 压缩模式，支持空字符串（不压缩，默认）、`gzip`、`lzop`、`snappy`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub compress: Option<String>,
}

/// `SearchCosRechargeInfo` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/97126>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SearchCosRechargeInfoResponse {
    /// 匹配到的存储桶下的某个文件的前几行数据。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub data: Vec<String>,
    /// 匹配到的存储桶下的文件个数。
    pub sum: Option<u64>,
    /// 当前预览文件路径。
    pub path: Option<String>,
    /// 预览获取数据失败原因。
    pub msg: Option<String>,
    /// 状态。
    ///
    /// - `0`：成功
    /// - `10000`：参数错误
    /// - `10001`：授权失败
    /// - `10002`：获取文件列表失败
    /// - `10003`：桶内无相应前缀文件
    /// - `10004`：文件下载失败
    /// - `10005`：文件解压缩失败
    /// - `10006`：读取文件内容失败
    /// - `10007`：文件预览失败
    pub status: Option<u64>,
}

/// `CreateCosRecharge` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/88100>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateCosRechargeRequest {
    /// 日志主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub topic_id: String,
    /// 日志集 ID。通过 `DescribeLogsets` 获取。
    #[builder(into)]
    pub logset_id: String,
    /// COS 导入任务名称，最大支持 128 个字节。
    #[builder(into)]
    pub name: String,
    /// COS 存储桶，如 `examplebucket-1250000000`。
    #[builder(into)]
    pub bucket: String,
    /// COS 存储桶所在地域，如 `ap-guangzhou`。
    #[builder(into)]
    pub bucket_region: String,
    /// 采集的日志类型。
    ///
    /// `json_log`：JSON 格式日志；`delimiter_log`：分隔符格式日志；`minimalist_log`：单行全文（默认）。
    #[builder(into)]
    pub log_type: String,
    /// COS 文件所在文件夹的前缀。默认为空，投递存储桶下所有的文件。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub prefix: Option<String>,
    /// 压缩模式，支持空字符串（不压缩，默认）、`gzip`、`lzop`、`snappy`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub compress: Option<String>,
    /// 提取规则，如果设置了提取规则，则必须设置 `log_type`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub extract_rule_info: Option<ExtractRuleInfo>,
    /// COS 导入任务类型。`1`：一次性导入任务（默认）；`2`：持续性导入任务。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub task_type: Option<u64>,
    /// 元数据，支持 `bucket`、`object`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub metadata: Option<Vec<String>>,
}

/// `CreateCosRecharge` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/88100>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateCosRechargeResponse {
    /// COS 导入任务 ID。
    pub id: Option<String>,
}

/// `DeleteCosRecharge` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/117835>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteCosRechargeRequest {
    /// COS 导入配置 ID。通过 `DescribeCosRecharges` 获取。
    #[builder(into)]
    pub id: String,
    /// 日志主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub topic_id: String,
}

/// `ModifyCosRecharge` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/88098>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyCosRechargeRequest {
    /// COS 导入配置 ID。通过 `DescribeCosRecharges` 获取。
    #[builder(into)]
    pub id: String,
    /// 日志主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub topic_id: String,
    /// COS 导入任务名称，最大支持 128 个字节。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 任务状态。`0`：停用；`1`：启用。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub enable: Option<u64>,
    /// COS 存储桶，如 `examplebucket-1250000000`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub bucket: Option<String>,
    /// COS 存储桶所在地域，如 `ap-guangzhou`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub bucket_region: Option<String>,
    /// COS 文件所在文件夹的前缀。为空串时投递存储桶下所有的文件。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub prefix: Option<String>,
    /// 采集的日志类型。
    ///
    /// `json_log`：JSON 格式日志；`delimiter_log`：分隔符格式日志；`minimalist_log`：单行全文（默认）。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub log_type: Option<String>,
    /// 压缩模式，支持空字符串（不压缩）、`gzip`、`lzop`、`snappy`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub compress: Option<String>,
    /// 提取规则，如果设置了提取规则，则必须设置 `log_type`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub extract_rule_info: Option<ExtractRuleInfo>,
    /// COS 导入任务类型。`1`：一次性导入任务；`2`：持续性导入任务。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub task_type: Option<u64>,
    /// 元数据，支持 `bucket`、`object`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub metadata: Option<Vec<String>>,
}

/// `DescribeCosRecharges` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/88099>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeCosRechargesRequest {
    /// 日志主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub topic_id: String,
    /// 状态。`0`：已创建；`1`：运行中；`2`：已停止；`3`：已完成；`4`：运行失败。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub status: Option<u64>,
    /// 是否启用。`0`：未启用；`1`：启用。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub enable: Option<u64>,
}

/// `DescribeCosRecharges` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/88099>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeCosRechargesResponse {
    /// COS 导入配置列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub data: Vec<CosRechargeInfo>,
}

/// `CreateEsRecharge` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126743>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateEsRechargeRequest {
    /// 日志主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub topic_id: String,
    /// 名称，长度不超过 64 字符。
    #[builder(into)]
    pub name: String,
    /// 索引信息。不同索引可以通过英文逗号分隔，支持通配符。
    #[builder(into)]
    pub index: String,
    /// ES 查询语句，如 `tags.service.name:session`。
    #[builder(into)]
    pub query: String,
    /// ES 集群配置信息。
    pub es_info: EsInfo,
    /// ES 导入信息。
    pub import_info: EsImportInfo,
    /// ES 导入时间字段信息。
    pub time_info: EsTimeInfo,
    /// 是否开启投递服务日志。`1`：关闭；`2`：开启（默认）。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub has_services_log: Option<u64>,
}

/// `CreateEsRecharge` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126743>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateEsRechargeResponse {
    /// 配置 ID。
    pub task_id: Option<String>,
}

/// `DescribeEsRechargePreview` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126741>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeEsRechargePreviewRequest {
    /// 名称，长度不超过 64 字符。
    #[builder(into)]
    pub name: String,
    /// 日志主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub topic_id: String,
    /// 索引信息。不同索引可以通过英文逗号分隔，支持通配符。
    #[builder(into)]
    pub index: String,
    /// ES 查询语句，如 `tags.service.name:session`。
    #[builder(into)]
    pub query: String,
    /// ES 集群配置信息。
    pub es_info: EsInfo,
    /// ES 导入信息。
    pub import_info: EsImportInfo,
    /// ES 导入时间字段信息。
    pub time_info: EsTimeInfo,
}

/// `DescribeEsRechargePreview` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126741>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeEsRechargePreviewResponse {
    /// 预览数据信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub data: Vec<String>,
}

/// `ModifyEsRecharge` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126739>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyEsRechargeRequest {
    /// 导入任务 ID。
    #[builder(into)]
    pub task_id: String,
    /// 日志主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub topic_id: String,
    /// 名称，长度不超过 64 字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 索引信息。不同索引可以通过英文逗号分隔，支持通配符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub index: Option<String>,
    /// ES 查询语句，如 `tags.service.name:session`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub query: Option<String>,
    /// ES 集群配置信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub es_info: Option<EsInfo>,
    /// ES 导入信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub import_info: Option<EsImportInfo>,
    /// ES 导入时间字段信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub time_info: Option<EsTimeInfo>,
    /// 任务状态。`1`：运行；`2`：暂停。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub status: Option<u64>,
    /// 是否开启投递服务日志。`1`：关闭；`2`：开启。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub has_services_log: Option<u64>,
}

/// `DeleteEsRecharge` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126742>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteEsRechargeRequest {
    /// 任务 ID。
    #[builder(into)]
    pub task_id: String,
    /// 任务配置的日志主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub topic_id: String,
}

/// `DescribeEsRecharges` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126740>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeEsRechargesRequest {
    /// 日志主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub topic_id: String,
    /// 过滤条件。每次请求的 Filters 的上限为 10，Filter.Values 的上限为 100。
    ///
    /// - `taskId`：按照配置 ID 过滤
    /// - `name`：按照配置名称过滤
    /// - `statusFlag`：按照配置状态标记过滤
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

/// `DescribeEsRecharges` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126740>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeEsRechargesResponse {
    /// 总数目。
    pub total_count: Option<u64>,
    /// ES 导入配置信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub infos: Vec<EsRechargeInfo>,
}

/// `SearchS3RechargeInfo` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/134212>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct SearchS3RechargeInfoRequest {
    /// 日志主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub topic_id: String,
    /// S3 导入任务名称，最大支持 128 个字节。
    #[builder(into)]
    pub name: String,
    /// S3 存储桶。
    #[builder(into)]
    pub bucket: String,
    /// 地域，如 `ap-southeast-1`。
    #[builder(into)]
    pub s3_region: String,
    /// 访问密钥 ID（Access Key ID）。
    #[builder(into)]
    pub access_key_id: String,
    /// 访问密钥 Key（Secret Access Key）。敏感字段，受 [`SecretString`] 保护。
    #[serde(serialize_with = "tencent_cloud_common::serialize_secret")]
    #[builder(into)]
    pub secret_access_key: SecretString,
    /// 自定义端点。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub endpoint: Option<String>,
    /// S3 文件所在文件夹的前缀。默认为空，投递存储桶下所有的文件。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub prefix: Option<String>,
    /// 压缩模式，支持空字符串（不压缩，默认）、`gzip`、`lzop`、`snappy`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub compress: Option<String>,
}

impl SearchS3RechargeInfoRequest {
    /// 暴露访问密钥 Key 明文。
    ///
    /// **注意**：调用后不要将返回值长期保存或克隆到非 zeroize 容器中。
    pub fn secret_access_key(&self) -> &str {
        self.secret_access_key.expose_secret()
    }
}

/// `SearchS3RechargeInfo` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/134212>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SearchS3RechargeInfoResponse {
    /// 匹配到的存储桶下的某个文件的前几行数据。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub data: Vec<String>,
    /// 匹配到的存储桶下的文件个数。
    pub sum: Option<u64>,
    /// 当前预览文件路径。
    pub path: Option<String>,
    /// 预览获取数据失败原因。
    pub msg: Option<String>,
    /// 状态。
    ///
    /// - `0`：成功
    /// - `10000`：参数错误
    /// - `10001`：授权失败
    /// - `10002`：获取文件列表失败
    /// - `10003`：桶内无相应前缀文件
    /// - `10004`：文件下载失败
    /// - `10005`：文件解压缩失败
    /// - `10006`：读取文件内容失败
    /// - `10007`：文件预览失败
    pub status: Option<u64>,
}

/// `CreateS3Recharge` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/134216>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateS3RechargeRequest {
    /// 日志主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub topic_id: String,
    /// S3 导入任务名称，最大支持 128 个字节，同一个日志主题下必须唯一。
    #[builder(into)]
    pub name: String,
    /// S3 存储桶。
    #[builder(into)]
    pub bucket: String,
    /// 地域，如 `ap-southeast-1`。
    #[builder(into)]
    pub s3_region: String,
    /// 访问密钥 ID（Access Key ID）。
    #[builder(into)]
    pub access_key_id: String,
    /// 访问密钥 Key（Secret Access Key）。敏感字段，受 [`SecretString`] 保护。
    #[serde(serialize_with = "tencent_cloud_common::serialize_secret")]
    #[builder(into)]
    pub secret_access_key: SecretString,
    /// 采集的日志类型。
    ///
    /// `json_log`：JSON 格式日志；`delimiter_log`：分隔符格式日志；`minimalist_log`：单行全文（默认）。
    #[builder(into)]
    pub log_type: String,
    /// 自定义端点。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub endpoint: Option<String>,
    /// S3 文件所在文件夹的前缀。默认为空，投递存储桶下所有的文件。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub prefix: Option<String>,
    /// 压缩模式，支持空字符串（不压缩，默认）、`gzip`、`lzop`、`snappy`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub compress: Option<String>,
    /// 提取规则，如果设置了提取规则，则必须设置 `log_type`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub extract_rule_info: Option<ExtractRuleInfo>,
    /// S3 导入任务类型。`1`：一次性导入任务（默认）；`2`：持续性导入任务。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub task_type: Option<u64>,
    /// 是否启用 SQS，默认 `false`，仅允许 `task_type` 为 `2` 时为 `true`。
    #[serde(rename = "SQSEnabled", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sqs_enabled: Option<bool>,
    /// SQS 队列 URL。`sqs_enabled` 为 `true` 时必填，需为标准队列 URL。
    #[serde(rename = "SQSUrl", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sqs_url: Option<String>,
}

impl CreateS3RechargeRequest {
    /// 暴露访问密钥 Key 明文。
    ///
    /// **注意**：调用后不要将返回值长期保存或克隆到非 zeroize 容器中。
    pub fn secret_access_key(&self) -> &str {
        self.secret_access_key.expose_secret()
    }
}

/// `CreateS3Recharge` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/134216>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateS3RechargeResponse {
    /// 导入任务 ID。
    pub task_id: Option<String>,
}

/// `ModifyS3Recharge` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/134213>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyS3RechargeRequest {
    /// 导入任务 ID。
    #[builder(into)]
    pub task_id: String,
    /// 日志主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub topic_id: String,
    /// S3 导入任务名称，最大支持 128 个字节，同一个日志主题下必须唯一。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// S3 导入任务类型。`1`：一次性导入任务；`2`：持续性导入任务。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub task_type: Option<u64>,
    /// 是否启用。`0`：暂停；`1`：启用。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub enable: Option<u64>,
    /// S3 存储桶。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub bucket: Option<String>,
    /// 地域，如 `ap-southeast-1`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub s3_region: Option<String>,
    /// 访问密钥 ID（Access Key ID）。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub access_key_id: Option<String>,
    /// 访问密钥 Key（Secret Access Key）。敏感字段，受 [`SecretString`] 保护。
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "tencent_cloud_common::serialize_option_secret"
    )]
    #[builder(into)]
    pub secret_access_key: Option<SecretString>,
    /// 自定义端点。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub endpoint: Option<String>,
    /// 采集的日志类型。
    ///
    /// `json_log`：JSON 格式日志；`delimiter_log`：分隔符格式日志；`minimalist_log`：单行全文（默认）。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub log_type: Option<String>,
    /// S3 文件所在文件夹的前缀。默认为空，投递存储桶下所有的文件。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub prefix: Option<String>,
    /// 压缩模式，支持空字符串（不压缩）、`gzip`、`lzop`、`snappy`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub compress: Option<String>,
    /// 提取规则，如果设置了提取规则，则必须设置 `log_type`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub extract_rule_info: Option<ExtractRuleInfo>,
    /// 是否启用 SQS。不传保持原配置，开启后仅对增量数据生效。
    #[serde(rename = "SQSEnabled", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sqs_enabled: Option<bool>,
    /// SQS 队列 URL。开启 SQS 后仅对增量数据生效。
    #[serde(rename = "SQSUrl", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sqs_url: Option<String>,
}

impl ModifyS3RechargeRequest {
    /// 暴露访问密钥 Key 明文。
    ///
    /// **注意**：调用后不要将返回值长期保存或克隆到非 zeroize 容器中。
    pub fn secret_access_key(&self) -> Option<&str> {
        self.secret_access_key.as_ref().map(|v| v.expose_secret())
    }
}

/// `DeleteS3Recharge` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/134215>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteS3RechargeRequest {
    /// 导入任务 ID。
    #[builder(into)]
    pub task_id: String,
    /// 日志主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub topic_id: String,
}

/// `DescribeS3Recharges` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/134214>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeS3RechargesRequest {
    /// 日志主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub topic_id: String,
    /// 过滤条件。每次请求的 Filters 的上限为 10，Filter.Values 的上限为 10。
    ///
    /// - `name`：按照名称过滤，默认为模糊匹配
    /// - `bucket`：按照 S3 存储桶名称过滤
    /// - `status`：按照任务状态过滤。`0`：已创建；`1`：运行中；`2`：已停止；`3`：已完成；`4`：运行失败
    /// - `enable`：按照启用状态过滤。`0`：暂停；`1`：启用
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

/// `DescribeS3Recharges` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/134214>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeS3RechargesResponse {
    /// S3 导入任务配置列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub infos: Vec<S3RechargeInfo>,
    /// 任务总数。
    pub total: Option<u64>,
}

/// COS 导入配置信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CosRechargeInfo {
    /// COS 导入配置 ID。
    pub id: Option<String>,
    /// 日志主题 ID。
    pub topic_id: Option<String>,
    /// 日志集 ID。
    pub logset_id: Option<String>,
    /// COS 导入任务名称。
    pub name: Option<String>,
    /// COS 存储桶。
    pub bucket: Option<String>,
    /// COS 存储桶所在地域。
    pub bucket_region: Option<String>,
    /// COS 文件所在文件夹的前缀。
    pub prefix: Option<String>,
    /// 采集的日志类型。
    ///
    /// `json_log`：JSON 格式日志；`delimiter_log`：分隔符格式日志；`minimalist_log`：单行全文（默认）。
    pub log_type: Option<String>,
    /// 状态。`0`：已创建；`1`：运行中；`2`：已停止；`3`：已完成；`4`：运行失败。
    pub status: Option<u64>,
    /// 是否启用。`0`：未启用；`1`：启用。
    pub enable: Option<u64>,
    /// 创建时间。格式：`YYYY-MM-DD HH:mm:ss`。
    pub create_time: Option<String>,
    /// 更新时间。格式：`YYYY-MM-DD HH:mm:ss`。
    pub update_time: Option<String>,
    /// 进度条百分值。
    pub progress: Option<u64>,
    /// 压缩方式，支持空字符串（不压缩，默认）、`gzip`、`lzop`、`snappy`。
    pub compress: Option<String>,
    /// 提取规则。
    pub extract_rule_info: Option<ExtractRuleInfo>,
    /// COS 导入任务类型。`1`：一次性导入任务；`2`：持续性导入任务。
    pub task_type: Option<u64>,
    /// 元数据，支持 `bucket`、`object`。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub metadata: Vec<String>,
}

/// ES 集群配置信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct EsInfo {
    /// ES 类型。`1`：云 ES；`2`：自建 ES。
    pub es_type: u64,
    /// 访问方式。`1`：内网；`2`：外网。自建 ES 必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub access_mode: Option<u64>,
    /// 实例 ID。云 ES 实例必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_id: Option<String>,
    /// 用户名。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub user: Option<String>,
    /// 访问地址。自建 ES 必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub address: Option<String>,
    /// 访问端口。自建 ES 必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub port: Option<u64>,
    /// 所属网络。自建 ES 且访问方式为内网访问时必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub vpc_id: Option<String>,
    /// 网络服务类型。`0`：云服务器 CVM；`1025`：负载均衡 CLB。
    ///
    /// 自建 ES 且访问方式为内网访问时必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub virtual_gateway_type: Option<u64>,
    /// 密码。敏感字段，受 [`SecretString`] 保护。
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "tencent_cloud_common::serialize_option_secret"
    )]
    #[builder(into)]
    pub password: Option<SecretString>,
}

impl EsInfo {
    /// 暴露密码明文。
    ///
    /// **注意**：调用后不要将返回值长期保存或克隆到非 zeroize 容器中。
    pub fn password(&self) -> Option<&str> {
        self.password.as_ref().map(|v| v.expose_secret())
    }
}

/// ES 导入信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct EsImportInfo {
    /// 导入模式。`1`：导入历史数据；`2`：导入实时数据。
    #[serde(rename = "Type")]
    pub r#type: u64,
    /// 开始时间，秒级时间戳。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub start_time: Option<i64>,
    /// 结束时间，秒级时间戳。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub end_time: Option<i64>,
    /// 最大延迟时间，单位：s。导入实时数据时必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub max_delay: Option<u64>,
    /// 检查间隔，单位：s。导入实时数据时必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub check_interval: Option<u64>,
}

/// ES 导入时间字段信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct EsTimeInfo {
    /// 时间类型。`1`：日志采集时间；`2`：指定日志字段。
    #[serde(rename = "Type")]
    pub r#type: u64,
    /// 日志时间字段。时间类型为 `2` 时必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub time_key: Option<String>,
    /// 日志时间格式，如 `%Y-%m-%d %H:%M:%S.%f`。时间类型为 `2` 时必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub time_format: Option<String>,
    /// 时间字段时区，如 `UTC+08:00`。时间类型为 `2` 时必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub time_zone: Option<String>,
}

/// ES 导入配置信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct EsRechargeInfo {
    /// 任务 ID。
    pub task_id: Option<String>,
    /// 主账号 ID。
    pub uin: Option<u64>,
    /// 日志主题 ID。
    pub topic_id: Option<String>,
    /// 配置名称。
    pub name: Option<String>,
    /// ES 索引。
    pub index: Option<String>,
    /// ES 查询语句。
    pub query: Option<String>,
    /// ES 集群信息。
    pub es_info: Option<EsInfo>,
    /// ES 导入信息。
    pub import_info: Option<EsImportInfo>,
    /// ES 导入时间配置信息。
    pub time_info: Option<EsTimeInfo>,
    /// 任务状态。`1`：运行中；`2`：暂停；`3`：完成；`4`：异常。
    pub status: Option<u64>,
    /// 任务进度，0 ～ 100 百分比，`100` 表示完成。
    pub progress: Option<u64>,
    /// 子账号 ID。
    pub sub_uin: Option<u64>,
    /// 创建时间，秒级时间戳。
    pub create_time: Option<i64>,
    /// 修改时间，秒级时间戳。
    pub update_time: Option<i64>,
    /// 是否开启投递服务日志。`1`：关闭；`2`：开启。
    pub has_services_log: Option<u64>,
}

/// AWS S3 导入信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct S3RechargeInfo {
    /// 导入任务 ID。
    pub task_id: Option<String>,
    /// 日志主题 ID。
    pub topic_id: Option<String>,
    /// 日志集 ID。
    pub logset_id: Option<String>,
    /// 任务名称。
    pub name: Option<String>,
    /// S3 存储桶。
    pub bucket: Option<String>,
    /// 地域。
    pub s3_region: Option<String>,
    /// 访问密钥 ID（Access Key ID）。
    pub access_key_id: Option<String>,
    /// 自定义端点。
    pub endpoint: Option<String>,
    /// 采集的日志类型。
    ///
    /// `json_log`：JSON 格式日志；`delimiter_log`：分隔符格式日志；`minimalist_log`：单行全文（默认）。
    pub log_type: Option<String>,
    /// S3 文件所在文件夹的前缀。默认为空，投递存储桶下所有的文件。
    pub prefix: Option<String>,
    /// 压缩模式，支持空字符串（不压缩，默认）、`gzip`、`lzop`、`snappy`。
    pub compress: Option<String>,
    /// 提取规则。
    pub extract_rule: Option<ExtractRuleInfo>,
    /// S3 导入任务类型。`1`：一次性导入任务；`2`：持续性导入任务。
    pub task_type: Option<u64>,
    /// 元数据。`bucket`：桶；`object`：对象。
    ///
    /// 选中元数据将以 `TAG.{元数据}:xxx` 的形式与日志一起导入，如 `TAG.object: csv/object.gz`。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub metadata: Vec<String>,
    /// 任务状态。`0`：已创建；`1`：运行中；`2`：已停止；`3`：已完成；`4`：运行失败。
    pub status: Option<u64>,
    /// 是否启用。`0`：暂停；`1`：启用。
    pub enable: Option<u64>,
    /// 进度条百分值。
    pub progress: Option<u64>,
    /// 创建时间，秒级时间戳。
    pub create_time: Option<i64>,
    /// 更新时间，秒级时间戳。
    pub update_time: Option<i64>,
    /// 是否启用 SQS。
    #[serde(rename = "SQSEnabled")]
    pub sqs_enabled: Option<bool>,
    /// SQS 队列 URL。
    #[serde(rename = "SQSUrl")]
    pub sqs_url: Option<String>,
}
