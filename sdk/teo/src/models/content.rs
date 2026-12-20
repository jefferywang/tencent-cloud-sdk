//! 内容管理相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// 节点缓存清除类型取值为 purge_cache_tag 时附带的信息。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CacheTag {
    /// 待清除缓存的域名列表。
    #[builder(into)]
    pub domains: Option<Vec<String>>,
}

/// `CreatePrefetchTaskRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80704>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreatePrefetchTaskRequest {
    /// 站点 ID。 若您希望快速提交不同站点下的 Targets Url，可以将其填写为 *，但前提是调用该 API 的账号必须具备主账号下全部站点资源的权限。
    #[builder(into)]
    pub zone_id: String,
    /// 要预热的资源列表，必填。每个元素格式类似如下: <http://www.example.com/example.txt>。 注意：提交任务数受计费套餐配额限制，请查看 [EO计费套餐](https://cloud.tencent.com/document/product/1552/77380)。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub targets: Option<Vec<String>>,
    /// 预热模式，取值有： default：默认模式，即预热到中间层； edge：边缘预热模式，即预热到边缘和中间层。 不填写时，默认值为 default。 注意事项：
    /// 1.预热至边缘产生的边缘层流量，会计入计费流量； 2.边缘预热默认分配单独的预热额度 1000 条/天，不消费常规预热额度。 说明： 该参数为白名单功能，如有需要，请联系腾讯云工程师处理。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub mode: Option<String>,
    /// 若需要携带 HTTP 头部信息预热，可入参该参数，否则放空即可。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub headers: Option<Vec<Header>>,
    /// 媒体分片预热控制，取值有： on：开启分片预热，预热描述文件，并递归解析描述文件分片进行预热； off：仅预热提交的描述文件； 不填写时，默认值为 off。 注意事项： 1. 支持的描述文件为
    /// M3U8，对应分片为 TS； 2. 要求描述文件能正常请求，并按行业标准描述分片路径； 3. 递归解析深度不超过 3 层； 4.
    /// 解析获取的分片会正常累加每日预热用量，当用量超出配额时，会静默处理，不再执行预热。 说明： 该参数为白名单功能，如有需要，请联系腾讯云工程师处理。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub prefetch_media_segments: Option<String>,
}

/// `CreatePrefetchTaskResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80704>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreatePrefetchTaskResponse {
    /// 任务 ID。
    pub job_id: Option<String>,
    /// 失败的任务列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub failed_list: Vec<FailReason>,
}

/// `CreatePurgeTaskRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80703>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreatePurgeTaskRequest {
    /// 站点 ID。 若您希望快速提交不同站点下的 Targets Url，可以将其填写为 *，但前提是调用该 API 的账号必须具备主账号下全部站点资源的权限。
    #[builder(into)]
    pub zone_id: String,
    /// 节点缓存清除类型，取值有： purge_url：URL刷新； purge_prefix：目录刷新； purge_host：Hostname 刷新；
    /// purge_all：站点下全部缓存刷新（取该值时不支持 ZoneId 入参为 *）； purge_cache_tag：cache-tag 刷新。 缓存清除类型详情请查看[清除缓存](https://cloud.tencent.com/document/product/1552/70759)。
    #[builder(into)]
    pub r#type: String,
    /// 节点缓存清除方法，针对目录刷新、Hostname 刷新以及刷新全部缓存类型有效，取值有： invalidate：仅刷新目录下产生了更新的资源；
    /// delete：无论目录下资源是否更新都刷新节点资源。 默认值： invalidate。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub method: Option<String>,
    /// 需清除缓存的资源列表，如 <https://www.example.com/example.jpg，必须携带协议信息。更多元素格式依据清除缓存类型而定，可参考下方接口调用示例>。 单次提交的任务数受计费套餐配额限制，请查看 [EO 计费套餐](https://cloud.tencent.com/document/product/1552/77380)。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub targets: Option<Vec<String>>,
    /// 节点缓存清除类型取值为 purge_cache_tag 时，该参数必填，入参值为域名。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cache_tag: Option<CacheTag>,
}

/// `CreatePurgeTaskResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80703>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreatePurgeTaskResponse {
    /// 任务 ID。
    pub job_id: Option<String>,
    /// 失败的任务列表及原因。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub failed_list: Vec<FailReason>,
}

/// `DescribeContentQuotaRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80701>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeContentQuotaRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
}

/// `DescribeContentQuotaResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80701>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeContentQuotaResponse {
    /// 刷新相关配额。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub purge_quota: Vec<Quota>,
    /// 预热相关配额。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub prefetch_quota: Vec<Quota>,
}

/// `DescribePrefetchOriginLimitRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/126842>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribePrefetchOriginLimitRequest {
    /// 站点ID。
    #[builder(into)]
    pub zone_id: String,
    /// 分页查询偏移量，默认为 0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页查询限制数目，默认值：20，上限：100。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 过滤条件，Filters.Values 的上限为 20。详细的过滤条件如下： domain-name：按照域名过滤。domain-name 形如：www.qq.com，不支持模糊查询；
    /// area：按照限制加速区域过滤，不支持模糊查询。可选项： Overseas：全球可用区（不含中国大陆）； MainlandChina：中国大陆可用区。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
}

/// `DescribePrefetchOriginLimitResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/126842>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribePrefetchOriginLimitResponse {
    /// 回源限速限制总数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 回源限速限制详情List。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub limits: Vec<PrefetchOriginLimit>,
}

/// `DescribePrefetchTasksRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80700>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribePrefetchTasksRequest {
    /// 站点ID。此参数将于2024年05月30日后由可选改为必填，详见公告：[【腾讯云 EdgeOne】云 API 变更通知](https://cloud.tencent.com/document/product/1552/104902)。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub zone_id: Option<String>,
    /// 查询起始时间，时间与 job-id 必填一个。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub start_time: Option<String>,
    /// 查询结束时间，时间与 job-id 必填一个。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub end_time: Option<String>,
    /// 分页查询偏移量，默认为 0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页查询限制数目，默认值：20，上限：1000。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 过滤条件，Filters.Values 的上限为 20。详细的过滤条件如下： job-id：按照任务 ID 进行过滤。job-id
    /// 形如：1379afjk91u32h，暂不支持多值，不支持模糊查询； target：按照目标资源信息进行过滤。target 形如：<http://www.qq.com/1.txt，暂不支持多值，不支持模糊查询>； domains：按照域名行过滤。domains
    /// 形如：www.qq.com，不支持模糊查询； statuses：按照任务状态进行过滤，不支持模糊查询。可选项： processing：处理中 success：成功 failed：失败
    /// timeout：超时 canceled：已取消 invalid：无效。即源站响应非 2xx 状态码，请检查源站服务。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<AdvancedFilter>>,
}

/// `DescribePrefetchTasksResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80700>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribePrefetchTasksResponse {
    /// 该查询条件总共条目数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 任务结果列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tasks: Vec<Task>,
}

/// `DescribePurgeTasksRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80699>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribePurgeTasksRequest {
    /// 站点 ID。此参数将于2024年05月30日后由可选改为必填，详见公告：[【腾讯云 EdgeOne】云 API 变更通知](https://cloud.tencent.com/document/product/1552/104902)。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub zone_id: Option<String>,
    /// 查询起始时间，时间与 job-id 必填一个。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub start_time: Option<String>,
    /// 查询结束时间，时间与 job-id 必填一个。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub end_time: Option<String>,
    /// 分页查询偏移量，默认为 0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页查询限制数目，默认值：20，最大值：1000。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 过滤条件，Filters.Values的上限为20。详细的过滤条件如下： job-id：按照任务 ID 进行过滤。job-id
    /// 形如：1379afjk91u32h，暂不支持多值，不支持模糊查询； target：按照目标资源信息进行过滤，target 形如：<http://www.qq.com/1.txt> 或者 tag1，暂不支持多值，支持模糊查询；
    /// domains：按照域名进行过滤，形如：www.qq.com，不支持模糊查询； statuses：按照任务状态进行过滤，不支持模糊查询。可选项： processing：处理中
    /// success：成功 failed：失败 timeout：超时 canceled：已取消 type：按照清除缓存类型进行过滤，暂不支持多值，不支持模糊查询。可选项： purge_url：URL
    /// purge_prefix：前缀 purge_all：全部缓存内容 purge_host：Hostname purge_cache_tag：CacheTag
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<AdvancedFilter>>,
}

/// `DescribePurgeTasksResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80699>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribePurgeTasksResponse {
    /// 该查询条件总共条目数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 任务结果列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tasks: Vec<Task>,
}

/// 失败原因
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct FailReason {
    /// 失败原因。
    pub reason: Option<String>,
    /// 处理失败的资源列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub targets: Vec<String>,
}

/// `ModifyPrefetchOriginLimitRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/126841>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyPrefetchOriginLimitRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 加速域名。
    #[builder(into)]
    pub domain_name: String,
    /// 回源限速限制的加速区域。 预热时，该加速区域将会受到配置的Bandwidth值限制。取值有： Overseas：全球可用区（不含中国大陆）； MainlandChina：中国大陆可用区。
    #[builder(into)]
    pub area: String,
    /// 回源限速带宽。 预热时回到源站的带宽上限值，取值范围 100 – 100,000，单位 Mbps。
    #[builder(into)]
    pub bandwidth: i64,
    /// 回源限速限制控制开关。 用于启用/删除本条回源限速限制，取值有： on：启用限制； off：删除限制。
    #[builder(into)]
    pub enabled: String,
}

/// 回源限速限制详情。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PrefetchOriginLimit {
    /// 站点 ID。
    pub zone_id: Option<String>,
    /// 加速域名。
    pub domain_name: Option<String>,
    /// 回源限速限制的加速区域。 预热时，该加速区域将会受到配置的Bandwidth值限制。取值有： Overseas：全球可用区（不含中国大陆）； MainlandChina：中国大陆可用区。
    pub area: Option<String>,
    /// 回源限速带宽。 预热时回到源站的带宽上限值，取值范围 100 – 100,000，单位 Mbps。
    pub bandwidth: Option<i64>,
    /// 回源限速限制创建的时间。
    pub create_time: Option<String>,
    /// 回源限速限制更新的时间。
    pub update_time: Option<String>,
}

/// 刷新/预热 可用量及配额
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Quota {
    /// 单次批量提交配额上限。
    pub batch: Option<i64>,
    /// 每日提交配额上限。
    pub daily: Option<i64>,
    /// 每日剩余的可提交配额。
    pub daily_available: Option<i64>,
    /// 刷新预热缓存类型，取值有： purge_prefix：按前缀刷新； purge_url：按URL刷新； purge_host：按Hostname刷新； purge_all：刷新全部缓存内容；
    /// purge_cache_tag：按CacheTag刷新； prefetch_url：按URL预热。
    pub r#type: Option<String>,
}

/// 内容管理任务结果
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Task {
    /// 任务 ID。
    pub job_id: Option<String>,
    /// 资源。
    pub target: Option<String>,
    /// 任务类型。
    pub r#type: Option<String>,
    /// 节点缓存清除方法，取值有： invalidate：标记过期，用户请求时触发回源校验，即发送带有 If-None-Match 和 If-Modified-Since 头部的 HTTP
    /// 条件请求。若源站响应 200，则节点会回源拉取新的资源并更新缓存；若源站响应 304，则节点不会更新缓存； delete：直接删除节点缓存，用户请求时触发回源拉取资源。
    pub method: Option<String>,
    /// 状态。取值有： processing：处理中； success：成功； failed：失败； timeout：超时； canceled：已取消。
    pub status: Option<String>,
    /// 任务创建时间。
    pub create_time: Option<String>,
    /// 任务完成时间。
    pub update_time: Option<String>,
    /// 刷新、预热失败类型。取值有： taskFailed：任务失败； quotaExceeded：配额超限； downloadManifestFailed：下载描述文件失败；
    /// accessDenied：访问被拒绝。 originPullFailed：回源失败。
    pub fail_type: Option<String>,
    /// 清除缓存、预热缓存的失败原因描述。
    pub fail_message: Option<String>,
}
