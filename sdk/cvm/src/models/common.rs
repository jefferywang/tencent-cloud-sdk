//! 跨接口分组共享的数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Serialize};

pub(crate) fn expose_option_secret(secret: &Option<SecretString>) -> Option<&str> {
    secret.as_ref().map(ExposeSecret::expose_secret)
}

/// 定时任务
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ActionTimer {
    /// 定时器动作，目前仅支持销毁一个值：TerminateInstances。
    #[builder(into)]
    pub timer_action: Option<String>,
    /// 执行时间，按照ISO8601标准表示，并且使用UTC时间。格式为 YYYY-MM-DDThh:mm:ssZ。例如 2018-05-29T11:26:40Z，执行时间必须大于当前时间5分钟。
    #[builder(into)]
    pub action_time: Option<String>,
    /// 扩展数据。仅做出参使用。
    #[builder(into)]
    pub externals: Option<Externals>,
    /// 定时器ID。仅做出参使用。
    #[builder(into)]
    pub action_timer_id: Option<String>,
    /// 定时器状态，仅做出参使用。取值范围： UNDO：未执行 DOING：正在执行 DONE：执行完成。
    #[builder(into)]
    pub status: Option<String>,
    /// 定时器对应的实例ID。仅做出参使用。
    #[builder(into)]
    pub instance_id: Option<String>,
}

/// 描述了数据盘的信息
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DataDisk {
    /// 数据盘大小，单位：GiB。最小调整步长为10GiB，不同数据盘类型取值范围不同，具体限制详见：[存储概述](https://cloud.tencent.com/document/product/213/4952)。默认值为0，表示不购买数据盘。更多限制详见产品文档。
    #[builder(into)]
    pub disk_size: Option<i64>,
    /// 数据盘类型。数据盘类型限制详见[存储概述](https://cloud.tencent.com/document/product/213/4952)。取值范围： LOCAL_BASIC：本地硬盘 LOCAL_SSD：本地SSD硬盘
    /// LOCAL_NVME：本地NVME硬盘，与InstanceType强相关，不支持指定 LOCAL_PRO：本地HDD硬盘，与InstanceType强相关，不支持指定
    /// CLOUD_BASIC：普通云硬盘 CLOUD_PREMIUM：高性能云硬盘 CLOUD_SSD：SSD云硬盘 CLOUD_HSSD：增强型SSD云硬盘
    /// CLOUD_TSSD：极速型SSD云硬盘 CLOUD_BSSD：通用型SSD云硬盘 默认取值：LOCAL_BASIC 该参数对`ResizeInstanceDisk`接口无效。
    #[builder(into)]
    pub disk_type: Option<String>,
    /// 数据盘ID。 该参数目前仅用于`DescribeInstances`等查询类接口的返回参数，不可用于`RunInstances`等写接口的入参。
    #[builder(into)]
    pub disk_id: Option<String>,
    /// 数据盘是否随子机销毁。取值范围： true：子机销毁时，销毁数据盘，只支持按小时后付费云盘 false：子机销毁时，保留数据盘 默认取值：true 该参数目前仅用于
    /// `RunInstances` 接口。
    #[builder(into)]
    pub delete_with_instance: Option<bool>,
    /// 数据盘快照ID。选择的数据盘快照大小需小于数据盘大小。
    #[builder(into)]
    pub snapshot_id: Option<String>,
    /// 数据盘是否加密。取值范围： true：加密 false：不加密 默认取值：false 该参数目前仅用于 `RunInstances` 接口。
    #[builder(into)]
    pub encrypt: Option<bool>,
    /// 自定义CMK对应的ID，取值为UUID或者类似kms-abcd1234。用于加密云盘。 该参数目前仅用于 `RunInstances` 接口。
    #[builder(into)]
    pub kms_key_id: Option<String>,
    /// 云硬盘性能，单位：MiB/s。使用此参数可给云硬盘购买额外的性能。 当前仅支持极速型云盘（CLOUD_TSSD）和增强型SSD云硬盘（CLOUD_HSSD）
    #[builder(into)]
    pub throughput_performance: Option<i64>,
    /// 所属的独享集群ID。
    #[builder(into)]
    pub cdc_id: Option<String>,
    /// 突发性能 注：内测中。
    #[builder(into)]
    pub burst_performance: Option<bool>,
    /// 磁盘名称，长度不超过128 个字符。
    #[builder(into)]
    pub disk_name: Option<String>,
}

/// 描述了实例的增强服务启用情况与其设置，如云安全，云监控等实例 Agent
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct EnhancedService {
    /// 开启云安全服务。若不指定该参数，则默认开启云安全服务。
    #[builder(into)]
    pub security_service: Option<RunSecurityServiceEnabled>,
    /// 开启云监控服务。若不指定该参数，则默认开启云监控服务。
    #[builder(into)]
    pub monitor_service: Option<RunMonitorServiceEnabled>,
    /// 开启云自动化助手服务（TencentCloud Automation Tools，TAT）。若不指定该参数，则公共镜像默认开启云自动化助手服务，其他镜像默认不开启云自动化助手服务。
    #[builder(into)]
    pub automation_service: Option<RunAutomationServiceEnabled>,
}

/// 扩展数据
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Externals {
    /// 释放地址
    #[builder(into)]
    pub release_address: Option<bool>,
    /// 不支持的网络类型，取值范围： BASIC：基础网络 VPC1.0：私有网络VPC1.0
    #[builder(into)]
    pub unsupport_networks: Option<Vec<String>>,
    /// HDD本地存储属性
    #[builder(into)]
    pub storage_block_attr: Option<StorageBlock>,
}

/// 描述键值对过滤器，用于条件过滤查询。例如过滤ID、名称、状态等 – 若存在多个`Filter`时，`Filter`间的关系为逻辑与（`AND`）关系。 –
/// 若同一个`Filter`存在多个`Values`，同一`Filter`下`Values`间的关系为逻辑或（`OR`）关系。 以
/// DescribeInstances接口的`Filter`为例。若我们需要查询可用区（`zone`）为广州六区 并且
/// 实例计费模式（`instance-charge-type`）为包年包月 或者 按量计费的实例时，可如下实现：
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Filter {
    /// 需要过滤的字段。
    #[builder(into)]
    pub name: Option<String>,
    /// 字段的过滤值。
    #[builder(into)]
    pub values: Option<Vec<String>>,
}

/// 描述了实例的计费模式
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InstanceChargePrepaid {
    /// 购买实例的时长，单位：月。取值范围：1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 24, 36, 48, 60。
    #[builder(into)]
    pub period: Option<i64>,
    /// 自动续费标识。取值范围： NOTIFY_AND_AUTO_RENEW：通知过期且自动续费 NOTIFY_AND_MANUAL_RENEW：通知过期不自动续费
    /// DISABLE_NOTIFY_AND_MANUAL_RENEW：不通知过期不自动续费
    /// 默认取值：NOTIFY_AND_MANUAL_RENEW。若该参数指定为NOTIFY_AND_AUTO_RENEW，在账户余额充足的情况下，实例到期后将按月自动续费。
    #[builder(into)]
    pub renew_flag: Option<String>,
}

/// `InstanceMarketOptionsRequest` 请求参数
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct InstanceMarketOptionsRequest {
    /// 竞价相关选项
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub spot_options: Option<SpotMarketOptions>,
    /// 市场选项类型，当前只支持取值：spot
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub market_type: Option<String>,
}

/// 描述了实例的主网卡公网可访问性，声明了实例的公网使用计费模式，最大带宽等
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InternetAccessible {
    /// 网络计费类型。取值范围： BANDWIDTH_PREPAID：预付费按带宽结算 TRAFFIC_POSTPAID_BY_HOUR：流量按小时后付费
    /// BANDWIDTH_POSTPAID_BY_HOUR：带宽按小时后付费 BANDWIDTH_PACKAGE：带宽包用户
    /// 默认取值：非带宽包用户默认与子机付费类型保持一致，比如子机付费类型为预付费，网络计费类型默认为预付费；子机付费类型为后付费，网络计费类型默认为后付费。
    #[builder(into)]
    pub internet_charge_type: Option<String>,
    /// 公网出带宽上限，单位：Mbps。默认值：0Mbps。不同机型带宽上限范围不一致，具体限制详见[购买网络带宽](https://cloud.tencent.com/document/product/213/12523)。
    #[builder(into)]
    pub internet_max_bandwidth_out: Option<i64>,
    /// 是否分配公网IP。取值范围： true：表示分配公网IP false：表示不分配公网IP
    /// 当公网带宽大于0Mbps时，可自由选择开通与否，默认开通公网IP；当公网带宽为0，则不允许分配公网IP。该参数仅在RunInstances接口中作为入参使用。
    #[builder(into)]
    pub public_ip_assigned: Option<bool>,
    /// 带宽包ID。可通过[ DescribeBandwidthPackages ](https://cloud.tencent.com/document/api/215/19209)接口返回值中的`BandwidthPackageId`获取。该参数仅在RunInstances接口中作为入参使用。
    #[builder(into)]
    pub bandwidth_package_id: Option<String>,
    /// 线路类型。各种线路类型及支持地区详情可参考：[EIP 的 IP 地址类型](https://cloud.tencent.com/document/product/1199/41646)。默认值：BGP。 BGP：常规 BGP 线路 已开通静态单线IP白名单的用户，可选值： CMCC：中国移动 CTCC：中国电信
    /// CUCC：中国联通 注意：仅部分地域支持静态单线IP。
    #[builder(into)]
    pub internet_service_provider: Option<String>,
    /// 公网 IP 类型。 WanIP：普通公网IP。 HighQualityEIP：精品 IP。仅新加坡和中国香港支持精品IP。 AntiDDoSEIP：高防
    /// IP。仅部分地域支持高防IP，详情可见[弹性公网IP产品概述](https://cloud.tencent.com/document/product/1199/41646)。 如需为资源分配公网IPv4地址，请指定公网IPv4地址类型。 此功能仅部分地区灰度开放，如需使用[请提交工单咨询](https://console.cloud.tencent.com/workorder/category)
    #[builder(into)]
    #[serde(rename = "IPv4AddressType")]
    pub ipv4_address_type: Option<String>,
    /// 弹性公网 IPv6 类型。 EIPv6：弹性公网 IPv6。 HighQualityEIPv6：精品 IPv6。仅中国香港支持精品IPv6。
    /// 如需为资源分配IPv6地址，请指定弹性公网IPv6类型。 此功能仅部分地区灰度开放，如需使用[请提交工单咨询](https://console.cloud.tencent.com/workorder/category)
    #[builder(into)]
    #[serde(rename = "IPv6AddressType")]
    pub ipv6_address_type: Option<String>,
    /// 高防包唯一ID，申请高防IP时，该字段必传。
    #[builder(into)]
    #[serde(rename = "AntiDDoSPackageId")]
    pub anti_ddos_package_id: Option<String>,
}

/// 描述了单项的价格信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ItemPrice {
    /// 后续合计费用的原价，后付费模式使用，单位：元。 如返回了其他时间区间项，如UnitPriceSecondStep，则本项代表时间区间在(0,
    /// 96)小时；若未返回其他时间区间项，则本项代表全时段，即(0, ∞)小时
    pub unit_price: Option<f64>,
    /// 后续计价单元，后付费模式使用，可取值范围：
    /// HOUR：表示计价单元是按每小时来计算。当前涉及该计价单元的场景有：实例按小时后付费（POSTPAID_BY_HOUR）、带宽按小时后付费（BANDWIDTH_POSTPAID_BY_HOUR）：
    /// GB：表示计价单元是按每GB来计算。当前涉及该计价单元的场景有：流量按小时后付费（TRAFFIC_POSTPAID_BY_HOUR）。
    pub charge_unit: Option<String>,
    /// 预支合计费用的原价，预付费模式使用，单位：元。
    pub original_price: Option<f64>,
    /// 预支合计费用的折扣价，预付费模式使用，单位：元。
    pub discount_price: Option<f64>,
    /// 折扣，如20.0代表2折。
    pub discount: Option<f64>,
    /// 后续合计费用的折扣价，后付费模式使用，单位：元 如返回了其他时间区间项，如UnitPriceDiscountSecondStep，则本项代表时间区间在(0,
    /// 96)小时；若未返回其他时间区间项，则本项代表全时段，即(0, ∞)小时
    pub unit_price_discount: Option<f64>,
    /// 使用时间区间在(96, 360)小时的后续合计费用的原价，后付费模式使用，单位：元。
    pub unit_price_second_step: Option<f64>,
    /// 使用时间区间在(96, 360)小时的后续合计费用的折扣价，后付费模式使用，单位：元
    pub unit_price_discount_second_step: Option<f64>,
    /// 使用时间区间在(360, ∞)小时的后续合计费用的原价，后付费模式使用，单位：元。
    pub unit_price_third_step: Option<f64>,
    /// 使用时间区间在(360, ∞)小时的后续合计费用的折扣价，后付费模式使用，单位：元
    pub unit_price_discount_third_step: Option<f64>,
    /// 预支三年合计费用的原价，预付费模式使用，单位：元。
    pub original_price_three_year: Option<f64>,
    /// 预支三年合计费用的折扣价，预付费模式使用，单位：元。
    pub discount_price_three_year: Option<f64>,
    /// 预支三年应用的折扣，如20.0代表2折。
    pub discount_three_year: Option<f64>,
    /// 预支五年合计费用的原价，预付费模式使用，单位：元。
    pub original_price_five_year: Option<f64>,
    /// 预支五年合计费用的折扣价，预付费模式使用，单位：元。
    pub discount_price_five_year: Option<f64>,
    /// 预支五年应用的折扣，如20.0代表2折。
    pub discount_five_year: Option<f64>,
    /// 预支一年合计费用的原价，预付费模式使用，单位：元。
    pub original_price_one_year: Option<f64>,
    /// 预支一年合计费用的折扣价，预付费模式使用，单位：元。
    pub discount_price_one_year: Option<f64>,
    /// 预支一年应用的折扣，如20.0代表2折。
    pub discount_one_year: Option<f64>,
}

/// 描述了实例登录相关配置与信息。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct LoginSettings {
    /// 实例登录密码。不同操作系统类型密码复杂度限制不一样，具体如下： Linux实例密码必须8到30位，至少包括两项\[a-z\]，\[A-Z\]、\[0-9\] 和 \[( ) \` ~
    /// ! @ # $ % ^ & – = | { } \[ \] : ; ' , . ? / \]中的特殊符号。
    /// Windows实例密码必须12到30位，至少包括三项\[a-z\]，\[A-Z\]，\[0-9\] 和 \[( ) \` ~ ! @ # $ % ^ & – = | { } \[ \]
    /// : ; ' , . ? /\]中的特殊符号。 若不指定该参数，则由系统随机生成密码，并通过站内信方式通知到用户。
    /// 敏感字段，受 [`SecretString`] 保护。
    #[serde(serialize_with = "tencent_cloud_common::serialize_option_secret")]
    #[builder(into)]
    pub password: Option<SecretString>,
    /// 密钥ID列表。关联密钥后，就可以通过对应的私钥来访问实例；KeyId可通过接口[DescribeKeyPairs](https://cloud.tencent.com/document/api/213/15699)获取，密钥与密码不能同时指定，同时Windows操作系统不支持指定密钥。
    #[builder(into)]
    pub key_ids: Option<Vec<String>>,
    /// 保持镜像的原始设置。该参数与Password或KeyIds.N不能同时指定。只有使用自定义镜像、共享镜像或外部导入镜像创建实例时才能指定该参数为true。取值范围：
    /// true：表示保持镜像的登录设置 false：表示不保持镜像的登录设置 默认取值：false。
    #[builder(into)]
    pub keep_image_login: Option<String>,
}

impl LoginSettings {
    /// 暴露实例登录密码明文。
    ///
    /// **注意**：调用后不要将返回值长期保存或克隆到非 zeroize 容器中。
    pub fn password(&self) -> Option<&str> {
        expose_option_secret(&self.password)
    }
}

/// 自定义metadata
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Metadata {
    /// 自定义metadata键值对列表。
    #[builder(into)]
    pub items: Option<Vec<MetadataItem>>,
}

/// 自定义metadata key和value
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MetadataItem {
    /// 自定义metadata键，由大写字母（A-Z）、小写字母（a-z）、数字（0-9）、下划线（_）或连字符（-）组成，大小上限为128 字节。
    #[builder(into)]
    pub key: Option<String>,
    /// 自定义metadata值，大小上限为256 KB。
    #[builder(into)]
    pub value: Option<String>,
}

/// 创建实例时的网卡配置信息，包含主网卡和辅助网卡的VPC、子网、IP分配等网络参数。请注意此参数与VirtualPrivateCloud互斥，即使用NetworkInterfaces后请勿再填充VirtualPrivateCloud结构体。
/// 此功能仅部分地区灰度开放，如需使用请提交工单咨询
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct NetworkInterfaces {
    /// 表示是主网卡还是辅助网卡。注意：枚举值要全部大写； NetworkInterfaces数组中必须要有PRIMARY ，且PRIMARY只能存在一个，SECONDARY可以存在多个。 枚举值：
    /// PRIMARY： 主网卡 SECONDARY： 辅助网卡
    #[builder(into)]
    pub interface_type: Option<String>,
    /// 私有网络ID，形如 vpc-xxx 。有效的VpcId可通过登录 控制台 查询；也可以调用接口 DescribeVpcs ，从接口返回中的 VpcId
    /// 字段获取。若在创建子机时VpcId与SubnetId同时传入 DEFAULT ，则强制使用默认vpc网络。
    #[builder(into)]
    pub vpc_id: Option<String>,
    /// 私有网络子网ID，形如 subnet-xxx 。有效的私有网络子网ID可通过登录 控制台 查询；也可以调用接口 DescribeSubnets ，从接口返回中的 SubnetId
    /// 字段获取。若在创建子机时SubnetId与VpcId同时传入 DEFAULT ，则强制使用默认vpc网络。
    #[builder(into)]
    pub subnet_id: Option<String>,
    /// 此字段是必填字段，表示每张网卡自动分配私有网卡IP个数。注意：不允许客户同时指定ip且动态分配ip。 取值范围：\[1, 50\]
    #[builder(into)]
    pub private_ipv4_address_count: Option<i64>,
    /// 指定存量的网卡ID用于绑定。只对辅助网卡生效，主网卡的生成采用既有流程。注：客户手动指定已有弹性网卡时，相关接口InstanceCount必须为1。主网卡不支持指定。
    #[builder(into)]
    pub network_interface_id: Option<String>,
    /// 实例所属安全组。该参数可以通过调用 DescribeSecurityGroups 的返回值中的 SecurityGroupId
    /// 字段来获取。若不指定该参数，则绑定指定项目下的默认安全组，如默认安全组不存在则将自动创建。 每个用户在每个地域每个项目下最多可设置50个安全组。
    #[builder(into)]
    pub security_group_ids: Option<Vec<String>>,
    /// 是否随CVM删除绑定的弹性网卡，参数只对辅助网卡生效。默认保留辅助网卡兼容当前线上行为。该参数放置在主网卡上不生效，主网卡会随着CVM一同销毁。 默认值： false
    #[builder(into)]
    pub delete_with_instance: Option<bool>,
}

/// 描述了实例的抽象位置，包括其所在的可用区，所属的项目，宿主机（仅专用宿主机产品可用），母机IP，专有预扣资源等
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Placement {
    /// 实例所属的可用区名称。该参数可以通过调用 [DescribeZones](https://cloud.tencent.com/document/product/213/15707) 的返回值中的Zone字段来获取。
    #[builder(into)]
    pub zone: Option<String>,
    /// 实例所属项目ID。该参数可以通过调用 [DescribeProject](https://cloud.tencent.com/document/api/651/78725) 的返回值中的 `ProjectId` 字段来获取。默认取值0，表示默认项目。
    #[builder(into)]
    pub project_id: Option<i64>,
    /// 实例所属的专用宿主机ID列表，仅用于入参。如果您有购买专用宿主机并且指定了该参数，则您购买的实例就会随机的部署在这些专用宿主机上。该参数可以通过调用 [DescribeHosts](https://cloud.tencent.com/document/api/213/16474) 的返回值中的 `HostId`
    /// 字段来获取。
    #[builder(into)]
    pub host_ids: Option<Vec<String>>,
    /// 实例所属的专用宿主机ID，仅用于出参。
    #[builder(into)]
    pub host_id: Option<String>,
    /// 专有资源预扣策略。取值范围： ResourcePool：使用实例资源池进行资源预扣
    #[builder(into)]
    pub dedicated_resource_pack_tenancy: Option<String>,
    /// 专有预扣资源ID列表。形如：rpp-7eumgm3l。通过指定专有预扣资源创建实例时，必须同时指定匹配的DedicatedResourcePackTenancy。
    #[builder(into)]
    pub dedicated_resource_pack_ids: Option<Vec<String>>,
    /// 实例所属的实例资源池机架ID，仅用于出参。
    #[builder(into)]
    pub rack_id: Option<String>,
}

/// 价格
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Price {
    /// 描述了实例价格。
    pub instance_price: Option<ItemPrice>,
    /// 描述了网络价格。
    pub bandwidth_price: Option<ItemPrice>,
}

/// 描述了 “云自动化助手” 服务相关的信息
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RunAutomationServiceEnabled {
    /// 是否开启云自动化助手。取值范围： true：表示开启云自动化助手服务 false：表示不开启云自动化助手服务 默认取值：false。
    #[builder(into)]
    pub enabled: Option<bool>,
}

/// 描述了 “云监控” 服务相关的信息
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RunMonitorServiceEnabled {
    /// 是否开启[云监控](/document/product/248)服务。取值范围： true：表示开启云监控服务 false：表示不开启云监控服务 默认取值：true。
    #[builder(into)]
    pub enabled: Option<bool>,
}

/// 描述了 “云安全” 服务相关的信息
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RunSecurityServiceEnabled {
    /// 是否开启[云安全](/document/product/296)服务。取值范围： true：表示开启云安全服务 false：表示不开启云安全服务 默认取值：true。
    #[builder(into)]
    pub enabled: Option<bool>,
}

/// 竞价相关选项
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SpotMarketOptions {
    /// 竞价出价
    #[builder(into)]
    pub max_price: Option<String>,
    /// 竞价请求类型，当前仅支持类型：one-time
    #[builder(into)]
    pub spot_instance_type: Option<String>,
}

/// HDD的本地存储信息
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct StorageBlock {
    /// HDD本地存储类型，值为：LOCAL_PRO.
    pub r#type: Option<String>,
    /// HDD本地存储的最小容量。单位：GiB。
    #[builder(into)]
    pub min_size: Option<i64>,
    /// HDD本地存储的最大容量。单位：GiB。
    #[builder(into)]
    pub max_size: Option<i64>,
}

/// 描述了操作系统所在块设备即系统盘的信息
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SystemDisk {
    /// 系统盘类型。系统盘类型限制详见 存储概述 。取值范围： LOCAL_BASIC：本地硬盘 LOCAL_SSD：本地SSD硬盘 CLOUD_BASIC：普通云硬盘
    /// CLOUD_SSD：SSD云硬盘 CLOUD_PREMIUM：高性能云硬盘 CLOUD_BSSD：通用型SSD云硬盘 CLOUD_HSSD：增强型SSD云硬盘
    /// CLOUD_TSSD：极速型SSD云硬盘 默认取值：当前有库存的硬盘类型。
    #[builder(into)]
    pub disk_type: Option<String>,
    /// 系统盘ID。 该参数目前仅用于 DescribeInstances 等查询类接口的返回参数，不可用于 RunInstances 等写接口的入参。
    #[builder(into)]
    pub disk_id: Option<String>,
    /// 系统盘大小，单位：GiB。默认值为 50
    #[builder(into)]
    pub disk_size: Option<i64>,
    /// 所属的独享集群ID。
    #[builder(into)]
    pub cdc_id: Option<String>,
    /// 磁盘名称，长度不超过128 个字符。
    #[builder(into)]
    pub disk_name: Option<String>,
    /// 系统盘是否加密。取值范围：true：加密false：不加密默认取值：false该参数目前仅用于 RunInstances 接口。当前参数灰度中。
    #[builder(into)]
    pub encrypt: Option<bool>,
    /// 自定义CMK对应的ID，取值为UUID或者类似kms-abcd1234。用于加密云盘。该参数目前仅用于 RunInstances 接口。当前参数灰度中。
    #[builder(into)]
    pub kms_key_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Tag {
    /// 标签键
    #[builder(into)]
    pub key: Option<String>,
    /// 标签值
    #[builder(into)]
    pub value: Option<String>,
}

/// 创建资源实例时同时绑定的标签对说明
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TagSpecification {
    /// 标签绑定的资源类型，云服务器为“instance”，专用宿主机为“host”，镜像为“image”，密钥为“keypair”，置放群组为“ps”，高性能计算集群为“hpc”。
    #[builder(into)]
    pub resource_type: Option<String>,
    /// 标签对列表
    #[builder(into)]
    pub tags: Option<Vec<Tag>>,
}

/// 描述了主网卡VPC相关信息，包括子网，IP信息等
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct VirtualPrivateCloud {
    /// 私有网络ID，形如 vpc-xxx 。有效的VpcId可通过登录 控制台 查询；也可以调用接口 DescribeVpcs ，从接口返回中的 VpcId
    /// 字段获取。若在创建子机时VpcId与SubnetId同时传入 DEFAULT ，则强制使用默认vpc网络。
    #[builder(into)]
    pub vpc_id: Option<String>,
    /// 私有网络子网ID，形如 subnet-xxx 。有效的私有网络子网ID可通过登录 控制台 查询；也可以调用接口 DescribeSubnets ，从接口返回中的 SubnetId
    /// 字段获取。若在创建子机时SubnetId与VpcId同时传入 DEFAULT ，则强制使用默认vpc网络。
    #[builder(into)]
    pub subnet_id: Option<String>,
    /// 是否用作公网网关。公网网关只有在实例拥有公网IP以及处于私有网络下时才能正常使用。取值范围： true：表示用作公网网关 false：表示不作为公网网关 默认取值：false。
    #[builder(into)]
    pub as_vpc_gateway: Option<bool>,
    /// 私有网络子网 IP 数组，在创建实例、修改实例vpc属性操作中可使用此参数。当前仅批量创建多台实例时支持传入相同子网的多个 IP。
    #[builder(into)]
    pub private_ip_addresses: Option<Vec<String>>,
    /// 为弹性网卡指定随机生成的 IPv6 地址数量。
    #[builder(into)]
    pub ipv6_address_count: Option<u64>,
}
