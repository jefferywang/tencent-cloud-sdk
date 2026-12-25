//! 实例启动模板相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use secrecy::SecretString;
use serde::{Deserialize, Serialize};
use tencent_cloud_common::GetClientToken;

#[allow(unused_imports)]
use super::common::*;

/// `CreateLaunchTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/66327>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, GetClientToken)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateLaunchTemplateRequest {
    /// 实例启动模板名称。长度为2~128个英文或中文字符。
    #[builder(into)]
    pub launch_template_name: String,
    /// 实例所在的位置。通过该参数可以指定实例所属可用区，所属项目，所属宿主机（在专用宿主机上创建子机时指定）等属性。
    #[builder(into)]
    pub placement: Placement,
    /// 指定有效的 镜像 ID，格式形如 img-xxx 。镜像类型分为四种： 公共镜像 自定义镜像 共享镜像 服务市场镜像 可通过以下方式获取可用的镜像ID： 公共镜像 、 自定义镜像 、 共享镜像
    /// 的镜像ID可通过登录 控制台 查询； 服务镜像市场 的镜像ID可通过 云市场 查询。 通过调用接口 DescribeImages
    /// ，传入InstanceType获取当前机型支持的镜像列表，取返回信息中的 ImageId 字段。
    #[builder(into)]
    pub image_id: String,
    /// 实例启动模板版本描述。长度为2~256个英文或中文字符，默认为空字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub launch_template_version_description: Option<String>,
    /// 实例机型。不同实例机型指定了不同的资源规格。 对于付费模式为PREPAID或POSTPAID_BY_HOUR的实例创建，具体取值可通过调用接口
    /// DescribeInstanceTypeConfigs 来获得最新的规格表或参见 实例规格 描述。若不指定该参数，则系统将根据当前地域的资源售卖情况动态指定默认机型。
    /// 对于付费模式为CDHPAID的实例创建，该参数以"CDH_"为前缀，根据CPU和内存配置生成，具体形式为：CDH_XCXG，例如对于创建CPU为1核，内存为1G大小的专用宿主机的实例，该参数应该为CDH_1C1G。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_type: Option<String>,
    /// 实例系统盘配置信息。若不指定该参数，则按照系统默认值进行分配。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub system_disk: Option<SystemDisk>,
    /// 实例数据盘配置信息。若不指定该参数，则默认不购买数据盘。支持购买的时候指定21块数据盘，其中最多包含1块LOCAL_BASIC数据盘或者LOCAL_SSD数据盘，最多包含20块CLOUD_BASIC数据盘、CLOUD_PREMIUM数据盘或者CLOUD_SSD数据盘，详情请参考
    /// 云硬盘使用限制 。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub data_disks: Option<Vec<DataDisk>>,
    /// 私有网络相关信息配置。通过该参数可以指定私有网络的ID，子网ID等信息。若不指定该参数，则默认使用基础网络。若在此参数中指定了私有网络IP，即表示每个实例的主网卡IP；同时，InstanceCount参数必须与私有网络IP的个数一致且不能大于20。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub virtual_private_cloud: Option<VirtualPrivateCloud>,
    /// 公网带宽相关信息设置。若不指定该参数，则默认公网带宽为0Mbps。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub internet_accessible: Option<InternetAccessible>,
    /// 购买实例数量。默认取值：1。指定购买实例的数量不能超过用户所能购买的剩余配额数量，具体配额相关限制详见 CVM实例购买限制 。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_count: Option<i64>,
    /// 实例显示名称。 不指定实例显示名称则默认显示‘未命名’。 购买多台实例，如果指定模式串 {R:x} ，表示生成数字 \[x, x+n-1\] ，其中 n 表示购买实例的数量，例如
    /// server_{R:3} ，购买1台时，实例显示名称为 server_3 ；购买2台时，实例显示名称分别为 server_3 ， server_4 。支持指定多个模式串 {R:x} 。
    /// 购买多台实例，如果不指定模式串，则在实例显示名称添加后缀 1、2...n ，其中 n 表示购买实例的数量，例如 server_ ，购买2台时，实例显示名称分别为 server_1 ，
    /// server_2 。 最多支持128个字符（包含模式串）。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_name: Option<String>,
    /// 实例登录设置。通过该参数可以设置实例的登录方式为密钥或保持镜像的原始登录设置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub login_settings: Option<LoginSettings>,
    /// 实例所属安全组。该参数可以通过调用 DescribeSecurityGroups 的返回值中的 SecurityGroupId
    /// 字段来获取。若不指定该参数，则绑定指定项目下的默认安全组，如默认安全组不存在则将自动创建。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub security_group_ids: Option<Vec<String>>,
    /// 增强服务。通过该参数可以指定是否开启云安全、云监控等服务。若不指定该参数，则默认公共镜像开启云监控、云安全服务；自定义镜像与镜像市场镜像默认不开启云监控，云安全服务，而使用镜像里保留的服务。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub enhanced_service: Option<EnhancedService>,
    /// 用于保证请求幂等性的字符串。该字符串由客户生成，需保证不同请求之间唯一，最大值不超过64个ASCII字符。若不指定该参数，则无法保证请求的幂等性。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub client_token: Option<String>,
    /// 云服务器的主机名。 点号（.）和短横线（-）不能作为 HostName 的首尾字符，不能连续使用。 Windows 实例：名字符长度为\[2,
    /// 15\]，允许字母（不限制大小写）、数字和短横线（-）组成，不支持点号（.），不能全是数字。 其他类型（Linux 等）实例：字符长度为\[2,
    /// 60\]，允许支持多个点号，点之间为一段，每段允许字母（不限制大小写）、数字和短横线（-）组成。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub host_name: Option<String>,
    /// 定时任务。通过该参数可以为实例指定定时任务，目前仅支持定时销毁。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub action_timer: Option<ActionTimer>,
    /// 置放群组id，仅支持指定一个。该参数可以通过调用 DescribeDisasterRecoverGroups 的返回值中的 DisasterRecoverGroupId 字段来获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub disaster_recover_group_ids: Option<Vec<String>>,
    /// 标签描述列表。通过指定该参数可以同时绑定标签到相应的资源实例，当前仅支持绑定标签到云服务器实例。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tag_specification: Option<Vec<TagSpecification>>,
    /// 实例的市场相关选项，如竞价实例相关参数，若指定实例的付费模式为竞价付费则该参数必传。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_market_options: Option<InstanceMarketOptionsRequest>,
    /// 提供给实例使用的用户数据，需要以 base64 方式编码，支持的最大数据大小为 16KB。关于获取此参数的详细介绍，请参阅 Windows 和 Linux 启动时运行命令。
    /// 敏感字段，受 [`SecretString`] 保护。
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "tencent_cloud_common::serialize_option_secret"
    )]
    #[builder(into)]
    pub user_data: Option<SecretString>,
    /// 是否只预检此次请求。 true：发送检查请求，不会创建实例。检查项包括是否填写了必需参数，请求格式，业务限制和云服务器库存。 如果检查不通过，则返回对应错误码；
    /// 如果检查通过，则返回RequestId. false（默认）：发送正常请求，通过检查后直接创建实例。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dry_run: Option<bool>,
    /// CAM角色名称。可通过 DescribeRoleList 接口返回值中的 RoleName 获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cam_role_name: Option<String>,
    /// 高性能计算集群ID。若创建的实例为高性能计算实例，需指定实例放置的集群，否则不可指定。该参数可以通过调用 DescribeHpcClusters 的返回值中的 HpcClusterId
    /// 字段来获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub hpc_cluster_id: Option<String>,
    /// 实例 计费类型 。 PREPAID：预付费，即包年包月 POSTPAID_BY_HOUR：按小时后付费 CDHPAID：独享子机（基于专用宿主机创建，宿主机部分的资源不收费）
    /// SPOTPAID：竞价付费 默认值：POSTPAID_BY_HOUR。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_charge_type: Option<String>,
    /// 预付费模式，即包年包月相关参数设置。通过该参数可以指定包年包月实例的购买时长、是否设置自动续费等属性。若指定实例的付费模式为预付费则该参数必传。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_charge_prepaid: Option<InstanceChargePrepaid>,
    /// 实例销毁保护标志，表示是否允许通过api接口删除实例。取值范围： TRUE：表示开启实例保护，不允许通过api接口删除实例 FALSE：表示关闭实例保护，允许通过api接口删除实例
    /// 默认取值：FALSE。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub disable_api_termination: Option<bool>,
    /// 实例是否开启巨型帧，取值范围： true：表示实例开启巨型帧，只有支持巨型帧的机型可设置为true。 false：表示实例关闭巨型帧，只有支持巨型帧的机型可设置为false。
    /// 支持巨型帧的实例规格： 实例规格
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub enable_jumbo_frame: Option<bool>,
    /// 标签描述列表。通过指定该参数可以绑定标签到实例启动模板。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub launch_template_tag_specification: Option<Vec<TagSpecification>>,
    /// 自定义metadata，支持创建 CVM 时添加自定义元数据键值对。 注：内测中 。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub metadata: Option<Metadata>,
    /// 只允许传递 Update 和 Replace 参数，在模板使用自定义 Metadata 且在 RunInstances 也传递 Metadata 时生效。默认采用 Replace。
    /// Update：设模板 t含本参数值为Update、 metadata=\[k1:v1, k2:v2\] ，则RunInstances（给metadata=\[k2:v3\]）+ t 创建的
    /// cvm 使用metadata=\[k1:v1, k2:v3\] Replace：模板 t含本参数值为Replace、 metadata=\[k1:v1, k2:v2\]
    /// ，则RunInstances（给metadata=\[k2:v3\]）+ t 创建的 cvm 使用metadata=\[k2:v3\] 注：内测中 。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub template_data_modify_action: Option<String>,
    /// 多网卡参数信息。 此功能仅部分地区灰度开放，如需使用 请提交工单咨询
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub network_interfaces: Option<Vec<NetworkInterfaces>>,
}

impl CreateLaunchTemplateRequest {
    /// 暴露实例自定义数据明文。
    ///
    /// **注意**：调用后不要将返回值长期保存或克隆到非 zeroize 容器中。
    pub fn user_data(&self) -> Option<&str> {
        expose_option_secret(&self.user_data)
    }
}

/// `CreateLaunchTemplateResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/66327>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateLaunchTemplateResponse {
    /// 当通过本接口来创建实例启动模板时会返回该参数，表示创建成功的实例启动模板 ID 。
    pub launch_template_id: Option<String>,
}

/// `CreateLaunchTemplateVersionRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/66326>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, GetClientToken)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateLaunchTemplateVersionRequest {
    /// 实例所在的位置。通过该参数可以指定实例所属可用区，所属项目，所属宿主机（在专用宿主机上创建子机时指定）等属性。
    #[builder(into)]
    pub placement: Placement,
    /// 启动模板ID，新版本将基于该实例启动模板ID创建。可通过 DescribeLaunchTemplates 接口返回值中的 LaunchTemplateId 获取。
    #[builder(into)]
    pub launch_template_id: String,
    /// 若给定，新实例启动模板将基于给定的版本号创建。若未指定则使用默认版本,可以通过 DescribeLaunchTemplateVersions 查询默认版本。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub launch_template_version: Option<i64>,
    /// 实例启动模板版本描述。长度为2~256个英文或中文字符，不指定该参数时默认为空字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub launch_template_version_description: Option<String>,
    /// 实例机型。不同实例机型指定了不同的资源规格。 对于付费模式为PREPAID或POSTPAID_BY_HOUR的实例创建，具体取值可通过调用接口
    /// DescribeInstanceTypeConfigs 来获得最新的规格表或参见 实例规格 描述。若不指定该参数，则系统将根据当前地域的资源售卖情况动态指定默认机型。
    /// 对于付费模式为CDHPAID的实例创建，该参数以"CDH_"为前缀，根据CPU和内存配置生成，具体形式为：CDH_XCXG，例如对于创建CPU为1核，内存为1G大小的专用宿主机的实例，该参数应该为CDH_1C1G。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_type: Option<String>,
    /// 指定有效的 镜像 ID，格式形如 img-xxx 。镜像类型分为四种： 公共镜像 自定义镜像 共享镜像 云镜像市场 可通过以下方式获取可用的镜像ID： 公共镜像 、 自定义镜像 、 共享镜像
    /// 的镜像ID可通过登录 控制台 查询； 云镜像市场 的镜像ID可通过 云市场 查询。 通过调用接口 DescribeImages
    /// ，传入InstanceType获取当前机型支持的镜像列表，取返回信息中的 ImageId 字段。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub image_id: Option<String>,
    /// 实例系统盘配置信息。若不指定该参数，则按照系统默认值进行分配。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub system_disk: Option<SystemDisk>,
    /// 实例数据盘配置信息。若不指定该参数，则默认不购买数据盘。支持购买的时候指定21块数据盘，其中最多包含1块LOCAL_BASIC数据盘或者LOCAL_SSD数据盘，最多包含20块CLOUD_BASIC数据盘、CLOUD_PREMIUM数据盘或者CLOUD_SSD数据盘。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub data_disks: Option<Vec<DataDisk>>,
    /// 私有网络相关信息配置。通过该参数可以指定私有网络的ID，子网ID等信息。若不指定该参数，则默认使用基础网络。若在此参数中指定了私有网络IP，即表示每个实例的主网卡IP；同时，InstanceCount参数必须与私有网络IP的个数一致且不能大于20。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub virtual_private_cloud: Option<VirtualPrivateCloud>,
    /// 公网带宽相关信息设置。若不指定该参数，则默认公网带宽为0Mbps。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub internet_accessible: Option<InternetAccessible>,
    /// 购买实例数量。具体配额相关限制详见 CVM实例购买限制 。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_count: Option<i64>,
    /// 实例显示名称。 不指定实例显示名称则默认显示‘未命名’。 购买多台实例，如果指定模式串 {R:x} ，表示生成数字 \[x, x+n-1\] ，其中 n 表示购买实例的数量，例如
    /// server_{R:3} ，购买1台时，实例显示名称为 server_3 ；购买2台时，实例显示名称分别为 server_3 ， server_4 。支持指定多个模式串 {R:x} 。
    /// 购买多台实例，如果不指定模式串，则在实例显示名称添加后缀 1、2...n ，其中 n 表示购买实例的数量，例如 server_ ，购买2台时，实例显示名称分别为 server_1 ，
    /// server_2 。 最多支持128个字符（包含模式串）。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_name: Option<String>,
    /// 实例登录设置。通过该参数可以设置实例的登录方式为密钥或保持镜像的原始登录设置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub login_settings: Option<LoginSettings>,
    /// 实例所属安全组。该参数可以通过调用 DescribeSecurityGroups 的返回值中的sgId字段来获取。若不指定该参数，则绑定默认安全组。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub security_group_ids: Option<Vec<String>>,
    /// 增强服务。通过该参数可以指定是否开启云安全、云监控等服务。若不指定该参数，则默认公共镜像开启云监控、云安全服务；自定义镜像与云镜像市场镜像默认不开启云监控，云安全服务，而使用镜像里保留的服务。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub enhanced_service: Option<EnhancedService>,
    /// 用于保证请求幂等性的字符串。该字符串由客户生成，需保证不同请求之间唯一，最大值不超过64个ASCII字符。若不指定该参数，则无法保证请求的幂等性。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub client_token: Option<String>,
    /// 云服务器的主机名。 点号（.）和短横线（-）不能作为 HostName 的首尾字符，不能连续使用。 Windows 实例：名字符长度为\[2,
    /// 15\]，允许字母（不限制大小写）、数字和短横线（-）组成，不支持点号（.），不能全是数字。 其他类型（Linux 等）实例：字符长度为\[2,
    /// 60\]，允许支持多个点号，点之间为一段，每段允许字母（不限制大小写）、数字和短横线（-）组成。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub host_name: Option<String>,
    /// 定时任务。通过该参数可以为实例指定定时任务，目前仅支持定时销毁。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub action_timer: Option<ActionTimer>,
    /// 置放群组id，仅支持指定一个。可使用 DescribeDisasterRecoverGroups 接口获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub disaster_recover_group_ids: Option<Vec<String>>,
    /// 标签描述列表。通过指定该参数可以同时绑定标签到相应的资源实例，当前仅支持绑定标签到云服务器实例。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tag_specification: Option<Vec<TagSpecification>>,
    /// 实例的市场相关选项，如竞价实例相关参数，若指定实例的付费模式为竞价付费则该参数必传。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_market_options: Option<InstanceMarketOptionsRequest>,
    /// 提供给实例使用的用户数据，需要以 base64 方式编码，支持的最大数据大小为 16KB。关于获取此参数的详细介绍，请参阅 Windows 和 Linux 启动时运行命令。
    /// 敏感字段，受 [`SecretString`] 保护。
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "tencent_cloud_common::serialize_option_secret"
    )]
    #[builder(into)]
    pub user_data: Option<SecretString>,
    /// 是否只预检此次请求。 true：发送检查请求，不会创建实例。检查项包括是否填写了必需参数，请求格式，业务限制和云服务器库存。 如果检查不通过，则返回对应错误码；
    /// 如果检查通过，则返回RequestId. false（默认）：发送正常请求，通过检查后直接创建实例。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dry_run: Option<bool>,
    /// CAM角色名称。可通过 DescribeRoleList 接口返回值中的 roleName 获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cam_role_name: Option<String>,
    /// 高性能计算集群ID。若创建的实例为高性能计算实例，需指定实例放置的集群，否则不可指定。该参数可以通过调用 DescribeHpcClusters 的返回值中的 HpcClusterId
    /// 字段来获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub hpc_cluster_id: Option<String>,
    /// 实例 计费类型 。 PREPAID：预付费，即包年包月 POSTPAID_BY_HOUR：按小时后付费 CDHPAID：独享子机（基于专用宿主机创建，宿主机部分的资源不收费）
    /// SPOTPAID：竞价付费 默认值：POSTPAID_BY_HOUR。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_charge_type: Option<String>,
    /// 预付费模式，即包年包月相关参数设置。通过该参数可以指定包年包月实例的购买时长、是否设置自动续费等属性。若指定实例的付费模式为预付费则该参数必传。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_charge_prepaid: Option<InstanceChargePrepaid>,
    /// 实例销毁保护标志，表示是否允许通过api接口删除实例。取值范围： TRUE：表示开启实例保护，不允许通过api接口删除实例 FALSE：表示关闭实例保护，允许通过api接口删除实例
    /// 默认取值：FALSE。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub disable_api_termination: Option<bool>,
    /// 实例是否开启巨型帧，取值范围： true：表示实例开启巨型帧，只有支持巨型帧的机型可设置为true。 false：表示实例关闭巨型帧，只有支持巨型帧的机型可设置为false。
    /// 支持巨型帧的实例规格： 实例规格
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub enable_jumbo_frame: Option<bool>,
    /// 自定义metadata，支持创建 CVM 时添加自定义元数据键值对。 注：内测中 。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub metadata: Option<Metadata>,
    /// 只允许传递 Update 和 Replace 参数，在模板使用自定义 Metadata 且在 RunInstances 也传递 Metadata 时生效。默认采用 Replace。
    /// Update：设模板 t含本参数值为Update、 metadata=\[k1:v1, k2:v2\] ，则RunInstances（给metadata=\[k2:v3\]）+ t 创建的
    /// cvm 使用metadata=\[k1:v1, k2:v3\] Replace：模板 t含本参数值为Replace、 metadata=\[k1:v1, k2:v2\]
    /// ，则RunInstances（给metadata=\[k2:v3\]）+ t 创建的 cvm 使用metadata=\[k2:v3\] 注：内测中 。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub template_data_modify_action: Option<String>,
    /// 多网卡参数信息。 此功能仅部分地区灰度开放，如需使用 请提交工单咨询
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub network_interfaces: Option<Vec<NetworkInterfaces>>,
}

impl CreateLaunchTemplateVersionRequest {
    /// 暴露实例自定义数据明文。
    ///
    /// **注意**：调用后不要将返回值长期保存或克隆到非 zeroize 容器中。
    pub fn user_data(&self) -> Option<&str> {
        expose_option_secret(&self.user_data)
    }
}

/// `CreateLaunchTemplateVersionResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/66326>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateLaunchTemplateVersionResponse {
    /// 新创建的实例启动模板版本号。
    pub launch_template_version_number: Option<i64>,
}

/// `DeleteLaunchTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/66325>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteLaunchTemplateRequest {
    /// 启动模板ID。可通过 [DescribeLaunchTemplates](https://cloud.tencent.com/document/api/213/66322) 接口返回值中的`LaunchTemplateId`获取。
    #[builder(into)]
    pub launch_template_id: String,
}

/// `DeleteLaunchTemplateVersionsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/66324>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteLaunchTemplateVersionsRequest {
    /// 启动模板ID。可通过 [DescribeLaunchTemplates](https://cloud.tencent.com/document/api/213/66322) 接口返回值中的`LaunchTemplateId`获取。
    #[builder(into)]
    pub launch_template_id: String,
    /// 实例启动模板版本列表。可通过 [DescribeLaunchTemplateVersions](https://cloud.tencent.com/document/api/213/66323) 接口返回值中的`LaunchTemplateVersion`获取。
    #[builder(into)]
    pub launch_template_versions: Vec<i64>,
}

/// `DescribeLaunchTemplateVersionsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/66323>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeLaunchTemplateVersionsRequest {
    /// 启动模板ID。
    #[builder(into)]
    pub launch_template_id: String,
    /// 实例启动模板列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub launch_template_versions: Option<Vec<u64>>,
    /// 通过范围指定版本时的最小版本号，默认为0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub min_version: Option<u64>,
    /// 通过范围指定版本时的最大版本号，默认为30。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub max_version: Option<u64>,
    /// 偏移量，默认为0。关于`Offset`的更进一步介绍请参考 API [简介](https://cloud.tencent.com/document/api/213/15688)中的相关小节。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 返回数量，默认为20，最大值为100。关于`Limit`的更进一步介绍请参考 API [简介](https://cloud.tencent.com/document/api/213/15688)中的相关小节。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 是否查询默认版本。默认值：false
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub default_version: Option<bool>,
}

/// `DescribeLaunchTemplateVersionsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/66323>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeLaunchTemplateVersionsResponse {
    /// 实例启动模板总数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 实例启动模板版本集合。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub launch_template_version_set: Vec<LaunchTemplateVersionInfo>,
}

/// `DescribeLaunchTemplatesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/66322>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeLaunchTemplatesRequest {
    /// 启动模板ID，一个或者多个启动模板ID。若未指定，则显示用户所有模板。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub launch_template_ids: Option<Vec<String>>,
    /// LaunchTemplateName 按照【 实例启动模板名称 】进行过滤。 类型：String 必选：否 tag-key 按照【 标签键 】进行过滤。 类型：String 必选：否
    /// tag-value 按照【 标签值 】进行过滤。 类型：String 必选：否 tag:tag-key 按照【 标签键值对 】进行过滤。tag-key使用具体的标签键进行替换。
    /// 类型：String 必选：否 每次请求的`Filters`的上限为10，`Filter.Values`的上限为5。参数不支持同时指定`LaunchTemplateIds`和`Filters`。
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

/// `DescribeLaunchTemplatesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/66322>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeLaunchTemplatesResponse {
    /// 符合条件的实例模板数量。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 实例详细信息列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub launch_template_set: Vec<LaunchTemplateInfo>,
}

/// 实例启动模板简要信息。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct LaunchTemplateInfo {
    /// 实例启动模版本号。
    pub latest_version_number: Option<u64>,
    /// 实例启动模板ID。
    pub launch_template_id: Option<String>,
    /// 实例启动模板名。
    pub launch_template_name: Option<String>,
    /// 实例启动模板默认版本号。
    pub default_version_number: Option<u64>,
    /// 实例启动模板包含的版本总数量。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub launch_template_version_count: u64,
    /// 创建该模板的用户UIN。
    pub created_by: Option<String>,
    /// 创建该模板的时间。
    pub creation_time: Option<String>,
}

/// 实例启动模板版本信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct LaunchTemplateVersionData {
    /// 实例所在的位置。
    pub placement: Option<Placement>,
    /// 实例机型。
    pub instance_type: Option<String>,
    /// 实例名称。
    pub instance_name: Option<String>,
    /// 实例计费模式。取值范围： `PREPAID`：表示预付费，即包年包月 `POSTPAID_BY_HOUR`：表示后付费，即按量计费
    /// `CDHPAID`：`专用宿主机`付费，即只对`专用宿主机`计费，不对`专用宿主机`上的实例计费。 `SPOTPAID`：表示竞价实例付费。
    pub instance_charge_type: Option<String>,
    /// 实例系统盘信息。
    pub system_disk: Option<SystemDisk>,
    /// 实例数据盘信息。只包含随实例购买的数据盘。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub data_disks: Vec<DataDisk>,
    /// 实例带宽信息。
    pub internet_accessible: Option<InternetAccessible>,
    /// 实例所属虚拟私有网络信息。
    pub virtual_private_cloud: Option<VirtualPrivateCloud>,
    /// 生产实例所使用的镜像`ID`。
    pub image_id: Option<String>,
    /// 实例所属安全组。该参数可以通过调用 [DescribeSecurityGroups](https://cloud.tencent.com/document/api/215/15808) 的返回值中的sgId字段来获取。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub security_group_ids: Vec<String>,
    /// 实例登录设置。目前只返回实例所关联的密钥。
    pub login_settings: Option<LoginSettings>,
    /// CAM角色名。
    pub cam_role_name: Option<String>,
    /// 高性能计算集群`ID`。
    pub hpc_cluster_id: Option<String>,
    /// 购买实例数量。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instance_count: u64,
    /// 增强服务。
    pub enhanced_service: Option<EnhancedService>,
    /// 提供给实例使用的用户数据，需要以 base64 方式编码，支持的最大数据大小为 16KB。
    /// 敏感字段，受 [`SecretString`] 保护。
    #[serde(serialize_with = "tencent_cloud_common::serialize_option_secret")]
    pub user_data: Option<SecretString>,
    /// 置放群组ID，仅支持指定一个。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub disaster_recover_group_ids: Vec<String>,
    /// 定时任务。通过该参数可以为实例指定定时任务，目前仅支持定时销毁。
    pub action_timer: Option<ActionTimer>,
    /// 实例的市场相关选项，如竞价实例相关参数，若指定实例的付费模式为竞价付费则该参数必传。
    pub instance_market_options: Option<InstanceMarketOptionsRequest>,
    /// 云服务器的主机名。
    pub host_name: Option<String>,
    /// 用于保证请求幂等性的字符串。
    pub client_token: Option<String>,
    /// 预付费模式，即包年包月相关参数设置。
    pub instance_charge_prepaid: Option<InstanceChargePrepaid>,
    /// 标签描述列表。通过指定该参数可以同时绑定标签到相应的云服务器、云硬盘实例。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tag_specification: Vec<TagSpecification>,
    /// 实例销毁保护标志，表示是否允许通过api接口删除实例。取值范围： true：表示开启实例保护，不允许通过api接口删除实例 false：表示关闭实例保护，允许通过api接口删除实例
    /// 默认取值：false。
    pub disable_api_termination: Option<bool>,
}

impl LaunchTemplateVersionData {
    /// 暴露实例自定义数据明文。
    ///
    /// **注意**：调用后不要将返回值长期保存或克隆到非 zeroize 容器中。
    pub fn user_data(&self) -> Option<&str> {
        expose_option_secret(&self.user_data)
    }
}

/// 实例启动模板版本集合
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct LaunchTemplateVersionInfo {
    /// 实例启动模板版本号。
    pub launch_template_version: Option<u64>,
    /// 实例启动模板版本数据详情。
    pub launch_template_version_data: Option<LaunchTemplateVersionData>,
    /// 实例启动模板版本创建时间。
    pub creation_time: Option<String>,
    /// 实例启动模板ID。
    pub launch_template_id: Option<String>,
    /// 是否为默认启动模板版本。
    pub is_default_version: Option<bool>,
    /// 实例启动模板版本描述信息。
    pub launch_template_version_description: Option<String>,
    /// 创建者的AppId。
    pub created_by: Option<String>,
}

/// `ModifyLaunchTemplateDefaultVersionRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/66321>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyLaunchTemplateDefaultVersionRequest {
    /// 启动模板ID。可通过 [DescribeLaunchTemplates](https://cloud.tencent.com/document/api/213/66322) 接口返回值中的`LaunchTemplateId `获取。
    #[builder(into)]
    pub launch_template_id: String,
    /// 待设置的默认版本号。可通过 [DescribeLaunchTemplateVersions](https://cloud.tencent.com/document/api/213/66323) 接口返回值中的`LaunchTemplateVersion`获取。
    #[builder(into)]
    pub default_version: i64,
}
