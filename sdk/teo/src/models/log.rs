//! 日志服务相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use secrecy::SecretString;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// AWS S3 目的地信息。通过 IAM 角色 External ID 授权 EdgeOne 将实时日志投递至客户的 AWS S3 桶，无需提供长期访问密钥，详情见 推送至 AWS S3。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AWSS3 {
    /// AWS S3 存储桶对应的服务端点域名，取值可参考 AWS 服务端点 。例如：s3.us-west-2.amazonaws.com 。
    #[builder(into)]
    pub endpoint: Option<String>,
    /// AWS S3 存储桶名称。可在 AWS S3 控制台 Buckets（存储桶）列表中查看对应桶名。 长度须为 3–63
    /// 个字符，只能包含小写字母、数字、句点（.）和连字符（-），且必须以字母或数字开头和结尾。
    #[builder(into)]
    pub bucket_name: Option<String>,
    /// 日志文件在 AWS S3 桶中的存储目录路径，以 / 分隔可创建多级目录，且不能包含 ./.. 等相对路径段，路径总长度不超过 1024 个字节。
    /// 当目录路径存在时直接使用该路径，当目录路径不存在时会自动创建。 目录名仅允许由字母、数字、 及 !-_.*'() 构成。 示例： eo-logs/l7-access-logs 。
    #[builder(into)]
    pub path: Option<String>,
    /// 授权 EdgeOne 访问 AWS S3 桶的 IAM 角色的 ARN。 需先在 AWS 账号中创建一个授予 EdgeOne 写入权限的 IAM 角色（创建方式详情见 推送至 AWS S3
    /// ），创建后可在 AWS IAM 控制台的角色详情页顶部查看并复制该角色的 ARN。 例如： arn:aws:iam::123456789012:role/eo-logs 。
    #[builder(into)]
    pub role_arn: Option<String>,
    /// 数据压缩类型，取值有: gzip：gzip压缩。 不填表示不启用压缩。
    #[builder(into)]
    pub compress_type: Option<String>,
}

/// 实时日志投递到腾讯云 CLS 的配置信息。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CLSTopic {
    /// 腾讯云 CLS 日志集 ID。
    #[builder(into)]
    pub log_set_id: Option<String>,
    /// 腾讯云 CLS 日志主题 ID。
    #[builder(into)]
    pub topic_id: Option<String>,
    /// 腾讯云 CLS 日志集所在的地域。
    #[builder(into)]
    pub log_set_region: Option<String>,
}

/// `CreateCLSIndexRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/104113>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateCLSIndexRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 实时日志投递任务 ID。
    #[builder(into)]
    pub task_id: String,
}

/// `CreateLogAnalysisDownloadTaskRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/134164>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateLogAnalysisDownloadTaskRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 数据归属地区，可选值： mainland：中国大陆境内； overseas：全球（不含中国大陆）。 注意：若站点服务区域为“全球可用区”，获取全部数据需要分别查询 mainland 和
    /// overseas 的数据。
    #[builder(into)]
    pub area: String,
    /// 开始时间，示例值：2020-04-29T00:00:00Z。套餐版本不同，支持的可查询开始时间至今的最大时间跨度不同，详情请见 套餐选型对比 。
    #[builder(into)]
    pub start_time: String,
    /// 结束时间，示例值：2020-04-30T00:00:00Z。单次查询的开始时间到结束时间跨度最大为 31 天。
    #[builder(into)]
    pub end_time: String,
    /// 日志类型，可选值： l7-access-logs：七层访问日志； web-attack：托管规则日志。 默认为 l7-access-logs 。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub log_type: Option<String>,
    /// 日志匹配条件 ，最大长度 12KB。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub condition: Option<String>,
    /// 文件格式，可选值： csv 默认为 csv。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub format: Option<String>,
    /// 原始日志的时间排序，可选值： asc：升序； desc：降序。 默认为 desc。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sort: Option<String>,
}

/// `CreateLogAnalysisDownloadTaskResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/134164>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateLogAnalysisDownloadTaskResponse {
    /// 日志分析下载任务 ID。
    pub task_id: Option<String>,
}

/// `CreateRealtimeLogDeliveryTaskRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/104112>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateRealtimeLogDeliveryTaskRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 数据投递区域，可选值： mainland：中国大陆境内； overseas：全球（不含中国大陆）。
    #[builder(into)]
    pub area: String,
    /// 数据投递类型，可选值： l7-access-logs：七层访问日志； application：四层代理日志； function：边缘函数运行日志； web-attack：托管规则日志；
    /// 以下类型日志合并入 l7-access-logs，不再支持新增： domain：站点加速日志； web-rateLiming：速率限制和 CC 攻击防护日志；
    /// web-rule：自定义规则日志； web-bot：Bot 管理日志。
    #[builder(into)]
    pub log_type: String,
    /// 实时日志投递任务的名称，格式为数字、英文、-和_组合，最多 200 个字符。
    #[builder(into)]
    pub task_name: String,
    /// 实时日志投递任务类型，取值有： cls: 推送到腾讯云 CLS； custom_endpoint：推送到自定义 HTTP(S) 地址； s3：推送到 S3 兼容（兼容 SigV4
    /// 鉴权算法）的对象存储的地址，当 LogType = web-attack 时不支持该任务类型； aws_s3：推送到 AWS S3 存储桶地址，使用 IAM 角色授权，免长期密钥，仅适用于
    /// AWS 原生 S3； edgeone_logstore：推送到 EdgeOne 日志库，作为 EdgeOne 日志分析 的数据来源。仅当 LogType = l7-access-logs 或
    /// web-attack 时支持。 log_analysis：推送到 EdgeOne 日志分析。 注意 ：此类型已废弃不再支持新增，如需继续推送日志到 EdgeOne 日志分析功能使用，请使用
    /// edgeone_logstore 作为替代。
    #[builder(into)]
    pub task_type: String,
    /// 实时日志投递任务对应的实体列表。取值示例如下： 七层域名：domain.example.com 四层代理实例：sid-2s69eb5wcms7
    /// 边缘函数实例：test-zone-2mxigizoh9l9-1257626257 取值参考： DescribeL4Proxy
    #[builder(into)]
    pub entity_list: Vec<String>,
    /// 投递的预设字段列表。取值参考： 七层访问日志（站点加速日志） 四层代理日志 边缘函数运行日志 取值参考：DescribeLogFields
    #[builder(into)]
    pub fields: Vec<String>,
    /// 投递的自定义字段列表，支持在 HTTP 请求头、响应头、Cookie、请求正文中提取指定内容。 自定义字段名称不能重复，仅七层访问日志（LogType= l7-access-logs 或
    /// domain）支持添加自定义字段。 允许配置的自定义字段个数有配额限制，如遇配额不足请 [联系我们](https://cloud.tencent.com/online-service?from=sales&source=PRESALE)。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub custom_fields: Option<Vec<CustomField>>,
    /// 投递的自定义表达式字段列表，可以通过自定义日志推送字段名称和取值表达式，实现个性化的实时日志内容推送，使用详情见 [自定义日志字段表达式](https://cloud.tencent.com/document/product/1552/105794)。 仅七层访问日志（LogType= l7-access-logs 或
    /// domain）支持添加自定义字段。 允许配置的自定义字段个数有配额限制，如遇配额不足请 [联系我们](https://cloud.tencent.com/online-service?from=sales&source=PRESALE) 。 **注意**：若 CustomExpressionFields 中存在命名 与 Fields
    /// 和 CustomFields 中同名的字段，以 CustomExpressionFields 中的取值为准。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub custom_expression_fields: Option<Vec<CustomExpressionField>>,
    /// 日志投递的过滤条件，不填表示投递全量日志。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub delivery_conditions: Option<Vec<DeliveryCondition>>,
    /// 采样比例，采用千分制，取值范围为1-1000，例如：填写 605 表示采样比例为 60.5%。不填表示采样比例为 100%。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sample: Option<u64>,
    /// 日志投递的输出格式，使用详情见 自定义日志输出格式 。不填表示为默认格式，默认格式逻辑如下： 当 TaskType 取值为 custom_endpoint 时，默认格式为多个 JSON
    /// 对象组成的数组，每个 JSON 对象为一条日志； 当 TaskType 取值为 s3 或 aws_s3 时，默认格式为 JSON Lines； 特别地，当 TaskType 取值为 cls 或
    /// log_analysis 时，LogFormat.FormatType 的值只能为 json，且 LogFormat 中其他参数将被忽略，建议不传 LogFormat。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub log_format: Option<LogFormat>,
    /// CLS 的配置信息。当 TaskType 取值为 cls 时，该参数必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cls: Option<CLSTopic>,
    /// 自定义 HTTP 服务的配置信息。当 TaskType 取值为 custom_endpoint 时，该参数必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub custom_endpoint: Option<CustomEndpoint>,
    /// S3 兼容（兼容 SigV4 鉴权算法）的对象存储的配置信息。当 TaskType 取值为 s3 时，该参数必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub s3: Option<S3>,
    /// AWS S3 的对象存储的配置信息，使用 IAM 角色授权，免长期密钥，仅适用于 AWS 原生 S3 。当 TaskType 为 aws_s3 时，该参数必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub awss3: Option<AWSS3>,
    /// 推送到 EdgeOne 日志库的配置信息，作为 EdgeOne 日志分析 的数据来源。当 TaskType = edgeone_logstore 时，该参数必填。
    /// 指定的日志库可以是当前账号下任意有权限站点的日志库，允许投递到跨站点的日志库。 可通过 DescribeLogStores 查询当前拥有的日志库，仅可选择 LogType Area
    /// 与当前推送任务相同的日志库作为投递目标。 若无可用的日志库，可先通过 CreateLogStore 接口创建对应日志库。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub log_store_delivery_info: Option<LogStoreDeliveryInfo>,
}

/// `CreateRealtimeLogDeliveryTaskResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/104112>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateRealtimeLogDeliveryTaskResponse {
    /// 创建成功的任务ID。
    pub task_id: Option<String>,
}

/// 实时日志投递到自定义 HTTP(S) 接口的配置信息。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CustomEndpoint {
    /// 实时日志投递的自定义 HTTP 接口地址，暂仅支持 HTTP/HTTPS 协议。
    #[builder(into)]
    pub url: Option<String>,
    /// 填写自定义的 SecretId 用于生成加密签名，如果源站需要鉴权此参数必填。
    #[builder(into)]
    pub access_id: Option<String>,
    /// 填写自定义的 SecretKey 用于生成加密签名，如果源站需要鉴权此参数必填。
    /// 敏感字段，受 [`SecretString`] 保护。
    #[serde(serialize_with = "tencent_cloud_common::serialize_option_secret")]
    #[builder(into)]
    pub access_key: Option<SecretString>,
    /// 数据压缩类型，取值有: gzip：使用 gzip 方式压缩。 不填表示不启用压缩。
    #[builder(into)]
    pub compress_type: Option<String>,
    /// POST 请求投递日志时，使用的应用层协议类型，取值有： http：HTTP 协议； https：HTTPS 协议。 如果不填默认根据填写的 URL 地址解析出协议类型。
    #[builder(into)]
    pub protocol: Option<String>,
    /// 投递日志时携带的自定义请求头。若您填写的头部名称为 Content-Type 等 EdgeOne
    /// 日志推送默认携带的头部，那么您填写的头部值将覆盖默认值。头部值引用单个变量${batchSize}，以获取每次 POST 请求中包含的日志条数。
    #[builder(into)]
    pub headers: Option<Vec<Header>>,
}

/// 实时日志投递任务中的自定义日志字段，字段支持自定义命名和配置取值表达式，使用详情见 自定义日志字段表达式。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CustomExpressionField {
    /// 自定义日志字段名称。可输入1-100个字符，允许的字符为字母、数字、_，仅能以字母开头，该名称不能重复。
    #[builder(into)]
    pub name: Option<String>,
    /// 自定义日志字段的取值表达式，表达式长度上限 4KB，语法说明详见 自定义日志字段表达式 。
    #[builder(into)]
    pub expression: Option<String>,
    /// 是否投递该字段，不填表示不投递此字段。
    #[builder(into)]
    pub enabled: Option<bool>,
}

/// 实时日志投递任务中的自定义日志字段。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CustomField {
    /// 自定义日志字段类型。从 HTTP 请求和响应中的指定位置提取数据，取值有： ReqHeader：从 HTTP 请求头中提取指定字段值； RspHeader：从 HTTP
    /// 响应头中提取指定字段值； Cookie: 从 Cookie 中提取指定字段值； ReqBody: 从 HTTP 请求正文中通过 Google RE2 正则表达式提取指定内容。
    #[builder(into)]
    pub name: Option<String>,
    /// 根据字段类型（Name）填入字段值的定义。需要区分大小写。 当字段类型为 ReqHeader、RspHeader、Cookie
    /// 时，填入需要提取值的参数名称，例如：Accept-Language。可输入 1-100 个字符，允许的字符开头为字母，中间为字母、数字、-，结尾为字母、数字； 当字段类型为 ReqBody
    /// 时，填入 Google RE2 正则表达式，正则表达式长度上限为 4KB。
    #[builder(into)]
    pub value: Option<String>,
    /// 是否投递该字段，不填表示不投递此字段。
    #[builder(into)]
    pub enabled: Option<bool>,
}

/// `DeleteRealtimeLogDeliveryTaskRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/104111>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteRealtimeLogDeliveryTaskRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 实时日志投递任务 ID。
    #[builder(into)]
    pub task_id: String,
}

/// 实时日志投递条件，用于定义投递日志范围。DeliveryCondition 数组内多个项的关系为“或”，内层 Conditions 数组内多个项的关系为“且”。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DeliveryCondition {
    /// 日志过滤条件，详细的过滤条件如下： EdgeResponseStatusCode：按照 EdgeOne 节点响应返回给客户端的状态码进行过滤。
    /// 支持运算符：equal、great、less、great_equal、less_equal 取值范围：任意大于等于 0 的整数
    /// OriginResponseStatusCode：按照源站响应状态码进行过滤。 支持运算符：equal、great、less、great_equal、less_equal
    /// 取值范围：任意大于等于 -1 的整数 SecurityAction：按照请求命中安全规则后的最终处置动作进行过滤。 支持运算符：equal 可选项如下： -：未知/未命中 Monitor：观察
    /// JSChallenge：JavaScript 挑战 Deny：拦截 Allow：放行 BlockIP：IP 封禁 Redirect：重定向 ReturnCustomPage：返回自定义页面
    /// ManagedChallenge：托管挑战 Silence：静默 LongDelay：长时间等待后响应 ShortDelay：短时间等待后响应
    /// SecurityModule：按照最终处置请求的安全模块名称进行过滤。 支持运算符：equal 可选项如下： -：未知/未命中 CustomRule：Web防护 – 自定义规则
    /// RateLimitingCustomRule：Web防护 – 速率限制规则 ManagedRule：Web防护 – 托管规则 L7DDoS：Web防护 – CC攻击防护
    /// BotManagement：Bot管理 – Bot基础管理 BotClientReputation：Bot管理 – 客户端画像分析 BotBehaviorAnalysis：Bot管理 –
    /// Bot智能分析 BotCustomRule：Bot管理 – 自定义Bot规则 BotActiveDetection：Bot管理 – 主动特征识别
    #[builder(into)]
    pub conditions: Option<Vec<QueryCondition>>,
}

/// `DescribeLogAnalysisDetailRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/134163>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeLogAnalysisDetailRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 数据归属地区，可选值： mainland：中国大陆境内； overseas：全球（不含中国大陆）。 注意：若站点服务区域为“全球可用区”，获取全部数据需要分别查询 mainland 和
    /// overseas 的数据。
    #[builder(into)]
    pub area: String,
    /// 开始时间，示例值：2020-04-29T00:00:00Z。套餐版本不同，支持的可查询开始时间至今的最大时间跨度不同，详情请见 套餐选型对比 。
    #[builder(into)]
    pub start_time: String,
    /// 结束时间，示例值：2020-04-30T00:00:00Z。单次查询的开始时间到结束时间跨度最大为 31 天。
    #[builder(into)]
    pub end_time: String,
    /// 日志类型，可选值： l7-access-logs：七层访问日志； web-attack：托管规则日志。 默认为 l7-access-logs 。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub log_type: Option<String>,
    /// 日志匹配条件 ，最大长度 12KB。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub condition: Option<String>,
    /// 分页查询限制数目，默认值：20，最大值 100。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 分页查询偏移量，默认为 0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 原始日志是否按时间排序返回；可选值： asc：升序； desc：降序。 默认为 desc。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sort: Option<String>,
}

/// `DescribeLogAnalysisDetailResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/134163>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeLogAnalysisDetailResponse {
    /// 符合日志匹配条件的日志详情列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub log_detail: Vec<LogItem>,
    /// 符合日志匹配条件的日志总数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
}

/// `DescribeLogAnalysisDownloadTasksRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/134162>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeLogAnalysisDownloadTasksRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 数据归属地区，可选值： mainland：中国大陆境内； overseas：全球（不含中国大陆）。 注意：若站点服务区域为“全球可用区”，获取全部数据需要分别查询 mainland 和
    /// overseas 的数据。
    #[builder(into)]
    pub area: String,
    /// 日志类型，可选值： l7-access-logs：七层访问日志； web-attack：托管规则日志。 默认为 l7-access-logs 。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub log_type: Option<String>,
    /// 过滤条件，Filters.Values 的上限为 20。详细的过滤条件如下： task-id：按照日志下载任务 ID进行过滤，可选值参考
    /// CreateLogAnalysisDownloadTask 接口返回的 TaskId。 取值参考：CreateLogAnalysisDownloadTask
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<AdvancedFilter>>,
    /// 分页查询限制数目，默认值：20，最大值 100。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 分页查询偏移量，默认为 0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
}

/// `DescribeLogAnalysisDownloadTasksResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/134162>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeLogAnalysisDownloadTasksResponse {
    /// 符合日志匹配条件的日志分析下载任务总条数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 符合日志匹配条件的日志分析下载任务列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tasks: Vec<LogAnalysisDownloadTask>,
}

/// `DescribeLogAnalysisStatisticsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/139856>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeLogAnalysisStatisticsRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 数据归属地区，可选值： mainland：中国大陆境内； overseas：全球（不含中国大陆）。 注意：若站点服务区域为“全球可用区”，获取全部数据需要分别查询 mainland 和
    /// overseas 的数据。
    #[builder(into)]
    pub area: String,
    /// 日志类型，可选值： l7-access-logs：七层访问日志； web-attack：托管规则日志。 默认为 l7-access-logs 。
    #[builder(into)]
    pub log_type: String,
    /// 开始时间，示例值：2020-04-29T00:00:00Z。套餐版本不同，支持的可查询开始时间至今的最大时间跨度不同，详情请见 套餐选型对比 。
    #[builder(into)]
    pub start_time: String,
    /// 结束时间，示例值：2020-04-30T00:00:00Z。单次查询的开始时间到结束时间跨度最大为 31 天。
    #[builder(into)]
    pub end_time: String,
    /// 统计查询语句，由 \[ 检索条件 \] | \[ SQL语句 \] 构成，管道符 “|” 后的 SQL 段必填；检索条件段可为空（如 | SELECT ...），表示在全量数据上聚合。长度上限
    /// 12KB，SQL 默认 Limit 100，最大 Limit 10000 。 示例： 带检索条件： ${EdgeCacheStatus} in \['miss','other'\] |
    /// select EdgeCacheStatus as status, count(\*) as cnt group by status limit 2 不带检索条件： | select
    /// EdgeCacheStatus as status, count(\*) as cnt group by status
    #[builder(into)]
    pub query: String,
}

/// `DescribeLogAnalysisStatisticsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/139856>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeLogAnalysisStatisticsResponse {
    /// 日志分析统计结果的列名，对应入参 Query 中 SQL 部分 SELECT 的字段。 示例： 入参 Query = ${EdgeCacheStatus} in
    /// \['miss','other'\] | select EdgeCacheStatus as status, count(*) as cnt group by status limit 2
    /// 出参 Columns = \["status","cnt"\]
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub columns: Vec<String>,
    /// 日志分析统计结果的数据行，每行值下标与列下标一一对应。 示例： Columns = \["status","cnt"\] Records =
    /// \[\["miss","9695"\],\["other","278"\]\]
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub records: Vec<StatisticsRecord>,
}

/// `DescribeRealtimeLogDeliveryTasksRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/104110>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeRealtimeLogDeliveryTasksRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 分页查询偏移量。默认值：0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页查询限制数目。默认值：20，最大值：1000。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 过滤条件，Filters.Values 的上限为 20。该参数不填写时，返回当前 zone-id 下所有实时日志投递任务信息。详细的过滤条件如下： task-id：按照实时日志投递任务
    /// ID进行过滤。不支持模糊查询。 task-name：按照实时日志投递任务名称进行过滤。支持模糊查询，使用模糊查询时，仅支持填写一个实时日志投递任务名称。
    /// entity-list：按照实时日志投递任务对应的实体进行过滤。不支持模糊查询。示例值：domain.example.com 或者 sid-2s69eb5wcms7。
    /// task-type：按照实时日志投递任务类型进行过滤。不支持模糊查询。可选项如下： cls: 推送到腾讯云 CLS； custom_endpoint：推送到自定义 HTTP(S) 地址；
    /// s3：推送到 S3 兼容（兼容 SigV4 鉴权算法）的对象存储的地址； log_analysis：推送到 EdgeOne 日志分析。 aws_s3：推送到 AWS S3 存储桶地址。
    /// edgeone_logstore：推送到 EdgeOne 日志库。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<AdvancedFilter>>,
}

/// `DescribeRealtimeLogDeliveryTasksResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/104110>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeRealtimeLogDeliveryTasksResponse {
    /// 符合查询条件的实时日志投递任务个数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 符合查询条件的所有实时日志投递任务列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub realtime_log_delivery_tasks: Vec<RealtimeLogDeliveryTask>,
}

/// `DownloadL4LogsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80636>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DownloadL4LogsRequest {
    /// 开始时间。
    #[builder(into)]
    pub start_time: String,
    /// 结束时间。
    #[builder(into)]
    pub end_time: String,
    /// 站点 ID 集合，此参数将于2024年05月30日后由可选改为必填，详见公告：[【腾讯云 EdgeOne】云 API 变更通知](https://cloud.tencent.com/document/product/1552/104902)。
    #[builder(into)]
    pub zone_ids: Vec<String>,
    /// 四层实例 ID 集合。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub proxy_ids: Option<Vec<String>>,
    /// 分页查询的限制数目，默认值为 20，最大查询条目为 300。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 分页的偏移量，默认值为 0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
}

/// `DownloadL4LogsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80636>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DownloadL4LogsResponse {
    /// 查询结果的总条数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 四层离线日志数据列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub data: Vec<L4OfflineLog>,
}

/// `DownloadL7LogsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80635>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DownloadL7LogsRequest {
    /// 开始时间。
    #[builder(into)]
    pub start_time: String,
    /// 结束时间。
    #[builder(into)]
    pub end_time: String,
    /// 站点ID集合，此参数将于2024年05月30日后由可选改为必填，详见公告：[【腾讯云 EdgeOne】云 API 变更通知](https://cloud.tencent.com/document/product/1552/104902)。
    #[builder(into)]
    pub zone_ids: Vec<String>,
    /// 子域名集合，不填默认选择全部子域名。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub domains: Option<Vec<String>>,
    /// 分页查询的限制数目，默认值为 20，最大查询条目为 300。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 分页的偏移量，默认值为 0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
}

/// `DownloadL7LogsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80635>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DownloadL7LogsResponse {
    /// 查询结果的总条数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 七层离线日志数据列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub data: Vec<L7OfflineLog>,
}

/// 离线日志详细信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct L4OfflineLog {
    /// 四层代理实例 ID。
    pub proxy_id: Option<String>,
    /// 日志所属区域，取值有： mainland：中国大陆境内; overseas：全球（不含中国大陆）。
    pub area: Option<String>,
    /// 离线日志数据包名。
    pub log_packet_name: Option<String>,
    /// 离线日志下载地址。
    pub url: Option<String>,
    /// 日志打包开始时间。
    pub log_start_time: Option<String>,
    /// 日志打包结束时间。
    pub log_end_time: Option<String>,
    /// 日志大小，单位为 Byte。
    pub size: Option<i64>,
}

/// 七层离线日志详细信息。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct L7OfflineLog {
    /// 离线日志域名。
    pub domain: Option<String>,
    /// 日志所属区域，取值有： mainland：中国大陆境内; overseas：全球（不含中国大陆）。
    pub area: Option<String>,
    /// 离线日志数据包名。
    pub log_packet_name: Option<String>,
    /// 离线日志下载地址。
    pub url: Option<String>,
    /// 日志打包开始时间。
    pub log_start_time: Option<String>,
    /// 日志打包结束时间。
    pub log_end_time: Option<String>,
    /// 日志原始大小，单位 Byte。
    pub size: Option<i64>,
}

/// 日志分析日志下载任务。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct LogAnalysisDownloadTask {
    /// 任务 ID。
    pub task_id: Option<String>,
    /// 站点 ID。
    pub zone_id: Option<String>,
    /// 数据归属地区，取值有： mainland：中国大陆境内； overseas：全球（不含中国大陆）。
    pub area: Option<String>,
    /// 开始时间，示例值：2020-04-29T00:00:00Z。
    pub start_time: Option<String>,
    /// 结束时间，示例值：2020-04-30T00:00:00Z。
    pub end_time: Option<String>,
    /// 日志类型，取值有： l7-access-logs：七层访问日志； web-attack：托管规则日志。
    pub log_type: Option<String>,
    /// 日志匹配条件 ，长度上限 12KB。
    pub condition: Option<String>,
    /// 文件格式，取值有： csv 。
    pub format: Option<String>,
    /// 原始日志是否按时间排序返回，取值有： asc：升序； desc：降序。
    pub sort: Option<String>,
    /// 任务状态，取值有： loading：处理中，等待生成下载链接； failed: 处理失败，当前任务无法下载; completed：已完成打包，可以下载。
    pub status: Option<String>,
    /// 任务创建时间，任务创建成功后将保留3天。
    pub create_time: Option<String>,
    /// 下载地址，仅当 Status = completed 时有返回值。
    pub url: Option<String>,
    /// 下载任务过期时间，过期后下载地址将不可用，请通过本接口获取新的下载地址。
    pub expire_time: Option<String>,
}

/// 实时日志投递的输出格式。您可以直接通过 FormatType 参数使用指定预设日志输出格式（JSON Lines /
/// csv），也可以在预设日志输出格式基础上，通过其他参数来自定义变体输出格式，使用详情见 自定义日志输出格式。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct LogFormat {
    /// 日志输出格式，取值有： json：使用预设日志输出格式 JSON Lines，单条日志中的字段以键值对方式呈现； csv：使用预设日志输出格式 csv，单条日志中仅呈现字段值，不呈现字段名称。
    /// template：使用用户自定义输出模板，单条日志中支持按照自定义模板进行自定义排版和拼接，需配合 RecordTemplate 字段使用。
    #[builder(into)]
    pub format_type: Option<String>,
    /// 在每个日志投递批次之前添加的字符串。每个日志投递批次可能包含多条日志记录。
    #[builder(into)]
    pub batch_prefix: Option<String>,
    /// 在每个日志投递批次后附加的字符串。
    #[builder(into)]
    pub batch_suffix: Option<String>,
    /// 单条日志前缀，在每条日志记录之前添加的字符串。
    #[builder(into)]
    pub record_prefix: Option<String>,
    /// 单条日志后缀，在每条日志记录后附加的字符串。
    #[builder(into)]
    pub record_suffix: Option<String>,
    /// 日志分隔符，插入日志记录之间作为分隔的字符串，取值有： \n：换行符； \t：制表符； ，：半角逗号。
    #[builder(into)]
    pub record_delimiter: Option<String>,
    /// 日志模板，单条日志的输出模板，长度限制 4KB，仅当 FormatType = template 生效。支持对配置的推送字段按照模板进行自定义排版和拼接。
    #[builder(into)]
    pub record_template: Option<String>,
    /// 字段分隔符，单条日志记录内，插入字段之间作为分隔符的字符串，仅当 FormatType = csv 生效。取值有： \t：制表符； ，：半角逗号； ;：半角分号。
    #[builder(into)]
    pub field_delimiter: Option<String>,
}

/// 日志分析的日志信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct LogItem {
    /// 日志产生的时间点，采用 unix 毫秒级时间戳。
    pub timestamp: Option<i64>,
    /// 日志的具体内容，采用JSON字符串格式。
    pub log_json: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct LogStoreDeliveryInfo {
    /// 推送目标日志库所属站点 ID。
    #[builder(into)]
    pub zone_id: Option<String>,
    /// 推送目标日志库的 ID 。
    #[builder(into)]
    pub log_store_id: Option<String>,
}

/// `ModifyRealtimeLogDeliveryTaskRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/104109>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyRealtimeLogDeliveryTaskRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 实时日志投递任务 ID。
    #[builder(into)]
    pub task_id: String,
    /// 实时日志投递任务的名称，格式为数字、英文、-和_组合，最多 200 个字符。不填保持原有配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub task_name: Option<String>,
    /// 实时日志投递任务的状态，取值有： enabled: 启用； disabled: 停用。 不填保持原有配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub delivery_status: Option<String>,
    /// 实时日志投递任务对应的实体（七层域名或者四层代理实例）列表。取值示例如下： 七层域名：domain.example.com； 四层代理实例：sid-2s69eb5wcms7。
    /// 不填保持原有配置。 取值参考： DescribeApplicationProxies
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub entity_list: Option<Vec<String>>,
    /// 投递的预设字段列表。不填保持原有配置。 取值参考：DescribeLogFields
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub fields: Option<Vec<String>>,
    /// 投递的自定义字段列表，支持在 HTTP 请求头、响应头、Cookie、请求正文中提取指定内容。 自定义字段名称不能重复，仅七层访问日志（LogType= l7-access-logs 或
    /// domain）支持添加自定义字段。 允许配置的自定义字段个数有配额限制，如遇配额不足请 [联系我们](https://cloud.tencent.com/online-service?from=sales&source=PRESALE)。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub custom_fields: Option<Vec<CustomField>>,
    /// 投递的自定义表达式字段列表，可以通过自定义日志推送字段名称和取值表达式，实现个性化的实时日志内容推送，使用详情见 [自定义日志字段表达式](https://cloud.tencent.com/document/product/1552/105794)。 仅七层访问日志（LogType= l7-access-logs 或
    /// domain）支持添加自定义字段。 允许配置的自定义字段个数有配额限制，如遇配额不足请 [联系我们](https://cloud.tencent.com/online-service?from=sales&source=PRESALE) 。 **注意**：若 CustomExpressionFields 中存在命名 与 Fields
    /// 和 CustomFields 中同名的字段，以 CustomExpressionFields 中的取值为准。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub custom_expression_fields: Option<Vec<CustomExpressionField>>,
    /// 日志投递的过滤条件。不填表示投递全量日志。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub delivery_conditions: Option<Vec<DeliveryCondition>>,
    /// 采样比例，采用千分制，取值范围为1-1000，例如：填写 605 表示采样比例为 60.5%。不填保持原有配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sample: Option<u64>,
    /// 日志投递的输出格式，使用详情见 自定义日志输出格式 。不填表示为默认格式，默认格式逻辑如下： 当 TaskType 取值为 custom_endpoint 时，默认格式为多个 JSON
    /// 对象组成的数组，每个 JSON 对象为一条日志； 当 TaskType 取值为 s3 时，默认格式为 JSON Lines； 特别地，当 TaskType 取值为 cls 或
    /// log_analysis 时，LogFormat.FormatType 的值只能为 json，且 LogFormat 中其他参数将被忽略，建议不传 LogFormat。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub log_format: Option<LogFormat>,
    /// 自定义 HTTP 服务的配置信息，不填保持原有配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub custom_endpoint: Option<CustomEndpoint>,
    /// S3 兼容（兼容 SigV4 鉴权算法）的对象存储的配置信息，不填保持原有配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub s3: Option<S3>,
    /// AWS S3 对象存储的配置信息，不填保持原有配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub awss3: Option<AWSS3>,
}

/// 实时日志投递任务。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RealtimeLogDeliveryTask {
    /// 实时日志投递任务 ID。
    pub task_id: Option<String>,
    /// 实时日志投递任务的名称。
    pub task_name: Option<String>,
    /// 实时日志投递任务的状态，取值有： enabled: 已启用； disabled: 已停用； deleted: 异常删除状态，请检查推送目的地是否还能正常接收日志。
    pub delivery_status: Option<String>,
    /// 实时日志投递任务类型，取值有： cls: 推送到腾讯云 CLS； custom_endpoint：推送到自定义 HTTP(S) 地址； s3：推送到 S3 兼容（兼容 SigV4
    /// 鉴权算法）的对象存储的地址； aws_s3：推送到 AWS S3 存储桶地址； edgeone_logstore：推送到 EdgeOne 日志库，作为 EdgeOne 日志分析 的数据来源。
    /// log_analysis：推送到 EdgeOne 日志分析。
    pub task_type: Option<String>,
    /// 实时日志投递任务对应的实体（七层域名或者四层代理实例）列表。取值示例如下： 七层域名：domain.example.com； 四层代理实例：sid-2s69eb5wcms7。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub entity_list: Vec<String>,
    /// 数据投递类型，取值有： l7-access-logs：七层访问日志； application：四层代理日志； function：边缘函数运行日志； web-attack：托管规则日志；
    /// domain：站点加速日志； web-rateLiming：速率限制和 CC 攻击防护日志； web-rule：自定义规则日志； web-bot：Bot 管理日志。
    pub log_type: Option<String>,
    /// 数据投递区域，取值有： mainland：中国大陆境内； overseas：全球（不含中国大陆）。
    pub area: Option<String>,
    /// 投递的预设字段列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub fields: Vec<String>,
    /// 投递的自定义字段列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub custom_fields: Vec<CustomField>,
    /// 投递的自定义表达式字段列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub custom_expression_fields: Vec<CustomExpressionField>,
    /// 日志投递的过滤条件。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub delivery_conditions: Vec<DeliveryCondition>,
    /// 采样比例，采用千分制，取值范围为1-1000，例如：605 表示采样比例为 60.5%。
    pub sample: Option<u64>,
    /// 日志投递的输出格式。出参为 null 时表示为默认格式，默认格式逻辑如下： 当 TaskType 取值为 custom_endpoint 时，默认格式为多个 JSON 对象组成的数组，每个
    /// JSON 对象为一条日志； 当 TaskType 取值为 s3 时，默认格式为 JSON Lines。
    pub log_format: Option<LogFormat>,
    /// CLS 的配置信息。
    pub cls: Option<CLSTopic>,
    /// 自定义 HTTP 服务的配置信息。
    pub custom_endpoint: Option<CustomEndpoint>,
    /// S3 兼容（兼容 SigV4 鉴权算法）的对象存储的配置信息。
    pub s3: Option<S3>,
    /// AWS S3 的对象存储的配置信息，使用 IAM 角色授权，免长期密钥，仅适用于 AWS 原生 S3 。
    pub awss3: Option<AWSS3>,
    /// 投递到 EdgeOne 日志库的配置信息。仅 TaskType = edgeone_logstore 或 TaskType = log_analysis 的任务有返回。
    pub log_store_delivery_info: Option<LogStoreDeliveryInfo>,
    /// 创建时间。
    pub create_time: Option<String>,
    /// 更新时间。
    pub update_time: Option<String>,
}

/// 实时日志投递到 AWS S3 兼容存储桶的配置信息。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct S3 {
    /// 不包含存储桶名称或路径的 URL，例如：`<https://storage.googleapis.com`、`https://s3.ap-northeast-2.amazonaws.com`、`https://cos.ap-nanjing.myqcloud.com`>。
    #[builder(into)]
    pub endpoint: Option<String>,
    /// 存储桶所在的地域，例如：`ap-northeast-2`。
    #[builder(into)]
    pub region: Option<String>,
    /// 存储桶名称和日志存储目录，例如：`your_bucket_name/EO-logs/`。如果存储桶中无此目录则会自动创建。
    #[builder(into)]
    pub bucket: Option<String>,
    /// 访问存储桶使用的 Access Key ID。
    #[builder(into)]
    pub access_id: Option<String>,
    /// 访问存储桶使用的 secret key。敏感字段，受 [`SecretString`] 保护。
    #[serde(serialize_with = "tencent_cloud_common::serialize_option_secret")]
    #[builder(into)]
    pub access_key: Option<SecretString>,
    /// 数据压缩类型，取值有: gzip：gzip压缩。 不填表示不启用压缩。
    #[builder(into)]
    pub compress_type: Option<String>,
}

/// 统计结果行。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct StatisticsRecord {
    /// 列表单行记录。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub record: Vec<String>,
}
