//! 云托付物理服务器相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use secrecy::SecretString;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// chc部署网络minos引导配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ChcDeployExtraConfig {
    /// MiniOS类型。是使用腾讯云的MiniOS，还是客户私有的MiniOS。 枚举值： public： 腾讯云的MiniOS。 private： 客户私有的MiniOS。
    #[builder(into)]
    pub mini_os_type: Option<String>,
    /// 服务器的架构和启动方式。 枚举值： x86_legacy： X86架构、Legacy启动模式。 x86_uefi： X86架构、UEFI启动模式。 arm_uefi：
    /// ARM架构，UEFI启动模式。
    #[builder(into)]
    pub boot_type: Option<String>,
    /// PXE使用的引导文件。默认为pxelinux.0。
    #[builder(into)]
    pub boot_file: Option<String>,
    /// TFTP服务器的IP地址。
    #[builder(into)]
    pub next_server_address: Option<String>,
}

/// CHC物理服务器信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ChcHost {
    /// CHC物理服务器ID。
    pub chc_id: Option<String>,
    /// 实例名称。
    pub instance_name: Option<String>,
    /// 服务器序列号。
    pub serial_number: Option<String>,
    /// CHC的状态 INIT: 设备已录入。还未配置带外和部署网络 READY: 已配置带外和部署网络 PREPARED: 可分配云主机 ONLINE: 已分配云主机 OPERATING:
    /// 设备操作中，如正在配置带外网络等。 CLEAR_NETWORK_FAILED: 清理带外和部署网络失败
    pub instance_state: Option<String>,
    /// 设备类型。
    pub device_type: Option<String>,
    /// 所属可用区。
    pub placement: Option<Placement>,
    /// 带外网络。
    pub bmc_virtual_private_cloud: Option<VirtualPrivateCloud>,
    /// 带外网络IP。
    pub bmc_ip: Option<String>,
    /// 带外网络安全组ID。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub bmc_security_group_ids: Vec<String>,
    /// 部署网络。
    pub deploy_virtual_private_cloud: Option<VirtualPrivateCloud>,
    /// 部署网络IP。
    pub deploy_ip: Option<String>,
    /// 部署网络安全组ID。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub deploy_security_group_ids: Vec<String>,
    /// 关联的云主机ID。
    pub cvm_instance_id: Option<String>,
    /// 服务器导入的时间。
    pub created_time: Option<String>,
    /// 机型的硬件描述，分别为CPU核数，内存容量和磁盘容量。
    pub hardware_description: Option<String>,
    /// CHC物理服务器的CPU核数。
    pub cpu: Option<i64>,
    /// CHC物理服务器的内存大小，单位为GB。
    pub memory: Option<i64>,
    /// CHC物理服务器的磁盘信息。
    pub disk: Option<String>,
    /// 带外网络下分配的MAC地址。
    pub bmc_mac: Option<String>,
    /// 部署网络下分配的MAC地址。
    pub deploy_mac: Option<String>,
    /// 设备托管类型。 枚举值： HOSTING： 托管类型。 TENANT： 租赁类型。
    pub tenant_type: Option<String>,
    /// CHC DHCP选项，用于客户自建PXE环境。
    pub deploy_extra_config: Option<ChcDeployExtraConfig>,
    /// GPU型号。
    pub gpu: Option<String>,
    /// 网卡型号。主要指RDMA网卡。
    pub network_card: Option<String>,
    /// 是否是预定义机型。
    pub is_predefined_type: Option<bool>,
    /// CHC云主机机型。
    pub chc_instance_type: Option<String>,
    /// CHC云主机机型簇。
    pub chc_instance_family: Option<String>,
    /// CHC云主机机型簇名称。
    pub chc_instance_family_name: Option<String>,
    /// 转售客户的AppID。
    pub resale_app_id: Option<String>,
    /// 转售客户的账号ID。
    pub resale_account_id: Option<String>,
    /// 售卖状态。 NOT_FOR_SALE:不可售卖 AVAILABLE: 可售卖 SOLD: 已售卖
    pub sale_status: Option<String>,
    /// CHC物理服务器关联的标签列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tags: Vec<Tag>,
    /// 最近操作。
    pub latest_operation: Option<String>,
    /// 最近操作错误码。
    pub latest_operation_error_code: Option<String>,
    /// 最近操作错误详情和建议项。
    pub latest_operation_error_msg: Option<String>,
    /// 最近操作名称。
    pub latest_operation_name: Option<String>,
    /// 最近操作状态。 枚举值： SUCCESS： 成功。 FAILED： 失败。
    pub latest_operation_state: Option<String>,
    /// 所在的CHC网关的ID，只有专属网关才会返回。
    pub chc_gateway_id: Option<String>,
    /// 所属的CDC集群ID。
    pub dedicated_cluster_id: Option<String>,
    /// 业务网卡网络模式。 枚举值： DEPLOY： 部署网络模式 BUSINESS： 业务网络模式
    pub network_mode: Option<String>,
}

/// CHC物理服务器实例禁止操作的返回结构体
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ChcHostDeniedActions {
    /// CHC物理服务器的实例id
    pub chc_id: Option<String>,
    /// CHC物理服务器的状态
    pub state: Option<String>,
    /// 当前CHC物理服务器禁止做的操作
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub deny_actions: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ChcImportResult {
    /// 服务器设备序列号
    pub serial_number: Option<String>,
    /// CHC 唯一标识 仅当成功导入后值不为空
    pub chc_id: Option<String>,
    /// 服务器导入结果 枚举值： SUCCESS： 导入成功 FAILED： 导入失败 UNKNOWN： 未知异常，请联系技术支持
    pub result: Option<String>,
    /// 导入错误码 枚举值： SN_NOT_FOUND_IN_CMDB： 该设备 SN 在 CMDB 中未找到，请确认设备已完成上架 INVALID_BUSINESS_MODULE：
    /// 该设备所属业务模块不正确，请确认设备已完成上架 SN_ALREADY_EXISTS： 该设备 SN 已导入，请勿重复操作 仅当导入任务失败时值不为空；当 Result=UNKNOWN
    /// 时为空字符串
    pub error_code: Option<String>,
    /// 导入错误信息 与错误码一一对应，人工可读信息
    pub error_msg: Option<String>,
}

/// `ConfigureChcAssistVpcRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/76417>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ConfigureChcAssistVpcRequest {
    /// CHC物理服务器ID。
    #[builder(into)]
    pub chc_ids: Vec<String>,
    /// 带外网络信息。
    #[builder(into)]
    pub bmc_virtual_private_cloud: VirtualPrivateCloud,
    /// 带外网络的安全组列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub bmc_security_group_ids: Option<Vec<String>>,
    /// 部署网络信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub deploy_virtual_private_cloud: Option<VirtualPrivateCloud>,
    /// 部署网络的安全组列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub deploy_security_group_ids: Option<Vec<String>>,
    /// 部署网络的附加参数，用于指定DHCP选项、bios引导模式等配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub chc_deploy_extra_config: Option<ChcDeployExtraConfig>,
    /// 是否跳过带外检查。 默认值：false
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub skip_bmc_check: Option<bool>,
}

/// `ConfigureChcDeployVpcRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/76416>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ConfigureChcDeployVpcRequest {
    /// CHC物理服务器的实例Id。
    #[builder(into)]
    pub chc_ids: Vec<String>,
    /// 部署网络信息。
    #[builder(into)]
    pub deploy_virtual_private_cloud: VirtualPrivateCloud,
    /// 部署网络的安全组列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub deploy_security_group_ids: Option<Vec<String>>,
    /// 部署所需要的dhcp选项参数
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub chc_deploy_extra_config: Option<ChcDeployExtraConfig>,
}

/// `DescribeChcDeniedActionsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/78724>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeChcDeniedActionsRequest {
    /// CHC物理服务器实例id
    #[builder(into)]
    pub chc_ids: Vec<String>,
}

/// `DescribeChcDeniedActionsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/78724>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeChcDeniedActionsResponse {
    /// CHC实例禁止操作信息
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub chc_host_denied_action_set: Vec<ChcHostDeniedActions>,
}

/// `DescribeChcHostsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/76366>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeChcHostsRequest {
    /// CHC物理服务器实例ID。每次请求的实例的上限为100。参数不支持同时指定`ChcIds`和`Filters`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub chc_ids: Option<Vec<String>>,
    /// zone 按照【 可用区 】进行过滤。可用区形如：ap-guangzhou-6。 类型：String 必选：否 可选项： 可用区列表 instance-name 按照【 实例名称 】进行过滤。
    /// 类型：String 必选：否 instance-state 按照【 实例状态 】进行过滤。状态类型详见[实例状态表](https://cloud.tencent.com/document/api/213/15753#InstanceStatus) 类型：String 必选：否 device-type 按照【 设备类型
    /// 】进行过滤。 类型：String 必选：否 vpc-id 按照【 私有网络唯一ID 】进行过滤。 类型：String 必选：否 subnet-id 按照【 私有子网唯一ID 】进行过滤。
    /// 类型：String 必选：否 sn 按照【 设备SN 】进行过滤。 类型：String 必选：否
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
    /// 偏移量，默认为0。关于`Offset`的更进一步介绍请参考 API [简介](https://cloud.tencent.com/document/api/213/15688)中的相关小节。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 返回数量，默认为20，最大值为100。关于`Limit`的更进一步介绍请参考 API [简介](https://cloud.tencent.com/document/api/213/15688)中的相关小节。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeChcHostsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/76366>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeChcHostsResponse {
    /// 符合条件的实例数量。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 返回的实例列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub chc_host_set: Vec<ChcHost>,
}

/// `DescribeChcImportTaskRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/141909>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeChcImportTaskRequest {
    /// ImportChcHosts 接口返回的 TaskId
    #[builder(into)]
    pub task_id: String,
}

/// `DescribeChcImportTaskResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/141909>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeChcImportTaskResponse {
    /// 导入任务状态 枚举值： RUNNING： 导入任务运行中 SUCCESS： 全部导入成功 FAILED： 全部导入失败 PARTIALLY_FAILED： 部分导入失败
    pub task_status: Option<String>,
    /// 导入任务详情，SN 维度的结果。如果任务为 RUNNING 状态，此字段值为空数组 \[\]
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub task_result_set: Vec<ChcImportResult>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ImportChcHost {
    /// 服务器设备序列号
    #[builder(into)]
    pub serial_number: Option<String>,
    /// 服务器核心数
    #[builder(into)]
    pub cpu: Option<i64>,
    /// 服务器内存大小 单位：GB
    #[builder(into)]
    pub memory: Option<i64>,
    /// 服务器硬盘描述
    #[builder(into)]
    pub disk: Option<String>,
    /// 服务器网卡带宽 枚举值： 1G： 1Gbps 10G： 10Gbps 25G： 25Gbps 50G： 50Gbps 100G： 100Gbps 200G： 200Gbps
    #[builder(into)]
    pub network_card_bandwidth: Option<String>,
    /// 服务器硬件架构 枚举值： X86： x86 架构 ARM： ARM 架构
    #[builder(into)]
    pub architecture: Option<String>,
    /// 服务器启动模式 枚举值： LEGACY： Legacy BIOS 启动方式 UEFI： UEFI 启动方式 如 BIOS 中修改了启动模式，请调用 ModifyChcAttribute
    /// 接口进行修改
    #[builder(into)]
    pub boot_mode: Option<String>,
    /// 服务器设备型号
    #[builder(into)]
    pub device_type: Option<String>,
    /// 服务器带外账号 无带外时传空字符串
    #[builder(into)]
    pub bmc_user: Option<String>,
    /// 服务器带外密码 无带外时传空字符串
    /// 敏感字段，受 [`SecretString`] 保护。
    #[serde(serialize_with = "tencent_cloud_common::serialize_option_secret")]
    #[builder(into)]
    pub password: Option<SecretString>,
}

impl ImportChcHost {
    /// 暴露服务器带外密码明文。
    ///
    /// **注意**：调用后不要将返回值长期保存或克隆到非 zeroize 容器中。
    pub fn password(&self) -> Option<&str> {
        expose_option_secret(&self.password)
    }
}

/// `ImportChcHostsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/141908>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ImportChcHostsRequest {
    /// 待导入的服务器信息 批量导入最多 100 台设备
    #[builder(into)]
    pub chc_hosts: Vec<ImportChcHost>,
}

/// `ImportChcHostsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/141908>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ImportChcHostsResponse {
    /// 导入任务 TaskId，可以通过 DescribeChcImportTask 接口查询导入结果
    pub task_id: Option<String>,
}

/// `ModifyChcAttributeRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/76415>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyChcAttributeRequest {
    /// CHC物理服务器ID。
    #[builder(into)]
    pub chc_ids: Vec<String>,
    /// CHC物理服务器名称
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_name: Option<String>,
    /// 服务器类型
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub device_type: Option<String>,
    /// 合法字符为字母,数字, 横线和下划线
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub bmc_user: Option<String>,
    /// 密码8-16位字符, 允许数字，字母， 和特殊字符()\`~!@#$%^&*-+=_|{}\[\]:;'<\>,.?/
    /// 敏感字段，受 [`SecretString`] 保护。
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "tencent_cloud_common::serialize_option_secret"
    )]
    #[builder(into)]
    pub password: Option<SecretString>,
    /// bmc网络的安全组列表
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub bmc_security_group_ids: Option<Vec<String>>,
}

impl ModifyChcAttributeRequest {
    /// 暴露 BMC 密码明文。
    ///
    /// **注意**：调用后不要将返回值长期保存或克隆到非 zeroize 容器中。
    pub fn password(&self) -> Option<&str> {
        expose_option_secret(&self.password)
    }
}

/// `ModifyChcNetworkModeRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/131129>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyChcNetworkModeRequest {
    /// CHC物理服务器id列表，如\["chc-1a2b3c4d"\]
    #[builder(into)]
    pub chc_ids: Vec<String>,
    /// 所要切换的网络模式 枚举值： DEPLOY： 部署网络模式 BUSINESS： 业务网络模式
    #[builder(into)]
    pub network_mode: String,
}

/// `RemoveChcAssistVpcRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/76414>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct RemoveChcAssistVpcRequest {
    /// CHC物理服务器Id。
    #[builder(into)]
    pub chc_ids: Vec<String>,
}

/// `RemoveChcDeployVpcRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/76413>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct RemoveChcDeployVpcRequest {
    /// CHC物理服务器Id。
    #[builder(into)]
    pub chc_ids: Vec<String>,
}
