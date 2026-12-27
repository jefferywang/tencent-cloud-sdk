//! 数据统计相关接口 — 请求 / 响应与相关数据类型。

use bon::Builder;
use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Serialize};

use super::common::expose_option_secret;

fn serialize_secret_vec<S: serde::Serializer>(
    secrets: &Vec<SecretString>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    use serde::ser::SerializeSeq;
    let mut seq = serializer.serialize_seq(Some(secrets.len()))?;
    for secret in secrets {
        seq.serialize_element(secret.expose_secret())?;
    }
    seq.end()
}

/// 统计数据。
///
/// 被如下接口引用：DescribeCDNStatDetails, DescribeCDNUsageData, DescribeClientUploadAccelerationUsageData, DescribeReviewDetails, DescribeStorageDetails。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct StatDataItem {
    /// 数据所在时间区间的开始时间，使用 ISO 日期格式。示例值：`2020-09-07T00:00:00+08:00`
    pub time: Option<String>,
    /// 数据大小。存储空间的数据单位是字节；转码时长的数据单位是秒；流量数据单位是字节；带宽数据单位是比特每秒。示例值：`60`
    pub value: Option<u64>,
}

/// 播放统计信息。
///
/// 被如下接口引用：DescribeDailyMediaPlayStat, DescribeDailyMostPlayedStat。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DailyPlayStatInfo {
    /// 播放媒体文件的日期，使用 ISO 日期格式。示例值：`2018-10-01T18:00:00+08:00`
    pub date: Option<String>,
    /// 媒体文件 ID。示例值：`52815465466793`
    pub file_id: Option<String>,
    /// 播放次数。示例值：`1`
    pub play_times: Option<u64>,
    /// 播放流量，单位：字节。示例值：`12`
    pub traffic: Option<u64>,
}

/// 播放统计文件信息。
///
/// 被如下接口引用：DescribeDailyPlayStatFileList。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PlayStatFileInfo {
    /// 播放统计数据所属日期，使用 ISO 日期格式。示例值：`2025-01-10T00:00:00+08:00`
    pub date: Option<String>,
    /// 播放统计文件的 URL 地址。示例值：`http://vodcq123-111.cos.ap-chongqing.myqcloud.com/vodcq123/1/playstat/20250110/12345_20250110.csv.gz`
    pub url: Option<String>,
}

/// 播放统计信息。
///
/// 被如下接口引用：DescribeMediaPlayStatDetails。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PlayStatInfo {
    /// 数据所在时间区间的开始时间，使用 ISO 日期格式。示例值：`2023-09-08T02:23:29Z`
    pub time: Option<String>,
    /// 媒体文件 ID。示例值：`327083** 3604148`
    pub file_id: Option<String>,
    /// 播放次数。示例值：`10`
    pub play_times: Option<u64>,
    /// 播放流量，单位：字节。示例值：`10240`
    pub traffic: Option<u64>,
}

/// 图片审核次数统计数据。
///
/// 被如下接口引用：DescribeImageReviewUsageData。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ImageReviewUsageDataItem {
    /// 数据所在时间区间的开始时间，使用 ISO 日期格式。示例值：`2018-12-01T00:00:00+08:00`
    pub time: Option<String>,
    /// 次数。示例值：`10`
    pub count: Option<u64>,
}

/// License 请求次数统计数据。
///
/// 被如下接口引用：DescribeLicenseUsageData。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct LicenseUsageDataItem {
    /// 数据所在时间区间的开始时间，使用 ISO 日期格式。示例值：`2018-12-01T00:00:00+08:00`
    pub time: Option<String>,
    /// License 请求次数。示例值：`10`
    pub count: Option<u64>,
}

/// 任务统计数据，包括任务数和用量。
///
/// 被如下接口引用：DescribeAigcUsageData, DescribeMediaProcessUsageData。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TaskStatDataItem {
    /// 数据所在时间区间的开始时间，使用 ISO 日期格式。示例值：`2025-02-24T00:00:00+08:00`
    pub time: Option<String>,
    /// 任务数。示例值：`10`
    pub count: Option<u64>,
    /// 任务用量。示例值：`100`
    pub usage: Option<u64>,
}

/// 指定规格任务统计数据。
///
/// 被如下接口引用：DescribeMediaProcessUsageData。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SpecificationDataItem {
    /// 任务规格。示例值：`JITTranscoding.Audio`
    pub specification: Option<String>,
    /// 统计数据。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub data: Vec<TaskStatDataItem>,
}

/// 视频处理任务统计数据。
///
/// 被如下接口引用：DescribeMediaProcessUsageData。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TaskStatData {
    /// 任务类型。示例值：`Transcoding`
    pub task_type: Option<String>,
    /// 任务数统计数据概览，用量单位为秒。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub summary: Vec<TaskStatDataItem>,
    /// 不同规格任务统计数据详情。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub details: Vec<SpecificationDataItem>,
}

/// AIGC 统计数据。
///
/// 被如下接口引用：DescribeAigcUsageData。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AigcUsageDataItem {
    /// AIGC 规格。示例值：`ViduQ2_720P`
    pub specification: Option<String>,
    /// 用量数据。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub data_set: Vec<TaskStatDataItem>,
}

/// AIGC 生文明细数据。
///
/// 被如下接口引用：DescribeAigcUsageData。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AigcTextDetailData {
    /// 请求开始时间（RFC3339）。示例值：`2026-06-28T15:28:09Z`
    pub timestamp: Option<String>,
    /// 网关层请求 ID。示例值：`019f0ed8-6116-77a1-a09e-53741629cb8c`
    pub req_id: Option<String>,
    /// 后端模型返回的对话 ID。示例值：`019f0ed8-6116-77a1-a09e-53741629cb8c`
    pub chat_id: Option<String>,
    /// 返回给客户端的 HTTP 状态码。示例值：`200`
    pub status_code: Option<u64>,
    /// 模型名。示例值：`gpt-5.4`
    pub model: Option<String>,
    /// 应用 ID。示例值：`251441341`
    pub sub_app_id: Option<u64>,
    /// 脱敏后的 api_key：前 8 位 +（长度 ≤ 8 时原样返回）。示例值：`D2JJ0DHJ`
    pub api_key: Option<String>,
    /// 是否流式返回。示例值：`true`
    pub stream: Option<bool>,
    /// 输入 token 数。示例值：`11`
    pub input_tokens: Option<u64>,
    /// 输出 token 数。示例值：`51`
    pub output_tokens: Option<u64>,
    /// 命中 prompt 缓存的 token 数。示例值：`0`
    pub cache_input_tokens: Option<u64>,
    /// 总 token 数。示例值：`62`
    pub total_tokens: Option<u64>,
    /// 生成阶段的 tokens/秒。示例值：`72.67847569910944`
    #[serde(rename = "TPS")]
    pub tps: Option<f64>,
    /// 首字延迟（Time To First Token），单位：秒。示例值：`1.236`
    #[serde(rename = "TTFT")]
    pub ttft: Option<f64>,
    /// 端到端总耗时，单位：秒。示例值：`1.937`
    pub total: Option<f64>,
    /// 入口协议：`completions` / `responses` / `anthropic`。示例值：`completions`
    pub api_type: Option<String>,
}

/// AIGC 生文明细。
///
/// 被如下接口引用：DescribeAigcUsageData。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AigcTextDetail {
    /// 每页条数。示例值：`50`
    pub page_size: Option<u64>,
    /// 上一页响应中返回的 scroll_token，用于翻下一页。示例值：`eyJ0cyI6IjIwMjYtMDctMDFUMDg6MDU6MTEuMjc5WiIsImlkIjoiNmE0NGNhMzgxMDJiNzQzMWZlZmM1NDI2In0`
    pub scroll_token: Option<String>,
    /// 生文详细数据。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub data: Vec<AigcTextDetailData>,
}

/// 资源包中包含的资源。
///
/// 被如下接口引用：DescribePrepaidProducts。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ProductInstanceResource {
    /// 资源类型。枚举值：`Storage`、`Traffic`、`Transcode`、`TESHD`、`Review`、`MediaProcess`、`MLLMMediaProcess`。示例值：`Storage`
    pub resource_type: Option<String>,
    /// 资源包额度。示例值：`100000000000`
    pub amount: Option<u64>,
    /// 资源包余量。示例值：`0`
    pub left: Option<u64>,
}

/// 预付费商品实例。
///
/// 被如下接口引用：DescribePrepaidProducts。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ProductInstance {
    /// 预付费商品实例类型，取值有：`StarterPackage`、`MiniProgramPlugin`、`ResourcePackage`。示例值：`ResourcePackage`
    pub product_type: Option<String>,
    /// 资源包实例起始日期。使用 ISO 日期格式。示例值：`2019-02-23T16:00:00Z`
    pub start_time: Option<String>,
    /// 资源包实例过期日期。使用 ISO 日期格式。示例值：`2020-02-23T16:01:00Z`
    pub expire_time: Option<String>,
    /// 资源包实例 ID。示例值：`50011-251007502-27891`
    pub product_instance_id: Option<String>,
    /// 系统最近一次扣除资源包的日期。使用 ISO 日期格式。示例值：`2020-02-22T16:00:00Z`
    pub last_consume_date: Option<String>,
    /// 资源包绑定 License 状态，取值有：`0`（未绑定）、`1`（已绑定）。示例值：`0`
    pub bind_status: Option<u64>,
    /// 预付费资源包实例中包含的资源包列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub resource_set: Vec<ProductInstanceResource>,
    /// 资源包实例的状态，取值有：`Effective`、`Isolated`。示例值：`Effective`
    pub product_instance_status: Option<String>,
    /// 资源包实例的可退还状态，取值有：`FullRefund`、`Denied`。示例值：`Denied`
    pub refund_status: Option<String>,
    /// 自动续费状态，取值有：`Never`、`Expire`、`ExpireOrUseOut`、`NotSupport`。示例值：`Expire`
    pub renew_status: Option<String>,
}

/// 云点播存储用量的分区统计数据。
///
/// 被如下接口引用：DescribeStorageData。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct StorageStatData {
    /// 点播存储的计费区域，可能值：`Chinese Mainland`、`Outside Chinese Mainland`。示例值：`Chinese Mainland`
    pub area: Option<String>,
    /// 当前总存储量，单位是字节。示例值：`40000`
    pub total_storage: Option<u64>,
    /// 当前低频存储量，单位是字节。示例值：`10000`
    pub infrequent_storage: Option<u64>,
    /// 当前标准存储量，单位是字节。示例值：`10000`
    pub standard_storage: Option<u64>,
    /// 当前归档存储量，单位是字节。示例值：`10000`
    pub archive_storage: Option<u64>,
    /// 当前深度归档存储量，单位是字节。示例值：`10000`
    pub deep_archive_storage: Option<u64>,
}

/// `DescribeCDNUsageDataRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/38291>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeCDNUsageDataRequest {
    /// 起始日期，使用 ISO 日期格式。示例值：`2018-12-01T00:00:00+08:00`
    #[builder(into)]
    pub start_time: String,
    /// 结束日期，需大于开始日期，使用 ISO 日期格式。示例值：`2018-12-03T00:00:00+08:00`
    #[builder(into)]
    pub end_time: String,
    /// CDN 统计数据类型，有效值：`Flux`（流量，单位为 byte）、`Bandwidth`（带宽，单位为 bps）。示例值：`Flux`
    #[builder(into)]
    pub data_type: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 用量数据的时间粒度，单位：分钟，取值有：`5`、`60`、`1440`。默认值为 `1440`。示例值：`5`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub data_interval: Option<u64>,
    /// 域名列表。一次最多查询 20 个域名的用量数据。示例值：`["myexample.com","myexample2.com"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub domain_names: Option<Vec<String>>,
}

/// `DescribeCDNUsageDataResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/38291>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeCDNUsageDataResponse {
    /// 时间粒度，单位：分钟。示例值：`1440`
    pub data_interval: Option<u64>,
    /// CDN 统计数据。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub data: Vec<StatDataItem>,
}

/// `DescribeClientUploadAccelerationUsageDataRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/78907>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeClientUploadAccelerationUsageDataRequest {
    /// 起始日期。使用 ISO 日期格式。示例值：`2020-09-07T00:00:00+08:00`
    #[builder(into)]
    pub start_time: String,
    /// 结束日期，需大于等于起始日期。使用 ISO 日期格式。示例值：`2020-09-09T23:59:59+08:00`
    #[builder(into)]
    pub end_time: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 客户端上传加速类型，取值有：`AccelerationWithHTTP`、`AccelerationWithQUIC`。默认查询所有加速类型的用量。示例值：`AccelerationWithHTTP`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub r#type: Option<String>,
}

/// `DescribeClientUploadAccelerationUsageDataResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/78907>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeClientUploadAccelerationUsageDataResponse {
    /// 客户端上传加速统计数据。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub client_upload_acceleration_usage_data_set: Vec<StatDataItem>,
}

/// `DescribeDailyMediaPlayStatRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/53312>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDailyMediaPlayStatRequest {
    /// 媒体文件 ID。示例值：`523123456`
    #[builder(into)]
    pub file_id: String,
    /// 起始日期，使用 ISO 日期格式。该参数仅日期部分有效。示例值：`2023-08-01T10:00:00Z`
    #[builder(into)]
    pub start_date: String,
    /// 结束日期，使用 ISO 日期格式。该参数仅日期部分有效。示例值：`2023-08-02T10:00:00Z`
    #[builder(into)]
    pub end_date: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}

/// `DescribeDailyMediaPlayStatResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/53312>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDailyMediaPlayStatResponse {
    /// 播放统计数据。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub daily_play_stat_info_set: Vec<DailyPlayStatInfo>,
}

/// `DescribeDailyPlayStatFileListRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/51026>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDailyPlayStatFileListRequest {
    /// 起始日期，使用 ISO 日期格式。示例值：`2020-12-01T00:00:00+08:00`
    #[builder(into)]
    pub start_time: String,
    /// 结束日期，使用 ISO 日期格式。示例值：`2020-12-02T00:00:00+08:00`
    #[builder(into)]
    pub end_time: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}

/// `DescribeDailyPlayStatFileListResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/51026>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDailyPlayStatFileListResponse {
    /// 播放统计文件列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub play_stat_file_set: Vec<PlayStatFileInfo>,
}

/// `DescribeImageReviewUsageDataRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/73215>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeImageReviewUsageDataRequest {
    /// 起始日期。使用 ISO 日期格式。示例值：`2020-09-07T00:00:00+08:00`
    #[builder(into)]
    pub start_time: String,
    /// 结束日期，需大于等于起始日期。使用 ISO 日期格式。示例值：`2020-09-09T23:59:59+08:00`
    #[builder(into)]
    pub end_time: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}

/// `DescribeImageReviewUsageDataResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/73215>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeImageReviewUsageDataResponse {
    /// 图片审核次数统计数据，展示查询时间范围内的图片审核次数的概览数据。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub image_review_usage_data_set: Vec<ImageReviewUsageDataItem>,
}

/// `DescribeLicenseUsageDataRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/73787>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeLicenseUsageDataRequest {
    /// 起始日期。使用 ISO 日期格式。示例值：`2020-09-07T00:00:00+08:00`
    #[builder(into)]
    pub start_time: String,
    /// 结束日期，需大于等于起始日期。使用 ISO 日期格式。示例值：`2020-09-09T23:59:59+08:00`
    #[builder(into)]
    pub end_time: String,
    /// License 类型，默认为 `CommercialDRMLicense`。目前支持的 License 类型包括：`CommercialDRMLicense`（商业级 DRM License）。示例值：`CommercialDRMLicense`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub license_type: Option<String>,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}

/// `DescribeLicenseUsageDataResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/73787>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeLicenseUsageDataResponse {
    /// License 查询次数统计数据，展示所查询 License 次数的明细数据。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub license_usage_data_set: Vec<LicenseUsageDataItem>,
}

/// `DescribeAigcUsageDataRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/126446>
#[derive(Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeAigcUsageDataRequest {
    /// 起始日期。使用 ISO 日期格式。示例值：`2025-11-18T00:00:00+08:00`
    #[builder(into)]
    pub start_time: String,
    /// 结束日期，需大于等于起始日期。使用 ISO 日期格式。示例值：`2025-11-18T23:59:59+08:00`
    #[builder(into)]
    pub end_time: String,
    /// AIGC 类型。枚举值：`Video`、`Image`、`Text`、`Audio`、`3D`、`SceneAigcVideo`、`SceneAigcImage`、`SceneAigcAudio`、`SceneAigcTime`、`TextDetail`。示例值：`Image`
    #[builder(into)]
    pub aigc_type: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// API Key。敏感字段，受 [`SecretString`] 保护。示例值：`abcxxx`
    #[serde(
        rename = "APIKey",
        skip_serializing_if = "Option::is_none",
        serialize_with = "tencent_cloud_common::serialize_option_secret"
    )]
    #[builder(into)]
    pub api_key: Option<SecretString>,
    /// API Key 列表。敏感字段，受 [`SecretString`] 保护。示例值：`["abcxxx"]`
    #[serde(
        rename = "APIKeys",
        skip_serializing_if = "Option::is_none",
        serialize_with = "serialize_option_secret_vec"
    )]
    #[builder(into)]
    pub api_keys: Option<Vec<SecretString>>,
    /// 查询游标。示例值：`eyJvZm***JjMTIzIn0=`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub scroll_token: Option<String>,
    /// 每页大小，最大 200，超出会被截断为 200。示例值：`100`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub page_size: Option<u64>,
    /// 生文 RequestId，当 AigcType 为 `TextDetail` 时有效。示例值：`019eca07-3ba2-7188-b7dc-52aebc032fae`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub req_id: Option<String>,
}

fn serialize_option_secret_vec<S: serde::Serializer>(
    secrets: &Option<Vec<SecretString>>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    match secrets {
        Some(values) => serialize_secret_vec(values, serializer),
        None => serializer.serialize_none(),
    }
}

impl std::fmt::Debug for DescribeAigcUsageDataRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DescribeAigcUsageDataRequest")
            .field("start_time", &self.start_time)
            .field("end_time", &self.end_time)
            .field("aigc_type", &self.aigc_type)
            .field("sub_app_id", &self.sub_app_id)
            .field("api_key", &self.api_key.as_ref().map(|_| "***"))
            .field(
                "api_keys",
                &self.api_keys.as_ref().map(|keys| vec!["***"; keys.len()]),
            )
            .field("scroll_token", &self.scroll_token)
            .field("page_size", &self.page_size)
            .field("req_id", &self.req_id)
            .finish()
    }
}

impl DescribeAigcUsageDataRequest {
    /// 暴露 API Key 明文。
    pub fn api_key(&self) -> Option<&str> {
        expose_option_secret(&self.api_key)
    }

    /// 暴露 API Key 列表明文。
    pub fn api_keys(&self) -> Option<Vec<&str>> {
        self.api_keys
            .as_ref()
            .map(|keys| keys.iter().map(ExposeSecret::expose_secret).collect())
    }
}

/// `DescribeAigcUsageDataResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/126446>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeAigcUsageDataResponse {
    /// AIGC 统计数据。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub aigc_usage_data_set: Vec<AigcUsageDataItem>,
    /// 生文详细日志。注意：此字段可能返回 null，表示取不到有效值。
    pub aigc_text_details: Option<AigcTextDetail>,
}

/// `DescribeMediaPlayStatDetailsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/71555>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeMediaPlayStatDetailsRequest {
    /// 媒体文件 ID。示例值：`5285485487985271487`
    #[builder(into)]
    pub file_id: String,
    /// 起始时间，使用 ISO 日期格式。示例值：`2018-12-01T00:00:00+08:00`
    #[builder(into)]
    pub start_time: String,
    /// 结束时间，使用 ISO 日期格式。示例值：`2018-12-07T00:00:00+08:00`
    #[builder(into)]
    pub end_time: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1450001234`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 统计时间粒度，有效值：`Hour`、`Day`。默认按时间跨度决定，小于 1 天以小时为粒度，大于等于 1 天则以天为粒度。示例值：`Day`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub interval: Option<String>,
}

/// `DescribeMediaPlayStatDetailsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/71555>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeMediaPlayStatDetailsResponse {
    /// 播放统计数据。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub play_stat_info_set: Vec<PlayStatInfo>,
}

/// `DescribePrepaidProductsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/54091>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribePrepaidProductsRequest {}

/// `DescribePrepaidProductsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/54091>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribePrepaidProductsResponse {
    /// 购买的预付费商品实例列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub product_instance_set: Vec<ProductInstance>,
}

/// `DescribeReviewDetailsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/35290>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeReviewDetailsRequest {
    /// 起始日期。使用 ISO 日期格式。示例值：`2018-12-01T16:00:00Z`
    #[builder(into)]
    pub start_time: String,
    /// 结束日期，需大于起始日期。使用 ISO 日期格式。示例值：`2018-12-03T16:00:00Z`
    #[builder(into)]
    pub end_time: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}

/// `DescribeReviewDetailsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/35290>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeReviewDetailsResponse {
    /// 发起内容智能识别次数。示例值：`10`
    pub total_count: Option<u64>,
    /// 内容智能识别总时长。示例值：`11901`
    pub total_duration: Option<u64>,
    /// 内容智能识别时长统计数据，每天一个数据。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub data: Vec<StatDataItem>,
}

/// `DescribeStorageDetailsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/41462>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeStorageDetailsRequest {
    /// 起始时间，格式按照 ISO 8601 标准表示。示例值：`2018-12-01T00:00:00+08:00`
    #[builder(into)]
    pub start_time: String,
    /// 结束时间，需大于开始日期，格式按照 ISO 8601 标准表示。示例值：`2018-12-07T00:00:00+08:00`
    #[builder(into)]
    pub end_time: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1450001234`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 统计时间粒度，有效值：`Minute`（以 5 分钟为粒度）、`Day`（以天为粒度）。示例值：`Minute`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub interval: Option<String>,
    /// 查询的存储类型，默认值为 `TotalStorage`。示例值：`StandardStorage`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub storage_type: Option<String>,
    /// 查询的存储区域，有效值：`Chinese Mainland`、`Outside Chinese Mainland`。默认值为 `Chinese Mainland`。示例值：`Chinese Mainland`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub area: Option<String>,
}

/// `DescribeStorageDetailsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/41462>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeStorageDetailsResponse {
    /// 存储统计数据，每 5 分钟或每天一条数据。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub data: Vec<StatDataItem>,
}

/// `DescribeDailyMostPlayedStatRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/53311>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDailyMostPlayedStatRequest {
    /// 查询日期，使用 ISO 日期格式。该参数仅日期部分有效。示例值：`2023-08-01T10:00:00Z`
    #[builder(into)]
    pub date: String,
    /// 域名。查询该域名播放 Top100 的媒体文件的统计数据。默认查询所有域名的播放统计数据。示例值：`myexample.com`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub domain_name: Option<String>,
    /// Top 数据的统计指标，取值有：`Traffic`、`PlayTimes`。默认值为 `Traffic`。示例值：`Traffic`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub metric: Option<String>,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}

/// `DescribeDailyMostPlayedStatResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/53311>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDailyMostPlayedStatResponse {
    /// 媒体文件播放统计信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub daily_play_stat_info_set: Vec<DailyPlayStatInfo>,
}

/// `DescribeMediaProcessUsageDataRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/41464>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeMediaProcessUsageDataRequest {
    /// 起始日期。使用 ISO 日期格式。示例值：`2020-09-07T00:00:00+08:00`
    #[builder(into)]
    pub start_time: String,
    /// 结束日期，需大于等于起始日期。使用 ISO 日期格式。示例值：`2020-09-09T23:59:59+08:00`
    #[builder(into)]
    pub end_time: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 查询视频处理任务类型。示例值：`Transcoding-TESHD`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub r#type: Option<String>,
}

/// `DescribeMediaProcessUsageDataResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/41464>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeMediaProcessUsageDataResponse {
    /// 视频处理统计数据概览，展示所查询任务的概览以及详细数据。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub media_process_data_set: Vec<TaskStatData>,
}

/// `DescribeStorageDataRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/41463>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeStorageDataRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1250000001`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}

/// `DescribeStorageDataResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/41463>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeStorageDataResponse {
    /// 当前媒体总量。示例值：`100`
    pub media_count: Option<u64>,
    /// 当前总存储量，单位是字节。示例值：`4000000`
    pub total_storage: Option<u64>,
    /// 当前标准存储量，单位是字节。示例值：`2000000`
    pub standard_storage: Option<u64>,
    /// 当前低频存储量，单位是字节。示例值：`0`
    pub infrequent_storage: Option<u64>,
    /// 当前归档存储量，单位是字节。示例值：`1000000`
    pub archive_storage: Option<u64>,
    /// 当前深度归档存储量，单位是字节。示例值：`1000000`
    pub deep_archive_storage: Option<u64>,
    /// 各计费区域的存储用量。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub storage_stat: Vec<StorageStatData>,
}

/// `DescribeCDNStatDetailsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/50519>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeCDNStatDetailsRequest {
    /// 查询指标，取值有：`Traffic`、`Bandwidth`、`Requests`、`QUICRequests`、`IpVisit`。示例值：`Traffic`
    #[builder(into)]
    pub metric: String,
    /// 起始时间，使用 ISO 日期格式。示例值：`2023-08-01T10:00:00Z`
    #[builder(into)]
    pub start_time: String,
    /// 结束时间，使用 ISO 日期格式。示例值：`2023-08-02T10:00:00Z`
    #[builder(into)]
    pub end_time: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 域名列表。一次最多查询 20 个域名的数据。示例值：`["myexample.com","myexample2.com"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub domain_names: Option<Vec<String>>,
    /// 服务区域。默认为中国大陆。示例值：`Chinese Mainland`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub area: Option<String>,
    /// 用户所在地区。Area 为 `Chinese Mainland` 时有效。示例值：`["Beijing", "Shanxi"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub districts: Option<Vec<String>>,
    /// 用户所属运营商信息。Area 为 `Chinese Mainland` 时有效。示例值：`["China Telecom"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub isps: Option<Vec<String>>,
    /// 每条数据的时间粒度，单位：分钟，取值有：`5`、`1440`。示例值：`5`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub data_interval: Option<u64>,
}

/// `DescribeCDNStatDetailsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/50519>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeCDNStatDetailsResponse {
    /// 每条数据的时间粒度，单位：分钟。示例值：`5`
    pub data_interval: Option<u64>,
    /// CDN 用量数据。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub data: Vec<StatDataItem>,
}
