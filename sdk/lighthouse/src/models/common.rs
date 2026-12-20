//! 跨接口分组共享的数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use serde::{Deserialize, Serialize};

/// 描述了镜像信息。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Blueprint {
    /// 镜像 ID ，是 Blueprint 的唯一标识。
    pub blueprint_id: Option<String>,
    /// 镜像对外展示标题。
    pub display_title: Option<String>,
    /// 镜像对外展示版本。
    pub display_version: Option<String>,
    /// 镜像描述信息。
    pub description: Option<String>,
    /// 操作系统名称。
    pub os_name: Option<String>,
    /// 操作系统平台。
    pub platform: Option<String>,
    /// 操作系统平台类型，如 LINUX_UNIX、WINDOWS。
    pub platform_type: Option<String>,
    /// 镜像类型，如 APP_OS（应用镜像）, PURE_OS（系统镜像）, DOCKER（容器）, PRIVATE（私有镜像）, SHARED（共享镜像）,
    /// GAME_PORTAL（游戏专区镜像）。
    pub blueprint_type: Option<String>,
    /// 镜像图片 URL。
    pub image_url: Option<String>,
    /// 镜像所需系统盘大小，单位 GB。
    pub required_system_disk_size: Option<i64>,
    /// 镜像状态。 可选值：
    /// NORMAL（正常）、SYNCING（同步中）、OFFLINE（下线）、CREATEFAILED（创建失败）、SYNCING_FAILED（目的地域同步失败）、ISOLATING（隔离中）、ISOLATED（已隔离）、DELETING（删除中）、DESTROYING（销毁中）。
    pub blueprint_state: Option<String>,
    /// 创建时间。按照 ISO8601 标准表示，并且使用 UTC 时间。 格式为： YYYY-MM-DDThh:mm:ssZ。
    pub created_time: Option<String>,
    /// 镜像名称。
    pub blueprint_name: Option<String>,
    /// 镜像是否支持自动化助手。
    pub support_automation_tools: Option<bool>,
    /// 镜像所需内存大小, 单位: GB
    pub required_memory_size: Option<i64>,
    /// CVM镜像共享到轻量应用服务器轻量应用服务器后的CVM镜像ID。
    pub image_id: Option<String>,
    /// 官方网站Url。
    pub community_url: Option<String>,
    /// 指导文章Url。
    pub guide_url: Option<String>,
    /// 镜像关联使用场景Id列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub scene_id_set: Vec<String>,
    /// Docker版本号。
    pub docker_version: Option<String>,
    /// 镜像是否已共享。
    pub blueprint_shared: Option<bool>,
    /// 镜像绑定的标签列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tags: Vec<Tag>,
}

/// 套餐信息。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Bundle {
    /// 套餐 ID。
    pub bundle_id: Option<String>,
    /// 内存大小，单位 GB。
    pub memory: Option<i64>,
    /// 系统盘类型。 取值范围： CLOUD_SSD：SSD 云硬盘 CLOUD_PREMIUM：高性能云硬盘
    pub system_disk_type: Option<String>,
    /// 系统盘大小。单位GB。
    pub system_disk_size: Option<i64>,
    /// 每月网络流量，单位 GB。
    pub monthly_traffic: Option<i64>,
    /// 是否支持 Linux/Unix 平台。
    pub support_linux_unix_platform: Option<bool>,
    /// 是否支持 Windows 平台。
    pub support_windows_platform: Option<bool>,
    /// 套餐当前单位价格信息。
    pub price: Option<Price>,
    /// CPU 核数。
    pub cpu: Option<i64>,
    /// 峰值带宽，单位 Mbps。
    pub internet_max_bandwidth_out: Option<u64>,
    /// 网络计费类型。
    pub internet_charge_type: Option<String>,
    /// 套餐售卖状态,取值:‘AVAILABLE’(可用) , ‘SOLD_OUT’(售罄)
    pub bundle_sales_state: Option<String>,
    /// 套餐类型。 取值范围： GENERAL_BUNDLE：通用型 STORAGE_BUNDLE：存储型 ENTERPRISE_BUNDLE：企业型 EXCLUSIVE_BUNDLE：专属型
    /// BEFAST_BUNDLE：蜂驰型 STARTER_BUNDLE：入门型 CAREFREE_BUNDLE：无忧型 RAZOR_SPEED_BUNDLE：锐驰型
    pub bundle_type: Option<String>,
    /// 套餐类型描述信息。
    pub bundle_type_description: Option<String>,
    /// 套餐展示标签. 取值范围: "ACTIVITY": 活动套餐, "NORMAL": 普通套餐 "CAREFREE": 无忧套餐
    pub bundle_display_label: Option<String>,
    /// 流量是否无上限。
    pub traffic_unlimited: Option<bool>,
}

/// 容器环境变量
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ContainerEnv {
    /// 环境变量Key
    #[builder(into)]
    pub key: Option<String>,
    /// 环境变量值
    #[builder(into)]
    pub value: Option<String>,
}

/// 限制操作。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DeniedAction {
    /// 限制操作名。
    pub action: Option<String>,
    /// 限制操作消息码。
    pub code: Option<String>,
    /// 限制操作消息。
    pub message: Option<String>,
}

/// 计费项目明细。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DetailPrice {
    /// 描述计费项目名称，目前取值 "DiskSpace"代表云硬盘空间收费项。 "DiskBackupQuota"代表数据盘备份点配额收费项。 "Instance"代表实例收费项。
    /// "SystemDiskBackupQuota"代表系统盘备份点配额收费项。
    pub price_name: Option<String>,
    /// 计费项维度单价。 单位：元
    pub origin_unit_price: Option<f64>,
    /// 计费项维度总价。 单位：元
    pub original_price: Option<f64>,
    /// 计费项维度折扣。
    pub discount: Option<f64>,
    /// 计费项维度折后总价。 单位：元
    pub discount_price: Option<f64>,
}

/// 套餐折扣详情（仅用于控制台调用询价相关接口返回）。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DiscountDetail {
    /// 计费时长。
    pub time_span: Option<i64>,
    /// 时间单位。 取值为： m – 月 d – 日
    pub time_unit: Option<String>,
    /// 总价。 单位：元
    pub total_cost: Option<f64>,
    /// 折后总价。 单位：元
    pub real_total_cost: Option<f64>,
    /// 折扣。
    pub discount: Option<f64>,
    /// 具体折扣详情。
    pub policy_detail: Option<PolicyDetail>,
}

/// Docker容器创建时的配置
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DockerContainerConfiguration {
    /// 容器镜像地址
    #[builder(into)]
    pub container_image: Option<String>,
    /// 容器名称
    #[builder(into)]
    pub container_name: Option<String>,
    /// 环境变量列表
    #[builder(into)]
    pub envs: Option<Vec<ContainerEnv>>,
    /// 容器端口主机端口映射列表
    #[builder(into)]
    pub publish_ports: Option<Vec<DockerContainerPublishPort>>,
    /// 容器加载本地卷列表
    #[builder(into)]
    pub volumes: Option<Vec<DockerContainerVolume>>,
    /// 运行的命令
    #[builder(into)]
    pub command: Option<String>,
    /// 容器重启策略。 – no -默认策略，在容器退出时不重启容器 – on-failure -在容器非正常退出时（退出状态非0），才会重启容器 – on-failure:3
    /// -在容器非正常退出时重启容器，最多重启3次 – always -在容器退出时总是重启容器
    #[builder(into)]
    pub restart_policy: Option<String>,
}

/// Docker容器映射的端口
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DockerContainerPublishPort {
    /// 主机端口
    #[builder(into)]
    pub host_port: Option<i64>,
    /// 容器端口
    #[builder(into)]
    pub container_port: Option<i64>,
    /// 对外绑定IP，默认0.0.0.0
    #[builder(into)]
    pub ip: Option<String>,
    /// 协议，默认tcp，支持tcp/udp/sctp
    #[builder(into)]
    pub protocol: Option<String>,
}

/// Docker容器挂载卷
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DockerContainerVolume {
    /// 容器路径
    #[builder(into)]
    pub container_path: Option<String>,
    /// 主机路径
    #[builder(into)]
    pub host_path: Option<String>,
}

/// 描述键值对过滤器，用于条件过滤查询。例如过滤名称等 – 若存在多个`Filter`时，`Filter`间的关系为逻辑与（`AND`）关系。 –
/// 若同一个`Filter`存在多个`Values`，同一`Filter`下`Values`间的关系为逻辑或（`OR`）关系。
/// 以DescribeInstances接口的`Filter`为例。若我们需要查询实例名称（`instance-name`）为test 并且
/// 实例内网IP（`private-ip-address`）为10.10.10.10的实例时，可如下实现：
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
    /// 购买实例的时长，单位：月。 – 创建实例时，取值范围：1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 24, 36, 48, 60。 –
    /// 续费实例时，取值范围：1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 24, 36。
    #[builder(into)]
    pub period: Option<i64>,
    /// 自动续费标识。取值范围： NOTIFY_AND_AUTO_RENEW：通知过期且自动续费 NOTIFY_AND_MANUAL_RENEW：通知过期不自动续费，用户需要手动续费
    /// DISABLE_NOTIFY_AND_MANUAL_RENEW：不自动续费，且不通知
    /// 默认取值：NOTIFY_AND_MANUAL_RENEW。若该参数指定为NOTIFY_AND_AUTO_RENEW，在账户余额充足的情况下，实例到期后将按月自动续费。
    #[builder(into)]
    pub renew_flag: Option<String>,
}

/// 关于Lighthouse Instance实例的价格信息。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InstancePrice {
    /// 套餐单价原价。 单位：元
    pub original_bundle_price: Option<f64>,
    /// 原价。 单位：元
    pub original_price: Option<f64>,
    /// 折扣。
    pub discount: Option<f64>,
    /// 折后价。 单位：元
    pub discount_price: Option<f64>,
    /// 价格货币单位。取值范围CNY:人民币。USD:美元。
    pub currency: Option<String>,
    /// 计费项目明细。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub detail_prices: Vec<DetailPrice>,
}

/// 折扣详情信息。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PolicyDetail {
    /// 用户折扣。
    pub user_discount: Option<f64>,
    /// 公共折扣。
    pub common_discount: Option<f64>,
    /// 最终折扣。
    pub final_discount: Option<f64>,
    /// 活动折扣。取值为null，表示无有效值，即没有折扣。
    pub activity_discount: Option<f64>,
    /// 折扣类型。 user：用户折扣; common：官网折扣; activity：活动折扣。 取值为null，表示无有效值，即没有折扣。
    pub discount_type: Option<String>,
}

/// 价格信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Price {
    /// 实例价格。
    pub instance_price: Option<InstancePrice>,
}

/// 标签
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
