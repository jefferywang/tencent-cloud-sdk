//! 边缘推理相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// `CreateInferenceAPITokenRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/134321>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateInferenceAPITokenRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 推理 API Token 的名称，长度限制不超过 30 个字符。
    #[builder(into)]
    pub name: String,
}

/// `CreateInferenceAPITokenResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/134321>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateInferenceAPITokenResponse {
    /// 推理 API Token ID。
    pub token_id: Option<String>,
    /// 推理 API Token 内容。
    pub content: Option<String>,
}

/// `CreateInferenceDomainRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/138824>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateInferenceDomainRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 推理服务ID。
    #[builder(into)]
    pub service_id: String,
    /// 推理服务域名。
    #[builder(into)]
    pub domain: String,
    /// 推理任务请求鉴权开关。 枚举值： Off： 关闭鉴权； On： 开启鉴权。 默认值：On。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub auth_switch: Option<String>,
}

/// `CreateInferenceServiceRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/134320>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateInferenceServiceRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 推理服务的名称。长度限制不超过 30 个字符，仅支持小写字母、数字、连字符，以字母开头，数字或字母结尾，不支持重复。
    #[builder(into)]
    pub name: String,
    /// 模型服务监听端口。 取值范围：\[1024, 9999\]
    #[builder(into)]
    pub listen_port: i64,
    /// 推理服务的容器配置。当前仅支持设置 1 个容器。
    #[builder(into)]
    pub containers: Vec<InferenceContainerConfig>,
    /// 推理服务的资源配置。
    #[builder(into)]
    pub resource_config: InferenceResourceConfig,
    /// 推理服务亲和性配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub affinity_config: Option<InferenceAffinityConfig>,
    /// 推理服务的请求路径列表。最多支持 20 个路径。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub request_paths: Option<Vec<String>>,
    /// 描述信息。长度限制不超过 60 个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub description: Option<String>,
}

/// `CreateInferenceServiceResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/134320>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateInferenceServiceResponse {
    /// 服务 ID。
    pub service_id: Option<String>,
}

/// `DeleteInferenceAPITokenRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/134319>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteInferenceAPITokenRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 推理 API Token 的 ID。
    #[builder(into)]
    pub token_id: String,
}

/// `DescribeInferenceAPITokensRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/134318>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeInferenceAPITokensRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 分页查询偏移量。默认值：0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页查询限制数目。默认值：20，最大值：100。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeInferenceAPITokensResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/134318>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeInferenceAPITokensResponse {
    /// Token 的总数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// Token 列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tokens: Vec<InferenceAPIToken>,
}

/// `DescribeInferenceDomainsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/138823>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeInferenceDomainsRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 推理服务 ID。
    #[builder(into)]
    pub service_id: String,
    /// 排序字段。 枚举值： CreateTime： 域名创建时间； UpdateTime： 域名修改时间。 默认值：CreateTime。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sort_by: Option<String>,
    /// 排序方式。 枚举值： Asc： 升序方式； Desc： 降序方式。 默认值：Desc。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sort_order: Option<String>,
    /// 分页查询偏移量。 默认值：0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页查询限制数目。 默认值：20。 最大值：200。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeInferenceDomainsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/138823>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeInferenceDomainsResponse {
    /// 推理服务域名总数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 推理服务域名列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub domains: Vec<InferenceDomain>,
}

/// `DescribeInferenceHardwareSpecificationsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/134317>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeInferenceHardwareSpecificationsRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
}

/// `DescribeInferenceHardwareSpecificationsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/134317>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeInferenceHardwareSpecificationsResponse {
    /// 硬件规格列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub hardware_specifications: Vec<InferenceHardwareSpecification>,
}

/// `DescribeInferenceServiceDeploymentLogsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/134316>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeInferenceServiceDeploymentLogsRequest {
    /// 站点ID。
    #[builder(into)]
    pub zone_id: String,
    /// 推理服务 ID。
    #[builder(into)]
    pub service_id: String,
    /// 部署记录 ID。
    #[builder(into)]
    pub record_id: String,
    /// 需检索日志的开始时间。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub start_time: Option<String>,
    /// 需检索日志的结束时间。默认查询时间范围（EndTime – StartTime）为最近 7 天。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub end_time: Option<String>,
    /// 排序字段，取值有： timestamp：日志生成时间。 默认值为：timestamp。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sort_by: Option<String>,
    /// 排序方式，取值有： asc：升序方式； desc：降序方式。 默认值为：desc。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sort_order: Option<String>,
    /// 分页偏移量，默认值：0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 返回记录条数，默认值：20，最大值：1000。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeInferenceServiceDeploymentLogsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/134316>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeInferenceServiceDeploymentLogsResponse {
    /// 符合条件的部署日志总数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 部署日志列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub deployment_log_info_set: Vec<InferenceServiceDeploymentLogInfo>,
}

/// `DescribeInferenceServiceDeploymentRecordsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/134315>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeInferenceServiceDeploymentRecordsRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 推理服务 ID。
    #[builder(into)]
    pub service_id: String,
    /// 排序字段，取值有： create-time：部署创建时间。 默认值为：create-time。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sort_by: Option<String>,
    /// 排序方式，取值有： asc：升序方式； desc：降序方式。 默认值为：desc。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sort_order: Option<String>,
    /// 分页偏移量，默认值：0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 返回记录条数，默认值：20，最大值：100。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeInferenceServiceDeploymentRecordsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/134315>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeInferenceServiceDeploymentRecordsResponse {
    /// 部署历史总数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 推理服务部署历史列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub record_set: Vec<InferenceServiceDeploymentRecord>,
}

/// `DescribeInferenceServiceMonitorDataRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/134314>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeInferenceServiceMonitorDataRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 推理服务 ID。最多传入10个推理服务 ID。
    #[builder(into)]
    pub service_ids: Vec<String>,
    /// 指标列表，最多支持 10 个指标。取值有： cpu_usage_average: CPU 平均使用率，单位：%，指标类型：Float； cpu_usage_max: CPU
    /// 最大使用率，单位：%，指标类型：Float； gpu_usage_average: GPU 平均使用率，单位：%，指标类型：Float； gpu_usage_max: GPU
    /// 最大使用率，单位：%，指标类型：Float； instance_num_average: 实例平均数量，单位：个，指标类型：Float； instance_num_max:
    /// 实例最大数量，单位：个，指标类型：Float； gpu_memory_usage_max: 显存最大使用率，单位：%，指标类型：Float； memory_usage_average:
    /// 内存平均使用率，单位：%，指标类型：Float； memory_usage_max: 内存最大使用率，单位：%，指标类型：Float；
    #[builder(into)]
    pub metric_names: Vec<String>,
    /// 开始时间。
    #[builder(into)]
    pub start_time: String,
    /// 结束时间。查询时间范围（ EndTime – StartTime ）需小于等于 30 天。
    #[builder(into)]
    pub end_time: String,
    /// 查询时间粒度，取值有： min: 1分钟，支持1天范围内的查询； 5min: 5分钟，支持7天范围内的查询； hour: 1小时，支持30天范围内的查询； day:
    /// 1天，支持30天范围内的查询； 不填将根据开始时间跟结束时间的间距自动推算粒度，具体为：2小时范围内以 min 粒度查询，2天范围内以 5min 粒度查询，7天范围内以 hour
    /// 粒度查询，超过7天以 day 粒度查询。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub interval: Option<String>,
}

/// `DescribeInferenceServiceMonitorDataResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/134314>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeInferenceServiceMonitorDataResponse {
    /// 查询结果的总条数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 推理服务监控数据。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub inference_service_monitor_records: Vec<InferenceServiceMonitorRecord>,
}

/// `DescribeInferenceServicesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/134313>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeInferenceServicesRequest {
    /// 站点ID。
    #[builder(into)]
    pub zone_id: String,
    /// 过滤条件，上限 20 个，多个条件为且关系，Filters.Values 的上限为 20。详细的过滤条件如下： service-name：按照服务名称进行过滤； service-id：按照服务
    /// ID 过滤； status：按照服务状态过滤。 模糊查询时仅支持过滤字段名为 service-name。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<AdvancedFilter>>,
    /// 分页查询偏移量。默认值：0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页查询限制数目。默认值：20，最大值：200。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 可根据该字段对返回结果进行排序，取值有： create-time：创建时间。 不填写时默认按照 create-time 排序。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub order: Option<String>,
    /// 排序方向，如果是字段值为数字，则根据数字大小排序；如果字段值为文本，则根据 ASCII 码的大小排序。取值有： asc：从小到大排序； desc：从大到小排序。 不填写使用默认值 desc。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub direction: Option<String>,
}

/// `DescribeInferenceServicesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/134313>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeInferenceServicesResponse {
    /// 满足条件的服务总数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 推理服务列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub services: Vec<InferenceService>,
}

/// https 服务端证书配置
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct HostCertInfo {
    /// 服务器证书 ID。
    pub cert_id: Option<String>,
    /// 证书备注名。
    pub alias: Option<String>,
    /// 证书类型，取值有： default：默认证书； upload：用户上传； managed：腾讯云托管。
    pub r#type: Option<String>,
    /// 证书过期时间。
    pub expire_time: Option<String>,
    /// 证书部署时间。
    pub deploy_time: Option<String>,
    /// 签名算法。
    pub sign_algo: Option<String>,
    /// 证书状态，取值有： deployed：已部署； processing：部署中； applying：申请中； failed：申请失败； issued：绑定失败。
    pub status: Option<String>,
}

/// 域名证书配置
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct HostsCertificate {
    /// 域名。
    pub host: Option<String>,
    /// 配置证书的模式，取值有： disable：不配置证书； eofreecert：配置 EdgeOne 免费证书； sslcert：配置 SSL 证书；
    pub mode: Option<String>,
    /// 服务端证书配置。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub host_cert_info: Vec<HostCertInfo>,
}

/// 推理 API Token 信息。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InferenceAPIToken {
    /// 推理 API Token ID。
    pub token_id: Option<String>,
    /// 推理 API Token 名称。
    pub name: Option<String>,
    /// 推理 API Token 内容。
    pub content: Option<String>,
    /// 创建时间，使用 [ISO 日期格式](https://cloud.tencent.com/document/product/266/11732#I)。
    pub create_time: Option<String>,
}

/// 推理服务的亲和配置
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InferenceAffinityConfig {
    /// 推理服务亲和总开关。 枚举值： On： 开启推理服务亲和； Off： 关闭推理服务亲和。
    #[builder(into)]
    pub switch: Option<String>,
    /// 推理服务亲和方式。 枚举值： SessionId： 根据会话 ID 实现亲和。 默认值：SessionId。
    #[builder(into)]
    pub affinity_mode: Option<String>,
    /// 推理服务亲和性配置。当 AffinityMode 为 SessionId 时必填。
    #[builder(into)]
    pub session_id_affinity_config: Option<SessionIdAffinityConfig>,
}

/// 推理服务自动伸缩配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InferenceAutoScalingConfig {
    /// 最小实例数量。当配置了伸缩策略并且策略处于有效期时，将不会生效。
    #[builder(into)]
    pub min_instance_count: Option<i64>,
    /// 伸缩策略列表。最多支持 5 个策略。
    #[builder(into)]
    pub scaling_policies: Option<Vec<InferenceScalingPolicy>>,
}

/// 推理服务的容器配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InferenceContainerConfig {
    /// 镜像类型。取值有： TCR：腾讯云容器镜像服务的镜像。
    #[builder(into)]
    pub image_type: Option<String>,
    /// TCR 镜像仓库信息。当 ImageType 为 TCR 时必填。
    #[builder(into)]
    pub tcr_repository_config: Option<InferenceTCRRepositoryConfig>,
    /// 容器启动时执行的命令，未填写时默认使用镜像的 Entrypoint/CMD。最长支持 1024 字符。
    #[builder(into)]
    pub startup_command: Option<String>,
    /// 容器运行时的环境变量。最多支持 50 个变量。
    #[builder(into)]
    pub environment_variables: Option<Vec<InferenceEnvironmentVariable>>,
    /// 容器健康检查配置。
    #[builder(into)]
    pub health_check_config: Option<InferenceHealthCheckConfig>,
}

/// 推理服务容器配置的修改参数。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InferenceContainerConfigForModify {
    /// 镜像类型。取值有： TCR：腾讯云容器镜像服务的镜像。
    #[builder(into)]
    pub image_type: Option<String>,
    /// TCR 镜像仓库信息。当 ImageType 为 TCR 时必填。
    #[builder(into)]
    pub tcr_repository_config: Option<InferenceTCRRepositoryConfig>,
    /// 容器启动时执行的命令，未填写时默认使用镜像的 Entrypoint/CMD。最长支持 1024 字符。
    #[builder(into)]
    pub startup_command: Option<String>,
    /// 容器运行时的环境变量。最多支持 50 个变量。
    #[builder(into)]
    pub environment_variables: Option<Vec<InferenceEnvironmentVariable>>,
    /// 容器健康检查配置。
    #[builder(into)]
    pub health_check_config: Option<InferenceHealthCheckConfig>,
}

/// 推理服务的域名信息。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InferenceDomain {
    /// 域名名称。
    pub domain: Option<String>,
    /// 域名状态。 枚举值： Online： 已生效； Process： 部署中； Offline： 已停用； Init： 未生效，待激活站点； Forbidden： 域名被禁用。
    pub status: Option<String>,
    /// 推理任务请求鉴权开关。 枚举值： Off： 关闭鉴权； On： 开启鉴权。 默认值：On。
    pub auth_switch: Option<String>,
    /// CNAME 地址。 校验域名 CNAME 配置状态，请参考 CheckCnameStatus 接口。
    pub cname: Option<String>,
    /// 域名需进行归属权验证才能继续提供服务时，该对象会携带对应验证方式所需要的信息。 验证归属权，请参考 VerifyOwnership 接口。
    pub ownership_verification: Option<OwnershipVerification>,
    /// 域名证书信息。 申请免费证书，请参考 ApplyFreeCertificate 接口； 检查免费证书申请结果，请参考 CheckFreeCertificateVerification 接口；
    /// 配置域名证书，请参考 ModifyHostsCertificate 接口。
    pub certificate: Option<HostsCertificate>,
    /// 创建时间。
    pub create_time: Option<String>,
    /// 修改时间。
    pub update_time: Option<String>,
}

/// 推理容器运行时的环境变量。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InferenceEnvironmentVariable {
    /// 变量名。仅允许包含大小写字母、数字、下划线，且必须以字母或下划线开头。长度限制不超过 64 个字符。
    #[builder(into)]
    pub key: Option<String>,
    /// 变量值。支持任意可见字符如字母、数字、符号等。长度限制不超过 2048 个字符。
    #[builder(into)]
    pub value: Option<String>,
}

/// 推理服务硬件配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InferenceHardwareConfig {
    /// 推理服务单个实例分配的 GPU 卡数，当前仅支持整数值，且必须为 HardwareSpecId 对应规格的 AllowedGPUNums 中的可选值。 若不填充，则使用所选
    /// HardwareSpecId 规格对应的默认 GPUNum 值。
    #[builder(into)]
    pub gpu_num: Option<f64>,
    /// 推理服务单个实例分配的 CPU 核数，当前仅支持整数值。 若不填充，则使用所选 HardwareSpecId 规格对应的默认 CPUNum 值。
    #[builder(into)]
    pub cpu_num: Option<f64>,
    /// 推理服务单实例分配的内存大小。 单位：MB 若不填充，则使用所选 HardwareSpecId 对应规格的默认 MemSize 值；若填充，则必须为 1024 的整数倍。
    #[builder(into)]
    pub mem_size: Option<i64>,
    /// 推理服务单实例分配的临时磁盘大小。 单位：MB 若不填充，则使用所选 HardwareSpecId 对应规格的默认 DiskSize 值；若填充，则必须为 1024 的整数倍。
    #[builder(into)]
    pub disk_size: Option<i64>,
}

/// 推理服务资源硬件配置的修改参数。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InferenceHardwareConfigForModify {
    /// 推理服务单实例分配的 CPU 核数，当前仅支持整数值。 若不填充，则不修改。
    #[builder(into)]
    pub cpu_num: Option<f64>,
    /// 推理服务单实例分配的内存大小。 单位：MB 若不填充，则不修改；若填写，则必须为 1024 的整数倍。
    #[builder(into)]
    pub mem_size: Option<i64>,
    /// 推理服务单实例分配的临时磁盘大小。 单位：MB 若不填充，则不修改；若填充，则必须为 1024 的整数倍。
    #[builder(into)]
    pub disk_size: Option<i64>,
}

/// 推理硬件规格信息。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InferenceHardwareSpecification {
    /// 规格唯一标识 ID。
    pub hardware_spec_id: Option<String>,
    /// 规格名称。
    pub name: Option<String>,
    /// 规格默认分配的 GPU 卡数。
    pub gpu_num: Option<f64>,
    /// 规格默认分配的 CPU 核数。
    pub cpu_num: Option<f64>,
    /// 规格默认分配的内存大小。 单位：MB
    pub mem_size: Option<i64>,
    /// 规格默认分配的显存大小。 单位：MB
    pub gpu_mem_size: Option<i64>,
    /// 规格默认分配的磁盘大小。 单位：MB
    pub disk_size: Option<i64>,
    /// 规格当前支持的 GPU 卡数列表。 若不填充或填充空数组，则仅支持规格默认分配的 GPU 卡数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub allowed_gpu_nums: Vec<f64>,
}

/// 边缘推理健康检查配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InferenceHealthCheckConfig {
    /// 启动探针。 若不填充，则不配置启动探针检查。
    #[builder(into)]
    pub startup_probe: Option<InferenceProbe>,
    /// 存活探针。 若不填充，则不配置存活探针检查。
    #[builder(into)]
    pub liveness_probe: Option<InferenceProbe>,
    /// 就绪探针。 若不填充，则不配置就绪探针检查。
    #[builder(into)]
    pub readiness_probe: Option<InferenceProbe>,
}

/// 推理服务人工设置实例配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InferenceManualInstanceConfig {
    /// 固定实例数量。
    #[builder(into)]
    pub fixed_instance_count: Option<i64>,
}

/// 推理探针。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InferenceProbe {
    /// 探针检查类型。 枚举值： HTTPGet： HTTP GET 方式检查； TCPSocket： TCP 套接字方式检查； GRPC： GRPC 方式检查。 默认值：HTTPGet
    #[builder(into)]
    pub probe_type: Option<String>,
    /// HTTP GET 请求检查配置。 入参限制： ProbeType 取值为 HTTPGet 时必填。 探测 HTTP 响应状态码大于等于 200 且小于 400 时判定为健康。
    #[builder(into)]
    pub http_get: Option<InferenceProbeHTTPGetConfig>,
    /// TCP 套接字检查配置。 入参限制： ProbeType 取值为 TCPSocket 时必填。 探测成功建立 TCP 连接即视为健康。
    #[builder(into)]
    pub tcp_socket: Option<InferenceProbeTCPSocketConfig>,
    /// GRPC 检查配置。 入参限制： ProbeType 取值为 GRPC 时必填。 调用 gRPC 健康检查接口，响应的 status 为 SERVING 视为健康。
    #[builder(into)]
    pub grpc: Option<InferenceProbeGRPCConfig>,
    /// 初始延迟时间。 取值范围：\[0, 600\] 单位：秒 默认值：0
    #[builder(into)]
    pub initial_delay_seconds: Option<i64>,
    /// 探测时间间隔。 取值范围：\[1, 120\] 单位：秒 默认值：10
    #[builder(into)]
    pub period_seconds: Option<i64>,
    /// 探测超时时间 取值范围：\[1, 120\] 单位：秒 默认值：1
    #[builder(into)]
    pub timeout_seconds: Option<i64>,
    /// 探测成功阈值。 取值范围：\[1, 120\] 单位：次 默认值：1 启动探针和存活探针取值固定为 1 。
    #[builder(into)]
    pub success_threshold: Option<i64>,
    /// 探测失败阈值。 取值范围：\[1, 120\] 单位：次 默认值：3
    #[builder(into)]
    pub failure_threshold: Option<i64>,
}

/// 推理探针 gRPC 检查配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InferenceProbeGRPCConfig {
    /// 探测端口 默认值：0 若不填充或填充 0 时，则跟随服务 ListenPort ；若填充，端口有效取值范围： \[1024, 9999\] 。
    #[builder(into)]
    pub port: Option<i64>,
    /// 探测服务名称。 入参限制：最大长度为 256 个字符。 如果未填充，则使用 gRPC 定义的默认行为。
    #[builder(into)]
    pub service: Option<String>,
}

/// 推理探针 HTTP GET 请求配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InferenceProbeHTTPGetConfig {
    /// HTTP 探测路径。 参数格式：必须以 / 开头，最大长度 256 个字符。 默认值： /health
    #[builder(into)]
    pub path: Option<String>,
    /// HTTP 探测端口。 若不填充或填充 0 时，则跟随服务 ListenPort ；若填充，端口有效取值范围： \[1024, 9999\] 。
    #[builder(into)]
    pub port: Option<i64>,
}

/// 推理探针 TCP 套接字检查配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InferenceProbeTCPSocketConfig {
    /// TCP 套接字探测端口。 默认值：0 若不填充或填充 0 时，则跟随服务 ListenPort ；若填充，端口有效取值范围： \[1024, 9999\] 。
    #[builder(into)]
    pub port: Option<i64>,
}

/// 推理服务的资源配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InferenceResourceConfig {
    /// 扩容缩容的方式。取值有： Auto：根据请求量自动调整实例数量； Manual：人工设置固定的实例数量。
    #[builder(into)]
    pub scaling_mode: Option<String>,
    /// 硬件规格唯一标识 ID，可通过 DescribeInferenceHardwareSpecifications 接口获取当前站点支持的硬件规格。 系统默认按照所选 HardwareSpecId
    /// 对应的硬件规格配置推理服务所需资源；如需调整，可通过 HardwareConfig 自定义硬件资源配置。
    #[builder(into)]
    pub hardware_spec_id: Option<String>,
    /// 推理服务硬件配置。 作为入参时，若未填充则按照所选 HardwareSpecId 规格的默认值配置硬件资源；若填充则优先按照填写值进行配置。
    #[builder(into)]
    pub hardware_config: Option<InferenceHardwareConfig>,
    /// 推理服务自动伸缩配置。当 ScalingMode 为 Auto 时必填。
    #[builder(into)]
    pub auto_scaling_config: Option<InferenceAutoScalingConfig>,
    /// 推理服务人工设置实例配置。当 ScalingMode 为 Manual 时必填。
    #[builder(into)]
    pub manual_instance_config: Option<InferenceManualInstanceConfig>,
    /// 单实例的并发数。默认值为 1。
    #[builder(into)]
    pub concurrency: Option<i64>,
}

/// 推理服务资源配置的修改参数。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InferenceResourceConfigForModify {
    /// 扩容缩容的方式。取值有： Auto：根据请求量自动调整实例数量； Manual：人工设置固定的实例数量。
    #[builder(into)]
    pub scaling_mode: Option<String>,
    /// 推理服务自动伸缩配置。当 ScalingMode 为 Auto 时必填。
    #[builder(into)]
    pub auto_scaling_config: Option<InferenceAutoScalingConfig>,
    /// 推理服务人工设置实例配置。当 ScalingMode 为 Manual 时必填。
    #[builder(into)]
    pub manual_instance_config: Option<InferenceManualInstanceConfig>,
    /// 单实例的并发数。默认值为 1。
    #[builder(into)]
    pub concurrency: Option<i64>,
    /// 推理服务的硬件资源配置。
    #[builder(into)]
    pub hardware_config: Option<InferenceHardwareConfigForModify>,
}

/// 边缘推理弹性伸缩策略。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InferenceScalingPolicy {
    /// 策略名称。长度限制为 1~30 个字符。同一服务内策略名称需唯一。
    #[builder(into)]
    pub policy_name: Option<String>,
    /// 策略类型，创建后不可修改。取值： ScheduledScaling：定时伸缩。
    #[builder(into)]
    pub policy_type: Option<String>,
    /// 定时伸缩配置。当 PolicyType 取值为 ScheduledScaling 时，该字段必填。
    #[builder(into)]
    pub scheduled_scaling_policy: Option<InferenceScheduledScalingPolicy>,
}

/// 边缘推理定时伸缩动作配置，用于描述一条具体的定时伸缩动作。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InferenceScheduledScalingAction {
    /// Cron 表达式，用于描述定时伸缩动作的触发时间。采用 5 字段标准 Cron 格式：分钟 小时 日期 月份 星期。不支持秒字段和年份字段。
    #[builder(into)]
    pub cron_expression: Option<String>,
    /// 命中该定时伸缩动作后，推理服务需要调整到的最小实例数。若同一评估窗口内多个定时伸缩动作同时命中，则使用其中最大的 MinInstanceCount。
    #[builder(into)]
    pub min_instance_count: Option<i64>,
}

/// 边缘推理定时伸缩有效期范围配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InferenceScheduledScalingEffectiveRange {
    /// 有效期类型。取值有： LongTerm：长期有效； Custom：自定义起止日期。
    #[builder(into)]
    pub effective_type: Option<String>,
    /// 有效期起始日期。当 EffectiveType 为 Custom 时必填；当 EffectiveType 为 LongTerm 时不传该字段。
    #[builder(into)]
    pub start_date: Option<String>,
    /// 有效期终止日期。当 EffectiveType 为 Custom 时必填，且不得早于 StartDate；当 EffectiveType 为 LongTerm 时不传该字段。
    #[builder(into)]
    pub end_date: Option<String>,
}

/// 边缘推理定时伸缩策略配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InferenceScheduledScalingPolicy {
    /// 定时伸缩动作列表。至少填写 1 个，最多支持 10 个。
    #[builder(into)]
    pub scheduled_actions: Option<Vec<InferenceScheduledScalingAction>>,
    /// 有效期范围，用于描述该定时伸缩策略长期有效或仅在指定日期范围内有效。
    #[builder(into)]
    pub effective_range: Option<InferenceScheduledScalingEffectiveRange>,
    /// 时区，使用 [IANA 时区](https://www.iana.org/time-zones) 标识 ScheduledActions 中的触发时间，例如
    /// UTC、Asia/Shanghai、America/New_York、Europe/London、Asia/Kolkata。不传时默认使用 UTC。
    #[builder(into)]
    pub time_zone: Option<String>,
}

/// 推理服务信息。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InferenceService {
    /// 推理服务 ID。
    pub service_id: Option<String>,
    /// 推理服务的名称。
    pub name: Option<String>,
    /// 描述信息。
    pub description: Option<String>,
    /// 模型服务监听端口。 取值范围：\[1024, 9999\]
    pub listen_port: Option<i64>,
    /// 推理服务的请求路径列表。最多支持 20 个路径。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub request_paths: Vec<String>,
    /// 推理服务的容器配置。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub containers: Vec<InferenceContainerConfig>,
    /// 推理服务的资源配置。
    pub resource_config: Option<InferenceResourceConfig>,
    /// 推理服务亲和性配置。
    pub affinity_config: Option<InferenceAffinityConfig>,
    /// 推理服务状态，包含以下几种状态： Deploying：部署中； Running：运行中； Stopping：停止中； Stopped：已停止； Exception：异常；
    /// Banned：被封禁。
    pub status: Option<String>,
    /// 伸缩状态。取值有： Normal：稳定运行，无进行中的伸缩操作； ScalingOut：扩容中； ScalingIn：缩容中。
    pub scaling_status: Option<String>,
    /// 当前运行中的实例数量。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub current_instance_count: i64,
    /// 推理访问地址，可通过链接访问底层模型进行推理。
    pub inference_url: Option<String>,
    /// 创建时间，使用 ISO 日期格式 。
    pub create_time: Option<String>,
    /// 最后修改时间，使用 ISO 日期格式 。
    pub update_time: Option<String>,
}

/// 推理服务单次部署配置。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InferenceServiceConfig {
    /// 模型服务需要监听的端口。
    pub listen_port: Option<i64>,
    /// 推理服务的请求路径列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub request_paths: Vec<String>,
    /// 推理服务的容器配置。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub containers: Vec<InferenceContainerConfig>,
    /// 推理服务的资源配置。
    pub resource_config: Option<InferenceResourceConfig>,
    /// 推理服务亲和性配置。
    pub affinity_config: Option<InferenceAffinityConfig>,
}

/// 推理服务部署日志信息。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InferenceServiceDeploymentLogInfo {
    /// 日志消息内容。
    pub log_message: Option<String>,
    /// 日志产生时间。
    pub timestamp: Option<String>,
}

/// 推理服务部署历史记录。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InferenceServiceDeploymentRecord {
    /// 部署记录 ID。
    pub record_id: Option<String>,
    /// 部署操作类型，取值： create：创建； update：更新； resume：启用； stop：停用。
    pub operation: Option<String>,
    /// 部署状态，取值： processing：部署中； succeeded：部署成功； failed：部署失败。
    pub status: Option<String>,
    /// 部署时长，单位：秒。
    pub duration: Option<i64>,
    /// 本次推理服务部署的配置。
    pub inference_service_config: Option<InferenceServiceConfig>,
    /// 部署发起时间，使用 [ISO 日期格式](https://cloud.tencent.com/document/product/266/11732#I)。
    pub create_time: Option<String>,
    /// 该部署配置是否是当前生效配置，取值： active：当前生效配置； inactive：历史版本或异常版本配置。
    pub active_status: Option<String>,
}

/// 推理服务监控数据项。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InferenceServiceMonitorItem {
    /// 监控数据对应时间点。
    pub timestamp: Option<String>,
    /// 具体数值。
    pub value: Option<f64>,
}

/// 推理服务监控数据记录。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InferenceServiceMonitorRecord {
    /// 推理服务 ID。
    pub service_id: Option<String>,
    /// 指标名称。
    pub metric_name: Option<String>,
    /// 详细推理服务监控数据。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub inference_service_monitor_items: Vec<InferenceServiceMonitorItem>,
}

/// 推理的 TCR 镜像仓库配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InferenceTCRRepositoryConfig {
    /// TCR 服务类型。取值有： Personal：个人版； Enterprise：企业版。
    #[builder(into)]
    pub tcr_type: Option<String>,
    /// 镜像地址。
    #[builder(into)]
    pub image: Option<String>,
    /// 镜像仓库实例 ID。当 TCRType = Enterprise 时必填。
    #[builder(into)]
    pub registry_id: Option<String>,
    /// 地域名称。
    #[builder(into)]
    pub region_name: Option<String>,
}

/// `ModifyInferenceServiceRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/134312>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyInferenceServiceRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 推理服务 ID。
    #[builder(into)]
    pub service_id: String,
    /// 模型服务监听端口。 取值范围：\[1024, 9999\]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub listen_port: Option<i64>,
    /// 推理服务的请求路径列表。最多支持 20 个路径。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub request_paths: Option<Vec<String>>,
    /// 推理服务的容器配置。当前仅支持设置 1 个容器。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub containers: Option<Vec<InferenceContainerConfigForModify>>,
    /// 推理服务的资源配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub resource_config: Option<InferenceResourceConfigForModify>,
    /// 推理服务亲和性配置
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub affinity_config: Option<InferenceAffinityConfig>,
    /// 描述信息。长度限制不超过 60 个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub description: Option<String>,
}

/// `OperateInferenceDomainRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/138822>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct OperateInferenceDomainRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 推理服务 ID。
    #[builder(into)]
    pub service_id: String,
    /// 推理服务域名。
    #[builder(into)]
    pub domain: String,
    /// 操作类型。 枚举值： Resume： 启用域名； Stop： 停用域名； Delete： 删除域名。
    #[builder(into)]
    pub operation: String,
}

/// `OperateInferenceServiceRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/134311>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct OperateInferenceServiceRequest {
    /// 站点ID。
    #[builder(into)]
    pub zone_id: String,
    /// 推理服务 ID。
    #[builder(into)]
    pub service_id: String,
    /// 操作类型，包含以下几种： Stop：停止； Resume：启动； Delete：删除。
    #[builder(into)]
    pub operation: String,
}

/// 基于会话ID的亲和配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SessionIdAffinityConfig {
    /// 会话 ID 参数的传递位置。不填写时默认为 Header。 枚举值： Header： 在请求头中传递参数。 默认值：Header。
    #[builder(into)]
    pub source: Option<String>,
    /// 传递会话 ID 的请求头名称。当 Source 为 Header 时必填。 不填写时默认为 EO-Infer-Session-Id。 入参限制：长度为 1-64
    /// 个字符，仅支持字母、数字、中划线。 默认值：EO-Infer-Session-Id。
    #[builder(into)]
    pub header_name: Option<String>,
}
