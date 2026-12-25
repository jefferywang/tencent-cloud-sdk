//! 弹性容器实例相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use secrecy::SecretString;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// cloudrun安全特性能力
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Capabilities {
    /// 启用安全能力项列表
    #[builder(into, name = adds)]
    pub add: Option<Vec<String>>,
    /// 禁用安全能力向列表
    #[builder(into)]
    pub drop: Option<Vec<String>>,
}

/// EKS Instance CBS volume
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CbsVolume {
    /// 腾讯云cbs盘Id
    #[builder(into)]
    pub cbs_disk_id: Option<String>,
    /// cbs volume 数据卷名称
    #[builder(into)]
    pub name: Option<String>,
}

/// EKS Instance Container容器
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Container {
    /// 镜像
    #[builder(into)]
    pub image: Option<String>,
    /// 容器名
    #[builder(into)]
    pub name: Option<String>,
    /// 容器启动参数
    #[builder(into)]
    pub args: Option<Vec<String>>,
    /// 容器启动命令
    #[builder(into)]
    pub commands: Option<Vec<String>>,
    /// CPU，制改容器最多可使用的核数，该值不可超过容器实例的总核数。单位：核。
    #[builder(into)]
    pub cpu: Option<f64>,
    /// 当前状态
    #[builder(into)]
    pub current_state: Option<ContainerState>,
    /// 容器内操作系统的环境变量
    #[builder(into)]
    pub environment_vars: Option<Vec<EnvironmentVariable>>,
    /// Gpu限制
    #[builder(into)]
    pub gpu_limit: Option<u64>,
    /// 存活探针
    #[builder(into)]
    pub liveness_probe: Option<LivenessOrReadinessProbe>,
    /// 内存，限制该容器最多可使用的内存值，该值不可超过容器实例的总内存值。单位：GiB
    #[builder(into)]
    pub memory: Option<f64>,
    /// 就绪探针
    #[builder(into)]
    pub readiness_probe: Option<LivenessOrReadinessProbe>,
    /// 重启次数
    #[builder(into)]
    pub restart_count: Option<u64>,
    /// 容器的安全上下文
    #[builder(into)]
    pub security_context: Option<SecurityContext>,
    /// 数据卷挂载信息
    #[builder(into)]
    pub volume_mounts: Option<Vec<VolumeMount>>,
    /// 容器工作目录
    #[builder(into)]
    pub working_dir: Option<String>,
}

/// 容器状态
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ContainerState {
    /// 容器运行退出码
    #[builder(into)]
    pub exit_code: Option<i64>,
    /// 容器运行结束时间
    #[builder(into)]
    pub finish_time: Option<String>,
    /// 容器状态信息
    #[builder(into)]
    pub message: Option<String>,
    /// 容器状态 Reason
    #[builder(into)]
    pub reason: Option<String>,
    /// 容器重启次数
    #[builder(into)]
    pub restart_count: Option<i64>,
    /// 容器运行开始时间
    #[builder(into)]
    pub start_time: Option<String>,
    /// 容器状态：created, running, exited, unknown
    #[builder(into)]
    pub state: Option<String>,
}

/// `CreateEKSContainerInstancesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/61665>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateEKSContainerInstancesRequest {
    /// 容器组
    #[builder(into)]
    pub containers: Vec<Container>,
    /// EKS Container Instance容器实例名称
    #[builder(into)]
    pub eks_ci_name: String,
    /// 指定新创建实例所属于的安全组Id
    #[builder(into)]
    pub security_group_ids: Vec<String>,
    /// 实例所属子网Id
    #[builder(into)]
    pub subnet_id: String,
    /// 实例所属VPC的Id
    #[builder(into)]
    pub vpc_id: String,
    /// 内存，单位：GiB。可参考[资源规格](https://cloud.tencent.com/document/product/457/39808)文档
    #[builder(into)]
    pub memory: f64,
    /// CPU，单位：核。可参考[资源规格](https://cloud.tencent.com/document/product/457/39808)文档
    #[builder(into)]
    pub cpu: f64,
    /// 实例重启策略： Always(总是重启)、Never(从不重启)、OnFailure(失败时重启)，默认：Always。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub restart_policy: Option<String>,
    /// 镜像仓库凭证数组
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub image_registry_credentials: Option<Vec<ImageRegistryCredential>>,
    /// 数据卷，包含NfsVolume数组和CbsVolume数组
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub eks_ci_volume: Option<EksCiVolume>,
    /// 实例副本数，默认为1
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub replicas: Option<i64>,
    /// Init 容器
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub init_containers: Option<Vec<Container>>,
    /// 自定义DNS配置
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dns_config: Option<DNSConfig>,
    /// 用来绑定容器实例的已有EIP的列表。如传值，需要保证数值和Replicas相等。 另外此参数和AutoCreateEipAttribute互斥。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub existed_eip_ids: Option<Vec<String>>,
    /// 自动创建EIP的可选参数。若传此参数，则会自动创建EIP。 另外此参数和ExistedEipIds互斥
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub auto_create_eip_attribute: Option<EipAttribute>,
    /// 是否为容器实例自动创建EIP，默认为false。若传true，则此参数和ExistedEipIds互斥
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub auto_create_eip: Option<bool>,
    /// Pod 所需的 CPU 资源型号，如果不填写则默认不强制指定 CPU 类型。目前支持型号如下： intel amd – 支持优先级顺序写法，如 “amd,intel” 表示优先创建 amd
    /// 资源 Pod，如果所选地域可用区 amd 资源不足，则会创建 intel 资源 Pod。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cpu_type: Option<String>,
    /// 容器实例所需的 GPU 资源型号，目前支持型号如下： 1/4\*V100 1/2\*V100 V100 1/4\*T4 1/2\*T4 T4
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub gpu_type: Option<String>,
    /// Pod 所需的 GPU 数量，如填写，请确保为支持的规格。默认单位为卡，无需再次注明。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub gpu_count: Option<u64>,
    /// 为容器实例关联 CAM 角色，value 填写 CAM 角色名称，容器实例可获取该 CAM 角色包含的权限策略，方便 容器实例 内的程序进行如购买资源、读写存储等云资源操作。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cam_role_name: Option<String>,
}

/// `CreateEKSContainerInstancesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/61665>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateEKSContainerInstancesResponse {
    /// EKS Container Instance Id集合，格式为eksci-xxx，是容器实例的唯一标识。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub eks_ci_ids: Vec<String>,
}

/// `CreateImageCacheRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/70861>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateImageCacheRequest {
    /// 用于制作镜像缓存的容器镜像列表
    #[builder(into)]
    pub images: Vec<String>,
    /// 实例所属子网 ID
    #[builder(into)]
    pub subnet_id: String,
    /// 实例所属 VPC ID
    #[builder(into)]
    pub vpc_id: String,
    /// 镜像缓存名称
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub image_cache_name: Option<String>,
    /// 安全组 ID
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub security_group_ids: Option<Vec<String>>,
    /// 镜像仓库凭证数组
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub image_registry_credentials: Option<Vec<ImageRegistryCredential>>,
    /// 用来绑定容器实例的已有EIP
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub existed_eip_id: Option<String>,
    /// 是否为容器实例自动创建EIP，默认为false。若传true，则此参数和ExistedEipIds互斥
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub auto_create_eip: Option<bool>,
    /// 自动创建EIP的可选参数。若传此参数，则会自动创建EIP。 另外此参数和ExistedEipIds互斥
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub auto_create_eip_attribute: Option<EipAttribute>,
    /// 镜像缓存的大小。默认为20 GiB。取值范围参考[云硬盘类型](https://cloud.tencent.com/document/product/362/2353)中的高性能云盘类型的大小限制。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub image_cache_size: Option<u64>,
    /// 镜像缓存保留时间天数，过期将会自动清理，默认为0，永不过期。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub retention_days: Option<u64>,
    /// 指定拉取镜像仓库的镜像时不校验证书。如\["harbor.example.com"\]。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub registry_skip_verify_list: Option<Vec<String>>,
    /// 指定拉取镜像仓库的镜像时使用 HTTP 协议。如\["harbor.example.com"\]。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub registry_http_end_point_list: Option<Vec<String>>,
    /// 自定义制作镜像缓存过程中容器实例的宿主机上的 DNS。如： "nameserver 4.4.4.4\nnameserver 8.8.8.8"
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub resolve_config: Option<String>,
    /// 腾讯云标签
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tags: Option<Vec<Tag>>,
}

/// `CreateImageCacheResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/70861>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateImageCacheResponse {
    /// 镜像缓存Id
    pub image_cache_id: Option<String>,
}

/// 自定义DNS配置
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DNSConfig {
    /// DNS 服务器IP地址列表
    #[builder(into)]
    pub nameservers: Option<Vec<String>>,
    /// 对象选项列表，每个对象由name和value（可选）构成
    #[builder(into)]
    pub options: Option<Vec<DNSConfigOption>>,
    /// DNS搜索域列表
    #[builder(into)]
    pub searches: Option<Vec<String>>,
}

/// DNS配置选项
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DNSConfigOption {
    /// 配置项名称
    #[builder(into)]
    pub name: Option<String>,
    /// 项值
    #[builder(into)]
    pub value: Option<String>,
}

/// `DeleteEKSContainerInstancesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/61664>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteEKSContainerInstancesRequest {
    /// 需要删除的EksCi的Id。 最大数量不超过20
    #[builder(into)]
    pub eks_ci_ids: Vec<String>,
    /// 是否释放为EksCi自动创建的Eip
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub release_auto_created_eip: Option<bool>,
}

/// `DeleteImageCachesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/70860>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteImageCachesRequest {
    /// 镜像缓存ID数组
    #[builder(into)]
    pub image_cache_ids: Vec<String>,
}

/// `DescribeEKSContainerInstanceEventRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/61663>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeEKSContainerInstanceEventRequest {
    /// 容器实例id
    #[builder(into)]
    pub eks_ci_id: String,
    /// 最大事件数量。默认为50，最大取值100。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeEKSContainerInstanceEventResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/61663>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeEKSContainerInstanceEventResponse {
    /// 事件集合
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub events: Vec<Event>,
    /// 容器实例id
    pub eks_ci_id: Option<String>,
}

/// `DescribeEKSContainerInstanceRegionsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/61419>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeEKSContainerInstanceRegionsRequest {}

/// `DescribeEKSContainerInstanceRegionsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/61419>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeEKSContainerInstanceRegionsResponse {
    /// EKS Container Instance支持的地域信息
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub regions: Vec<EksCiRegionInfo>,
    /// 总数
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
}

/// `DescribeEKSContainerInstancesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/61662>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeEKSContainerInstancesRequest {
    /// 限定此次返回资源的数量。如果不设定，默认返回20，最大不能超过100
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 偏移量,默认0
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 过滤条件，可条件： (1)实例名称 KeyName: eks-ci-name 类型：String (2)实例状态 KeyName: status 类型：String
    /// 可选值："Pending", "Running", "Succeeded", "Failed" (3)内网ip KeyName: private-ip 类型：String (4)EIP地址
    /// KeyName: eip-address 类型：String (5)VpcId KeyName: vpc-id 类型：String
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
    /// 容器实例 ID 数组
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub eks_ci_ids: Option<Vec<String>>,
}

/// `DescribeEKSContainerInstancesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/61662>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeEKSContainerInstancesResponse {
    /// 容器组总数
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 容器组列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub eks_cis: Vec<EksCi>,
}

/// `DescribeEksContainerInstanceLogRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/61661>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeEksContainerInstanceLogRequest {
    /// Eks Container Instance Id，即容器实例Id
    #[builder(into)]
    pub eks_ci_id: String,
    /// 容器名称，单容器的实例可选填。如果为多容器实例，请指定容器名称。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub container_name: Option<String>,
    /// 返回最新日志行数，默认500，最大2000。日志内容最大返回 1M 数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tail: Option<u64>,
    /// UTC时间，RFC3339标准
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub start_time: Option<String>,
    /// 是否是查上一个容器（如果容器退出重启了）
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub previous: Option<bool>,
    /// 查询最近多少秒内的日志
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub since_seconds: Option<u64>,
    /// 日志总大小限制
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit_bytes: Option<u64>,
}

/// `DescribeEksContainerInstanceLogResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/61661>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeEksContainerInstanceLogResponse {
    /// 容器名称
    pub container_name: Option<String>,
    /// 日志内容
    pub log_content: Option<String>,
}

/// `DescribeImageCachesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/70859>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeImageCachesRequest {
    /// 镜像缓存Id数组
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub image_cache_ids: Option<Vec<String>>,
    /// 镜像缓存名称数组
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub image_cache_names: Option<Vec<String>>,
    /// 限定此次返回资源的数量。如果不设定，默认返回20，最大不能超过50
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 偏移量,默认0
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 过滤条件，可选条件： (1)实例名称 KeyName: image-cache-name 类型：String
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
}

/// `DescribeImageCachesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/70859>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeImageCachesResponse {
    /// 镜像缓存总数
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 镜像缓存信息列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub image_caches: Vec<ImageCache>,
}

/// 用以帮助用户自动创建EIP的配置
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct EipAttribute {
    /// 容器实例删除后，EIP是否释放。 Never表示不释放，其他任意值（包括空字符串）表示释放。
    #[builder(into)]
    pub delete_policy: Option<String>,
    /// EIP线路类型。默认值：BGP。 已开通静态单线IP白名单的用户，可选值： CMCC：中国移动 CTCC：中国电信 CUCC：中国联通 注意：仅部分地域支持静态单线IP。
    #[builder(into)]
    pub internet_service_provider: Option<String>,
    /// EIP出带宽上限，单位：Mbps。
    #[builder(into)]
    pub internet_max_bandwidth_out: Option<u64>,
}

/// EksContainerInstance实例类型
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct EksCi {
    /// 自动为用户创建的EipId
    pub auto_created_eip_id: Option<String>,
    /// 为容器实例关联 CAM 角色，value 填写 CAM 角色名称，容器实例可获取该 CAM 角色包含的权限策略，方便 容器实例 内的程序进行如购买资源、读写存储等云资源操作。
    pub cam_role_name: Option<String>,
    /// 容器列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub containers: Vec<Container>,
    /// CPU大小
    pub cpu: Option<f64>,
    /// CPU类型
    pub cpu_type: Option<String>,
    /// 接到请求后的系统创建时间。
    pub creation_time: Option<String>,
    /// 容器实例绑定的Eip地址，注意可能为空
    pub eip_address: Option<String>,
    /// EKS Container Instance Id
    pub eks_ci_id: Option<String>,
    /// EKS Container Instance Name
    pub eks_ci_name: Option<String>,
    /// 数据卷信息
    pub eks_ci_volume: Option<EksCiVolume>,
    /// GPU卡数量
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub gpu_count: u64,
    /// GPU类型。如无使用GPU则不返回
    pub gpu_type: Option<String>,
    /// 初始化容器列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub init_containers: Vec<Container>,
    /// 内存大小
    pub memory: Option<f64>,
    /// 容器状态是否持久化
    pub persist_status: Option<bool>,
    /// 内网ip地址
    pub private_ip: Option<String>,
    /// 容器组的重启策略
    pub restart_policy: Option<String>,
    /// 容器组运行的安全上下文
    pub security_context: Option<SecurityContext>,
    /// 安全组ID
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub security_group_ids: Vec<String>,
    /// 返回容器组创建状态：Pending，Running，Succeeded，Failed。其中： Failed （运行失败）指的容器组退出，RestartPolilcy为Never，
    /// 有容器exitCode非0； Succeeded（运行成功）指的是容器组退出了，RestartPolicy为Never或onFailure，所有容器exitCode都为0；
    /// Failed和Succeeded这两种状态都会停止运行，停止计费。 Pending是创建中，Running是 运行中。
    pub status: Option<String>,
    /// 实例所属子网Id
    pub subnet_id: Option<String>,
    /// 容器全部成功退出后的时间
    pub succeeded_time: Option<String>,
    /// 实例所属VPC的Id
    pub vpc_id: Option<String>,
}

/// EksCi地域信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct EksCiRegionInfo {
    /// 地域别名，形如gz
    pub alias: Option<String>,
    /// 地域名，形如ap-guangzhou
    pub region_name: Option<String>,
    /// 地域ID
    pub region_id: Option<u64>,
}

/// EKS Instance Volume, 可选包括CbsVolume和NfsVolume
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct EksCiVolume {
    /// Cbs Volume
    #[builder(into)]
    pub cbs_volumes: Option<Vec<CbsVolume>>,
    /// Nfs Volume
    #[builder(into)]
    pub nfs_volumes: Option<Vec<NfsVolume>>,
}

/// EnvironmentVariable
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct EnvironmentVariable {
    /// key
    #[builder(into)]
    pub name: Option<String>,
    /// val
    #[builder(into)]
    pub value: Option<String>,
}

/// 服务事件
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Event {
    /// pod名称
    pub pod_name: Option<String>,
    /// 事件原因内容
    pub reason: Option<String>,
    /// 事件类型
    pub r#type: Option<String>,
    /// 事件出现次数
    pub count: Option<i64>,
    /// 事件第一次出现时间
    pub first_timestamp: Option<String>,
    /// 事件最后一次出现时间
    pub last_timestamp: Option<String>,
    /// 事件内容
    pub message: Option<String>,
}

/// 探针在容器内执行检测命令参数类型
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Exec {
    /// 容器内检测的命令
    #[builder(into)]
    pub commands: Option<Vec<String>>,
}

/// `GetMostSuitableImageCacheRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/70858>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct GetMostSuitableImageCacheRequest {
    /// 容器镜像列表
    #[builder(into)]
    pub images: Vec<String>,
    /// 容器镜像制作snapshotter
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub snapshotter: Option<String>,
}

/// `GetMostSuitableImageCacheResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/70858>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct GetMostSuitableImageCacheResponse {
    /// 是否有匹配的镜像缓存
    pub found: Option<bool>,
    /// 匹配的镜像缓存
    pub image_cache: Option<ImageCache>,
}

/// Probe中的HttpGet
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct HttpGet {
    /// HttpGet检测的路径
    #[builder(into)]
    pub path: Option<String>,
    /// HttpGet检测的端口号
    #[builder(into)]
    pub port: Option<i64>,
    /// HTTP or HTTPS
    #[builder(into)]
    pub scheme: Option<String>,
}

/// 镜像缓存的信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ImageCache {
    /// 镜像缓存Id
    pub image_cache_id: Option<String>,
    /// 镜像缓存名称
    pub image_cache_name: Option<String>,
    /// 镜像缓存大小。单位：GiB
    pub image_cache_size: Option<u64>,
    /// 镜像缓存包含的镜像列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub images: Vec<String>,
    /// 创建时间
    pub creation_time: Option<String>,
    /// 到期时间
    pub expire_date_time: Option<String>,
    /// 镜像缓存事件信息
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub events: Vec<ImageCacheEvent>,
    /// 最新一次匹配到镜像缓存的时间
    pub last_matched_time: Option<String>,
    /// 镜像缓存对应的快照Id
    pub snapshot_id: Option<String>,
    /// 镜像缓存状态，可能取值： Pending：创建中 Ready：创建完成 Failed：创建失败 Updating：更新中 UpdateFailed：更新失败
    /// 只有状态为Ready时，才能正常使用镜像缓存
    pub status: Option<String>,
    /// 镜像缓存保留时间天数，过期将会自动清理，默认为0，永不过期。
    pub retention_days: Option<u64>,
    /// 镜像拉取凭证
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub image_registry_credentials: Vec<ImageRegistryCredential>,
    /// 腾讯云标签
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tags: Vec<Tag>,
    /// 镜像缓存类型
    pub image_cache_type: Option<String>,
    /// 镜像缓存所属snapshotter类型
    pub snapshotter: Option<String>,
}

/// 镜像缓存的事件
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ImageCacheEvent {
    /// 镜像缓存Id
    pub image_cache_id: Option<String>,
    /// 事件类型, Normal或者Warning
    pub r#type: Option<String>,
    /// 事件原因简述
    pub reason: Option<String>,
    /// 事件原因详述
    pub message: Option<String>,
    /// 事件第一次出现时间
    pub first_timestamp: Option<String>,
    /// 事件最后一次出现时间
    pub last_timestamp: Option<String>,
}

/// 从镜像仓库拉取镜像的凭据
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ImageRegistryCredential {
    /// 镜像仓库地址
    #[builder(into)]
    pub server: Option<String>,
    /// 用户名
    #[builder(into)]
    pub username: Option<String>,
    /// 密码。敏感字段，受 [`SecretString`] 保护。
    #[serde(serialize_with = "tencent_cloud_common::serialize_option_secret")]
    #[builder(into)]
    pub password: Option<SecretString>,
    /// ImageRegistryCredential的名字
    #[builder(into)]
    pub name: Option<String>,
}

/// 健康探针
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct LivenessOrReadinessProbe {
    /// 探针参数
    #[builder(into)]
    pub probe: Option<Probe>,
    /// 容器内检测命令参数
    #[builder(into)]
    pub exec: Option<Exec>,
    /// HttpGet检测参数
    #[builder(into)]
    pub http_get: Option<HttpGet>,
    /// TcpSocket检测的端口参数
    #[builder(into)]
    pub tcp_socket: Option<TcpSocket>,
}

/// EKS Instance Nfs Volume
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct NfsVolume {
    /// nfs volume 数据卷名称
    #[builder(into)]
    pub name: Option<String>,
    /// NFS 数据卷路径
    #[builder(into)]
    pub path: Option<String>,
    /// NFS 服务器地址
    #[builder(into)]
    pub server: Option<String>,
    /// 默认为 False
    #[builder(into)]
    pub read_only: Option<bool>,
}

/// 健康检查探测参数
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Probe {
    /// Minimum consecutive failures for the probe to be considered failed after having
    /// succeeded.Defaults to 3. Minimum value is 1.
    #[builder(into)]
    pub failure_threshold: Option<i64>,
    /// Number of seconds after the container has started before liveness probes are initiated.
    #[builder(into)]
    pub initial_delay_seconds: Option<i64>,
    /// How often (in seconds) to perform the probe. Default to 10 seconds. Minimum value is 1.
    #[builder(into)]
    pub period_seconds: Option<i64>,
    /// Minimum consecutive successes for the probe to be considered successful after having
    /// failed.Defaults to 1. Must be 1 for liveness. Minimum value is 1.
    #[builder(into)]
    pub success_threshold: Option<i64>,
    /// Number of seconds after which the probe times out. Defaults to 1 second. Minimum value is 1.
    #[builder(into)]
    pub timeout_seconds: Option<i64>,
}

/// `RestartEKSContainerInstancesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/61660>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct RestartEKSContainerInstancesRequest {
    /// EKS instance ids
    #[builder(into)]
    pub eks_ci_ids: Vec<String>,
}

/// cloudrun安全特性
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SecurityContext {
    /// 安全能力清单
    #[builder(into)]
    pub capabilities: Option<Capabilities>,
}

/// 探针使用TcpSocket检测容器
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TcpSocket {
    /// TcpSocket检测的端口
    #[builder(into)]
    pub port: Option<u64>,
}

/// `UpdateEKSContainerInstanceRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/61659>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct UpdateEKSContainerInstanceRequest {
    /// 容器实例 ID
    #[builder(into)]
    pub eks_ci_id: String,
    /// 实例重启策略： Always(总是重启)、Never(从不重启)、OnFailure(失败时重启)
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub restart_policy: Option<String>,
    /// 数据卷，包含NfsVolume数组和CbsVolume数组
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub eks_ci_volume: Option<EksCiVolume>,
    /// 容器组
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub containers: Option<Vec<Container>>,
    /// Init 容器组
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub init_containers: Option<Vec<Container>>,
    /// 容器实例名称
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 镜像仓库凭证数组
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub image_registry_credentials: Option<Vec<ImageRegistryCredential>>,
}

/// `UpdateEKSContainerInstanceResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/61659>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct UpdateEKSContainerInstanceResponse {
    /// 容器实例 ID
    pub eks_ci_id: Option<String>,
}

/// `UpdateImageCacheRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/70857>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct UpdateImageCacheRequest {
    /// 镜像缓存ID
    #[builder(into)]
    pub image_cache_id: String,
    /// 镜像缓存名称
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub image_cache_name: Option<String>,
    /// 镜像仓库凭证数组
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub image_registry_credentials: Option<Vec<ImageRegistryCredential>>,
    /// 用于制作镜像缓存的容器镜像列表
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub images: Option<Vec<String>>,
    /// 镜像缓存的大小。默认为20 GiB。取值范围参考[云硬盘类型](https://cloud.tencent.com/document/product/362/2353)中的高性能云盘类型的大小限制。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub image_cache_size: Option<u64>,
    /// 镜像缓存保留时间天数，过期将会自动清理，默认为0，永不过期。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub retention_days: Option<u64>,
    /// 安全组Id
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub security_group_ids: Option<Vec<String>>,
    /// 腾讯云标签
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tags: Option<Vec<Tag>>,
}

/// 数据卷挂载路径信息
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct VolumeMount {
    /// 挂载路径
    #[builder(into)]
    pub mount_path: Option<String>,
    /// volume名称
    #[builder(into)]
    pub name: Option<String>,
    /// 传播挂载方式
    #[builder(into)]
    pub mount_propagation: Option<String>,
    /// 是否只读
    #[builder(into)]
    pub read_only: Option<bool>,
    /// 子路径
    #[builder(into)]
    pub sub_path: Option<String>,
    /// 子路径表达式
    #[builder(into)]
    pub sub_path_expr: Option<String>,
}
