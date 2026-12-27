//! 实时日志相关接口 — 请求 / 响应与相关数据类型。

use bon::Builder;
use serde::{Deserialize, Serialize};

/// CLS 日志集信息。
///
/// 被如下接口引用：DescribeCLSLogsets。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CLSLogsetInfo {
    /// 日志集 ID。示例值：`54079098-61ea-48f9-8270-3b041a5d0150`
    pub logset_id: Option<String>,
    /// 日志集名。示例值：`mylogset`
    pub logset_name: Option<String>,
}

/// CLS 日志主题信息。
///
/// 被如下接口引用：DescribeCLSTopics。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CLSTopicInfo {
    /// 日志主题 ID。示例值：`topic***a1`
    pub topic_id: Option<String>,
    /// 日志主题名。示例值：`MyTopic`
    pub topic_name: Option<String>,
    /// 日志集 ID。示例值：`logset***a1`
    pub logset_id: Option<String>,
}

/// 日志推送目标。
///
/// 被如下接口引用：DescribeCLSPushTargets, SetCLSPushTarget。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AreaCLSTargetInfo {
    /// 日志集所属地区。示例值：`ap-guangzhou`
    #[serde(rename = "CLSRegion")]
    #[builder(into)]
    pub cls_region: Option<String>,
    /// 投递的目标日志主题 ID。示例值：`780ba384-5bc1-4cb1-a0e9-0cf8fafd3ee0`
    #[builder(into)]
    pub topic_id: Option<String>,
    /// 投递的目标日志集 ID。示例值：`54079098-61ea-48f9-8270-3b041a5d0150`
    #[builder(into)]
    pub logset_id: Option<String>,
    /// 日志投递状态。`ON`：启用；`OFF`：停用。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
}

/// 域名推送 CLS 目标。
///
/// 被如下接口引用：DescribeCLSPushTargets。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DomainCLSTargetInfo {
    /// 域名。示例值：`example.com`
    pub domain: Option<String>,
    /// 中国大陆地区的日志推送目标。
    #[serde(rename = "ChineseMainlandCLSTargetInfo")]
    pub chinese_mainland_cls_target_info: Option<AreaCLSTargetInfo>,
    /// 中国大陆以外地区的日志推送目标。
    #[serde(rename = "OutsideChineseMainlandCLSTargetInfo")]
    pub outside_chinese_mainland_cls_target_info: Option<AreaCLSTargetInfo>,
}

/// `CreateCLSLogsetRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/102922>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateCLSLogsetRequest {
    /// 日志集所属的地域，取值有：`ap-guangzhou`、`ap-beijing`、`ap-chengdu`、`ap-chongqing`、`ap-nanjing`、`ap-shanghai`、`ap-singapore`。示例值：`ap-guangzhou`
    #[serde(rename = "CLSRegion")]
    #[builder(into)]
    pub cls_region: String,
}

/// `CreateCLSLogsetResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/102922>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateCLSLogsetResponse {
    /// 日志集 ID。示例值：`54079098-61ea-48f9-8270-3b041a5d0150`
    pub logset_id: Option<String>,
}

/// `CreateCLSTopicRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/102921>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateCLSTopicRequest {
    /// 日志集所属的地域。示例值：`ap-guangzhou`
    #[serde(rename = "CLSRegion")]
    #[builder(into)]
    pub cls_region: String,
    /// 日志主题名。示例值：`mytopic`
    #[builder(into)]
    pub topic_name: String,
    /// 日志集 ID。示例值：`54079098-61ea-48f9-8270-3b041a5d0150`
    #[builder(into)]
    pub logset_id: String,
}

/// `CreateCLSTopicResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/102921>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateCLSTopicResponse {
    /// 日志主题 ID。示例值：`780ba384-5bc1-4cb1-a0e9-0cf8fafd3ee0`
    pub topic_id: Option<String>,
}

/// `DeleteCLSTopicRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/102920>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteCLSTopicRequest {
    /// 日志集所属的地域。示例值：`ap-guangzhou`
    #[serde(rename = "CLSRegion", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cls_region: Option<String>,
    /// 日志主题 ID。示例值：`780ba384-5bc1-4cb1-a0e9-0cf8fafd3ee0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub topic_id: Option<String>,
}

/// `DescribeCLSLogsetsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/102919>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeCLSLogsetsRequest {
    /// 日志集所属的地域。示例值：`ap-guangzhou`
    #[serde(rename = "CLSRegion")]
    #[builder(into)]
    pub cls_region: String,
}

/// `DescribeCLSLogsetsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/102919>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeCLSLogsetsResponse {
    /// 查询到的日志集列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub logsets: Vec<CLSLogsetInfo>,
}

/// `DescribeCLSPushTargetsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/102918>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeCLSPushTargetsRequest {
    /// 点播域名。示例值：`["example.com"]`
    #[builder(into)]
    pub domains: Vec<String>,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}

/// `DescribeCLSPushTargetsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/102918>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeCLSPushTargetsResponse {
    /// 域名推送总数量。示例值：`10`
    pub total_count: Option<u64>,
    /// 域名推送 CLS 目标列表。
    #[serde(
        rename = "DomainCLSTargets",
        default,
        deserialize_with = "tencent_cloud_common::null_to_default"
    )]
    pub domain_cls_targets: Vec<DomainCLSTargetInfo>,
}

/// `DescribeCLSTopicsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/102917>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeCLSTopicsRequest {
    /// 日志集所属的地域。示例值：`ap-guangzhou`
    #[serde(rename = "CLSRegion")]
    #[builder(into)]
    pub cls_region: String,
    /// 日志主题所属日志集 ID。示例值：`54079098-61ea-48f9-8270-3b041a5d0150`
    #[builder(into)]
    pub logset_id: String,
    /// 日志主题 ID 列表。如果不填，表示查询所有的日志主题。示例值：`["780ba384-5bc1-4cb1-a0e9-0cf8fafd3ee0"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub topic_ids: Option<Vec<String>>,
    /// 分页偏移量，默认值：0。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 返回记录条数，默认值：20，最大值：100。示例值：`10`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeCLSTopicsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/102917>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeCLSTopicsResponse {
    /// 日志主题总数量。示例值：`1`
    pub total_count: u64,
    /// 日志主题列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub topics: Vec<CLSTopicInfo>,
}

/// `SetCLSPushTargetRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/102916>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct SetCLSPushTargetRequest {
    /// 域名。示例值：`myplaydomain.com`
    #[builder(into)]
    pub domain: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 要设置的中国大陆地区的日志推送目标。
    #[serde(
        rename = "ChineseMainlandCLSTargetInfo",
        skip_serializing_if = "Option::is_none"
    )]
    #[builder(into)]
    pub chinese_mainland_cls_target_info: Option<AreaCLSTargetInfo>,
    /// 要设置的中国大陆以外地区的日志推送目标。
    #[serde(
        rename = "OutsideChineseMainlandCLSTargetInfo",
        skip_serializing_if = "Option::is_none"
    )]
    #[builder(into)]
    pub outside_chinese_mainland_cls_target_info: Option<AreaCLSTargetInfo>,
}
