//! 镜像相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// `ConvertOperatingSystemsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/110841>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ConvertOperatingSystemsRequest {
    /// 执行操作系统转换的实例 ID。 可通过 [DescribeInstances](https://cloud.tencent.com/document/api/213/15728) 接口返回值中的`InstanceId`获取。 仅支持操作系统为 CentOS 7、CentOS 8 的实例执行转换。
    #[builder(into)]
    pub instance_ids: Vec<String>,
    /// 是否最小规模转换。 默认值：false
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub minimal_conversion: Option<bool>,
    /// 是否只预检。 默认值：false
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dry_run: Option<bool>,
    /// 转换的目标操作系统类型。仅支持 TencentOS。 默认值：TencentOS
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub target_os_type: Option<String>,
}

/// `ConvertOperatingSystemsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/110841>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ConvertOperatingSystemsResponse {
    /// 转换的目标操作系统信息，仅在入参 DryRun 为 true 时返回。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub support_target_os_list: Vec<TargetOS>,
    /// 操作系统转换的任务 ID
    pub task_id: Option<String>,
}

/// `CreateImageRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/16726>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateImageRequest {
    /// 镜像名称。 最多支持60个字符。
    #[builder(into)]
    pub image_name: String,
    /// 需要制作镜像的实例ID。基于实例创建镜像时，为必填参数。 InstanceId 和 SnapshotIds 为二选一必填参数。 可通过 [DescribeInstances](https://cloud.tencent.com/document/api/213/15728) 接口返回值中的`InstanceId`获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_id: Option<String>,
    /// 镜像描述。 最多支持 256 个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub image_description: Option<String>,
    /// 是否执行强制关机以制作镜像。 取值范围： true：表示关机之后制作镜像 false：表示开机状态制作镜像 默认取值：false。 开机状态制作镜像，可能导致部分数据未备份，影响数据安全。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub force_poweroff: Option<String>,
    /// 创建Windows镜像时是否启用Sysprep。 取值范围：true或false，传true表示启用Sysprep，传false表示不启用，默认取值为false。
    /// 关于Sysprep的详情请参考[链接](https://cloud.tencent.com/document/product/213/43498)。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sysprep: Option<String>,
    /// 基于实例创建整机镜像时，指定包含在镜像里的数据盘ID。 DataDiskIds 只能在指定 InstanceId 实例所包含的数据盘范围内指定。 可通过 [DescribeInstances](https://cloud.tencent.com/document/api/213/15728) 接口返回值中的
    /// `DataDisks` 获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub data_disk_ids: Option<Vec<String>>,
    /// 基于快照创建镜像，指定快照ID，必须包含一个系统盘快照。不可与 InstanceId 同时传入。 InstanceId 和 SnapshotIds 为二选一必填参数。 可通过 [DescribeSnapshots](https://cloud.tencent.com/document/product/362/15647)
    /// 接口返回值中的`SnapshotId`获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub snapshot_ids: Option<Vec<String>>,
    /// 检测本次请求的是否成功，但不会对操作的资源产生任何影响。默认取值为false。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dry_run: Option<bool>,
    /// 标签描述列表。通过指定该参数可以同时绑定标签到自定义镜像。 可通过 [DescribeTags](https://cloud.tencent.com/document/api/651/35316) 接口返回值中的 `TagKey` 和 `TagValue` 获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tag_specification: Option<Vec<TagSpecification>>,
    /// 镜像族
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub image_family: Option<String>,
}

/// `CreateImageResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/16726>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateImageResponse {
    /// 镜像ID
    pub image_id: Option<String>,
}

/// `DeleteImagesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15716>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteImagesRequest {
    /// 删除的镜像 ID 列表。 可通过 [DescribeImages](https://cloud.tencent.com/document/api/213/15715) 接口返回值中的`ImageId`获取。
    #[builder(into)]
    pub image_ids: Vec<String>,
    /// 是否删除镜像关联的快照。 默认值：false
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub delete_binded_snap: Option<bool>,
    /// 检测是否支持删除镜像。 默认值：false
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dry_run: Option<bool>,
}

/// `DescribeImageFromFamilyRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/111405>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeImageFromFamilyRequest {
    /// 镜像族
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub image_family: Option<String>,
}

/// `DescribeImageFromFamilyResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/111405>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeImageFromFamilyResponse {
    /// 镜像信息，没有可用镜像是返回为空
    pub image: Option<Image>,
}

/// `DescribeImageQuotaRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15719>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeImageQuotaRequest {}

/// `DescribeImageQuotaResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15719>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeImageQuotaResponse {
    /// 账户的镜像配额
    pub image_num_quota: Option<i64>,
}

/// `DescribeImageSharePermissionRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15712>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeImageSharePermissionRequest {
    /// 需要共享的镜像 ID，可通过 [DescribeImages](https://cloud.tencent.com/document/api/213/15715) 接口返回的`ImageId`获取。
    #[builder(into)]
    pub image_id: String,
}

/// `DescribeImageSharePermissionResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15712>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeImageSharePermissionResponse {
    /// 镜像共享信息
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub share_permission_set: Vec<SharePermission>,
}

/// `DescribeImagesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15715>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeImagesRequest {
    /// 镜像ID列表 。镜像ID如：`img-gvbnzy6f`。array型参数的格式可以参考[API简介](https://cloud.tencent.com/document/api/213/15688)。镜像ID可以通过如下方式获取： 通过[DescribeImages](https://cloud.tencent.com/document/api/213/15715)接口返回的`ImageId`获取。
    /// 通过[镜像控制台](https://console.cloud.tencent.com/cvm/image)获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub image_ids: Option<Vec<String>>,
    /// 过滤条件，每次请求的`Filters`的上限为10，`Filters.Values`的上限为5。参数不可以同时指定`ImageIds`和`Filters`。详细的过滤条件如下：
    /// image-id 按照【 镜像ID 】进行过滤。 类型：String 必选：否 image-type 按照【 镜像类型 】进行过滤。 类型：String 必选：否 可选项：
    /// PRIVATE_IMAGE: 自定义镜像 (本账户创建的镜像) PUBLIC_IMAGE: 公共镜像 (腾讯云官方镜像) SHARED_IMAGE: 共享镜像(其他账户共享给本账户的镜像)
    /// image-name 按照【 镜像名称 】进行过滤。支持模糊查询。 类型：String 必选：否 platform 按照【 镜像平台 】进行过滤，如 CentOS，支持模糊匹配。可通过
    /// DescribeImages 接口返回的 Platform 获取。 类型：String 必选：否 tag-key 按照【 标签键 】进行过滤。可通过 GetTags 接口返回的 TagKey
    /// 获取。 类型：String 必选：否 tag-value 按照【 标签值 】进行过滤。可通过 GetTags 接口返回的 TagValue 获取。 类型：String 必选：否
    /// tag:tag-key 按照【 标签键值对 】进行过滤。tag-key使用具体的标签键进行替换。可通过 GetTags 接口返回的 TagKey 和 TagValue 获取。
    /// 类型：String 必选：否 dedicated-cluster-id 按照【 本地专用集群CDC ID 】进行过滤。可通过 DescribeDedicatedClusters 接口返回的
    /// DedicatedClusterSet 获取。 类型：String 必选：否 cdc-cache-status 按照【 CDC镜像缓存状态 】进行过滤。 类型：String 必选：否 可选项：
    /// CACHED_ALL: 全部缓存状态 CACHING: 缓存中 CACHED: 已缓存 CACHE_INVALID: 缓存失效 CACHE_FAILED: 缓存失败
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
    /// 偏移量，默认为0。关于Offset详见[API简介](/document/api/213/568#.E8.BE.93.E5.85.A5.E5.8F.82.E6.95.B0.E4.B8.8E.E8.BF.94.E5.9B.9E.E5.8F.82.E6.95.B0.E9.87.8A.E4.B9.89)。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 数量限制，默认为20，最大值为100。关于Limit详见[API简介](/document/api/213/568#.E8.BE.93.E5.85.A5.E5.8F.82.E6.95.B0.E4.B8.8E.E8.BF.94.E5.9B.9E.E5.8F.82.E6.95.B0.E9.87.8A.E4.B9.89)。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 实例类型，如 `SA5.MEDIUM2`。可通过 [DescribeInstanceTypeConfigs](https://cloud.tencent.com/document/product/213/15749) 接口返回的 `InstanceType` 获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_type: Option<String>,
}

/// `DescribeImagesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15715>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeImagesResponse {
    /// 一个关于镜像详细信息的结构体，主要包括镜像的主要状态与属性。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub image_set: Vec<Image>,
    /// 符合要求的镜像数量。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
}

/// `DescribeImportImageOsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15718>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeImportImageOsRequest {}

/// `DescribeImportImageOsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15718>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeImportImageOsResponse {
    /// 支持的导入镜像的操作系统类型。
    pub import_image_os_list_supported: Option<ImageOsList>,
    /// 支持的导入镜像的操作系统版本。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub import_image_os_version_set: Vec<OsVersion>,
}

/// `ExportImagesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/73474>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ExportImagesRequest {
    /// COS存储桶名称。 可通过 [List Buckets](https://cloud.tencent.com/document/product/436/8291) 接口查询请求者名下的所有存储桶列表或特定地域下的存储桶列表。
    #[builder(into)]
    pub bucket_name: String,
    /// 镜像ID列表。调用 ExportImages 接口时，参数 ImageIds 和 SnapshotIds 为二选一必填参数，目前参数 SnapshotIds 暂未对外开放。 可通过 [DescribeImages](https://cloud.tencent.com/document/api/213/15715)
    /// 接口返回值中的`ImageId`获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub image_ids: Option<Vec<String>>,
    /// 镜像文件导出格式。取值范围：RAW，QCOW2，VHD，VMDK。默认为RAW
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub export_format: Option<String>,
    /// 导出文件的名称前缀列表。 默认导出文件无名称前缀。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub file_name_prefix_list: Option<Vec<String>>,
    /// 是否只导出系统盘。 默认值：false
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub only_export_root_disk: Option<bool>,
    /// 检测镜像是否支持导出。 默认值：false
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dry_run: Option<bool>,
    /// 角色名称。默认为CVM_QcsRole，发起请求前请确认是否存在该角色，以及是否已正确配置COS写入权限。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub role_name: Option<String>,
}

/// `ExportImagesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/73474>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ExportImagesResponse {
    /// 导出镜像任务ID
    pub task_id: Option<u64>,
    /// 导出镜像的COS文件名列表。其中，文件名格式如下。 系统盘：前缀名_镜像ID_system_快照ID.镜像格式 数据盘：前缀名_镜像ID_data_快照ID.镜像格式
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub cos_paths: Vec<String>,
}

/// 一个关于镜像详细信息的结构体，主要包括镜像的主要状态与属性。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Image {
    /// 镜像ID
    pub image_id: Option<String>,
    /// 镜像操作系统
    pub os_name: Option<String>,
    /// 镜像类型。镜像类型返回值包括： `PUBLIC_IMAGE` 公共镜像 `PRIVATE_IMAGE` 自定义镜像 `SHARED_IMAGE` 共享镜像
    pub image_type: Option<String>,
    /// 镜像创建时间。 按照 ISO8601 标准表示，并且使用 UTC 时间，格式为：YYYY-MM-DDThh:mm:ssZ。
    pub created_time: Option<String>,
    /// 镜像名称
    pub image_name: Option<String>,
    /// 镜像描述
    pub image_description: Option<String>,
    /// 镜像大小，单位 GiB。
    pub image_size: Option<i64>,
    /// 镜像架构。镜像架构返回值包括： `x86_64` `arm` `i386`
    pub architecture: Option<String>,
    /// 镜像状态: CREATING-创建中 NORMAL-正常 CREATEFAILED-创建失败 SYNCING-复制中 IMPORTING-导入中 IMPORTFAILED-导入失败
    pub image_state: Option<String>,
    /// 镜像来源平台，包括如TencentOS、 CentOS、 Windows、 Ubuntu、 Debian、Fedora等。
    pub platform: Option<String>,
    /// 镜像创建者
    pub image_creator: Option<String>,
    /// 镜像来源。镜像来源返回值包括： `OFFICIAL` 官方镜像 `CREATE_IMAGE` 用户自建镜像 `EXTERNAL_IMPORT` 用户外部导入镜像
    pub image_source: Option<String>,
    /// 同步百分比
    pub sync_percent: Option<i64>,
    /// 镜像是否支持cloud-init
    pub is_support_cloudinit: Option<bool>,
    /// 镜像关联的快照信息
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub snapshot_set: Vec<Snapshot>,
    /// 镜像关联的标签列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tags: Vec<Tag>,
    /// 镜像许可类型。镜像许可类型返回值包括： `TencentCloud` 腾讯云官方许可 `BYOL` 用户自带许可
    pub license_type: Option<String>,
    /// 镜像族
    pub image_family: Option<String>,
    /// 镜像是否废弃
    pub image_deprecated: Option<bool>,
    /// CDC镜像缓存状态
    pub cdc_cache_status: Option<String>,
}

/// 支持的操作系统类型，根据Windows和Linux分类。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ImageOsList {
    /// 支持的Windows操作系统。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub windows: Vec<String>,
    /// 支持的Linux操作系统
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub linux: Vec<String>,
}

/// 导入镜像的数据盘信息
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ImportImageDataDisk {
    /// 数据盘镜像 COS 链接
    #[builder(into)]
    pub image_url: Option<String>,
}

/// `ImportImageRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15717>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ImportImageRequest {
    /// 导入镜像的操作系统架构。 取值范围包括：`x86_64` 、`i386`、`arm_64`
    #[builder(into)]
    pub architecture: String,
    /// 导入镜像的操作系统类型 。 可通过 [DescribeImportImageOs](https://cloud.tencent.com/document/api/213/15718) 接口返回值中的`ImportImageOsListSupported`获取。
    #[builder(into)]
    pub os_type: String,
    /// 导入镜像的操作系统版本。 可通过 [DescribeImportImageOs](https://cloud.tencent.com/document/api/213/15718) 接口返回值中的`ImportImageOsVersionSet`获取。
    #[builder(into)]
    pub os_version: String,
    /// 导入镜像存放的cos地址
    #[builder(into)]
    pub image_url: String,
    /// 镜像名称。 最多支持 60 个字符。
    #[builder(into)]
    pub image_name: String,
    /// 镜像描述。 最多支持 256 个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub image_description: Option<String>,
    /// 只检查参数，不执行任务。 默认值：false
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dry_run: Option<bool>,
    /// 是否强制导入，参考[强制导入镜像](https://cloud.tencent.com/document/product/213/12849) 默认值：false
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub force: Option<bool>,
    /// 标签描述列表。通过指定该参数可以同时绑定标签到自定义镜像。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tag_specification: Option<Vec<TagSpecification>>,
    /// 导入镜像后，激活操作系统采用的许可证类型。 默认值：TencentCloud 取值范围： TencentCloud: 腾讯云官方许可 BYOL: 自带许可（Bring Your Own
    /// License）
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub license_type: Option<String>,
    /// 启动模式。 取值范围：`Legacy BIOS`、`UEFI` 默认值：Legacy BIOS
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub boot_mode: Option<String>,
    /// 镜像族
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub image_family: Option<String>,
    /// 导入的数据盘列表
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub import_image_data_disk_list: Option<Vec<ImportImageDataDisk>>,
}

/// `ImportImageResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15717>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ImportImageResponse {
    /// 镜像 ID
    pub image_id: Option<String>,
}

/// `ModifyImageAttributeRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15713>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyImageAttributeRequest {
    /// 镜像ID，形如`img-gvbnzy6f`。镜像ID可以通过如下方式获取： 通过[DescribeImages](https://cloud.tencent.com/document/api/213/15715)接口返回的`ImageId`获取。 通过[镜像控制台](https://console.cloud.tencent.com/cvm/image)获取。
    #[builder(into)]
    pub image_id: String,
    /// 设置新的镜像名称；必须满足下列限制 不得超过60个字符。 镜像名称不能与已有镜像重复。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub image_name: Option<String>,
    /// 设置新的镜像描述；必须满足下列限制： 不得超过 256 个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub image_description: Option<String>,
    /// 设置镜像族；
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub image_family: Option<String>,
    /// 设置镜像是否废弃；
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub image_deprecated: Option<bool>,
}

/// `ModifyImageSharePermissionRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15710>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyImageSharePermissionRequest {
    /// 镜像ID，形如`img-gvbnzy6f`。镜像Id可以通过如下方式获取： 通过[DescribeImages](https://cloud.tencent.com/document/api/213/15715)接口返回的`ImageId`获取。 通过[镜像控制台](https://console.cloud.tencent.com/cvm/image)获取。
    /// 镜像ID必须指定为状态为`NORMAL`的镜像。镜像状态请参考[镜像数据表](https://cloud.tencent.com/document/product/213/15753#Image)。
    #[builder(into)]
    pub image_id: String,
    /// 接收共享镜像的主账号ID列表，array型参数的格式可以参考[API简介](/document/api/213/568)。账号ID不同于QQ号，查询用户主账号ID请查看[账号信息](https://console.cloud.tencent.com/developer)中的账号ID栏。
    #[builder(into)]
    pub account_ids: Vec<String>,
    /// 操作，包括 `SHARE`，`CANCEL`。其中`SHARE`代表共享操作，`CANCEL`代表取消共享操作。
    #[builder(into)]
    pub permission: String,
}

/// 操作系统支持的类型。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct OsVersion {
    /// 操作系统类型
    pub os_name: Option<String>,
    /// 支持的操作系统版本
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub os_versions: Vec<String>,
    /// 支持的操作系统架构
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub architecture: Vec<String>,
}

/// 镜像分享信息结构
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SharePermission {
    /// 镜像分享时间。 按照 ISO8601 标准表示，并且使用 UTC 时间，格式为：YYYY-MM-DDThh:mm:ssZ。
    pub created_time: Option<String>,
    /// 镜像分享的账户ID
    pub account_id: Option<String>,
}

/// 描述镜像关联的快照信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Snapshot {
    /// 快照Id。
    pub snapshot_id: Option<String>,
    /// 创建此快照的云硬盘类型。取值范围： SYSTEM_DISK：系统盘 DATA_DISK：数据盘。
    pub disk_usage: Option<String>,
    /// 创建此快照的云硬盘大小，单位 GiB。
    pub disk_size: Option<i64>,
}

/// 同步镜像信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SyncImage {
    /// 镜像ID
    pub image_id: Option<String>,
    /// 地域
    pub region: Option<String>,
}

/// `SyncImagesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15711>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct SyncImagesRequest {
    /// 镜像ID列表 ，镜像ID可以通过如下方式获取： 通过[DescribeImages](https://cloud.tencent.com/document/api/213/15715)接口返回的`ImageId`获取，镜像ID对应的镜像状态必须为`NORMAL`。 通过[镜像控制台](https://console.cloud.tencent.com/cvm/image)获取。
    #[builder(into)]
    pub image_ids: Vec<String>,
    /// 目的同步地域列表，必须满足如下限制： 必须是一个合法的Region。 如果是自定义镜像，则目标同步地域不能为源地域。
    /// 如果是共享镜像，则目的同步地域仅支持源地域，表示将共享镜像复制为源地域的自定义镜像。
    /// 如果是自定义镜像复制为加密自定义镜像，则目的同步地域仅支持源地域，表示将自定义镜像复制为源地域的加密自定义镜像。 暂不支持部分地域同步，请参考[复制镜像](https://cloud.tencent.com/document/product/213/4943#.E5.A4.8D.E5.88.B6.E8.AF.B4.E6.98.8E)。 具体地域参数请参考[Region](https://cloud.tencent.com/document/product/213/6091)。
    #[builder(into)]
    pub destination_regions: Vec<String>,
    /// 检测是否支持发起同步镜像。 默认值: false
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dry_run: Option<bool>,
    /// 目标镜像名称。默认使用源镜像名称。 最多支持 60 个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub image_name: Option<String>,
    /// 是否需要返回目的地域的镜像ID。 默认值: false
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub image_set_required: Option<bool>,
    /// 是否复制为加密自定义镜像。 默认值为 false。 复制加密自定义镜像仅支持同地域， 即 DestinationRegions 仅支持填写指定镜像所在地域。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub encrypt: Option<bool>,
    /// 加密自定义镜像使用的 KMS 密钥 ID。 仅当复制加密镜像时，即 Encrypt 为 true 时，此参数有效； 不指定 KmsKeyId，默认使用 CBS 云产品 KMS 密钥。 KMS
    /// 密钥 ID 通过[KMS 控制台](https://console.cloud.tencent.com/kms2)获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub kms_key_id: Option<String>,
}

/// `SyncImagesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15711>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SyncImagesResponse {
    /// 目的地域的镜像ID信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub image_set: Vec<SyncImage>,
}

/// 操作系统转换的目标操作系统信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TargetOS {
    /// 目标操作系统类型
    pub target_os_type: Option<String>,
    /// 目标操作系统版本
    pub target_os_version: Option<String>,
}
