//! 安全组相关接口的请求、响应与数据类型。

use bon::Builder;
use serde::{Deserialize, Serialize};

/// 安全组入站规则
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Inbound {
    /// 策略，`ACCEPT` 或者 `DROP`。
    pub action: Option<String>,
    /// 来源 IP 或 IP 段，例如 `192.168.0.0/16`。
    pub cidr_ip: Option<String>,
    /// 端口。示例值：`ALL`
    pub port_range: Option<String>,
    /// 网络协议，支持 UDP、TCP 等。示例值：`ALL`
    pub ip_protocol: Option<String>,
    /// 规则限定的方向，进站规则为 `INPUT`。
    pub dir: Option<String>,
    /// 地址模块。
    pub address_module: Option<String>,
    /// 规则 ID，嵌套安全组的规则 ID。
    pub id: Option<String>,
    /// 规则描述。示例值：`放通内网`
    pub desc: Option<String>,
}

/// 安全组出站规则
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Outbound {
    /// 策略，`ACCEPT` 或者 `DROP`。
    pub action: Option<String>,
    /// 目的 IP 或 IP 段，例如 `172.16.0.0/12`。
    pub cidr_ip: Option<String>,
    /// 端口或者端口范围。示例值：`ALL`
    pub port_range: Option<String>,
    /// 网络协议，支持 UDP、TCP 等。示例值：`ALL`
    pub ip_protocol: Option<String>,
    /// 规则限定的方向，出站规则为 `OUTPUT`。
    pub dir: Option<String>,
    /// 地址模块。
    pub address_module: Option<String>,
    /// 规则描述。示例值：`放通内网`
    pub desc: Option<String>,
}

/// 安全组详情
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SecurityGroup {
    /// 项目 ID。示例值：`0`
    pub project_id: Option<u64>,
    /// 创建时间，时间格式：`yyyy-mm-dd hh:mm:ss`。
    pub create_time: Option<String>,
    /// 入站规则。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub inbound: Vec<Inbound>,
    /// 出站规则。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub outbound: Vec<Outbound>,
    /// 安全组 ID。
    pub security_group_id: Option<String>,
    /// 安全组名称。
    pub security_group_name: Option<String>,
    /// 安全组备注。
    pub security_group_remark: Option<String>,
}

/// `AssociateSecurityGroups` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15852>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct AssociateSecurityGroupsRequest {
    /// 安全组 ID。可通过 `DescribeDBSecurityGroups` 接口获取。
    #[builder(into)]
    pub security_group_id: String,
    /// 实例 ID 列表，一个或者多个实例 ID 组成的数组。可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub instance_ids: Vec<String>,
    /// 当传入只读实例 ID 时，默认操作的是对应只读组的安全组。如果需要操作只读实例 ID 的安全组，
    /// 需要将该入参置为 `true`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub for_readonly_instance: Option<bool>,
}

/// `DescribeDBSecurityGroups` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15854>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDBSecurityGroupsRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv` 或者 `cdbro-c1nl9rpv`，与云数据库控制台页面中显示的实例 ID 相同。
    #[builder(into)]
    pub instance_id: String,
    /// 该值默认为 `false`，表示当传入只读实例 ID 时，查询操作的是对应只读组的安全组。
    /// 如果需要操作只读实例 ID 的安全组，需要将该入参置为 `true`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub for_readonly_instance: Option<bool>,
    /// 变更集群版实例只读组时，`instance_id` 传实例 ID，需要额外指定该参数表示操作只读组。
    /// 如果操作读写节点则不需指定该参数。示例值：`cdb-xxx/readonly`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub op_resource_id: Option<String>,
}

/// `DescribeDBSecurityGroups` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15854>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDBSecurityGroupsResponse {
    /// 安全组详情。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub groups: Vec<SecurityGroup>,
}

/// `DescribeProjectSecurityGroups` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15850>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeProjectSecurityGroupsRequest {
    /// 项目 ID。可通过 `DescribeProjects` 接口获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub project_id: Option<u64>,
}

/// `DescribeProjectSecurityGroups` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15850>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeProjectSecurityGroupsResponse {
    /// 安全组详情。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub groups: Vec<SecurityGroup>,
    /// 安全组规则数量。
    pub total_count: Option<u64>,
}

/// `DisassociateSecurityGroups` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15851>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DisassociateSecurityGroupsRequest {
    /// 安全组 ID。可通过 `DescribeDBSecurityGroups` 接口获取。
    #[builder(into)]
    pub security_group_id: String,
    /// 实例 ID 列表，一个或者多个实例 ID 组成的数组。可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub instance_ids: Vec<String>,
    /// 当传入只读实例 ID 时，默认操作的是对应只读组的安全组。如果需要操作只读实例 ID 的安全组，
    /// 需要将该入参置为 `true`，默认为 `false`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub for_readonly_instance: Option<bool>,
}

/// `ModifyDBInstanceSecurityGroups` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15853>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyDBInstanceSecurityGroupsRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv` 或者 `cdbro-c1nl9rpv`，与云数据库控制台页面中显示的实例 ID 相同。
    #[builder(into)]
    pub instance_id: String,
    /// 要修改的安全组 ID 列表，一个或者多个安全组 ID 组成的数组。
    /// 可通过 `DescribeDBSecurityGroups` 接口获取。输入的安全组 ID 数组无长度限制。
    ///
    /// 注意：该入参会全量替换存量已有集合，非增量更新。修改需传入预期的全量集合。
    #[builder(into)]
    pub security_group_ids: Vec<String>,
    /// 当传入只读实例 ID 时，默认操作的是对应只读组的安全组。如果需要操作只读实例 ID 的安全组，
    /// 需要将该入参置为 `true`，默认为 `false`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub for_readonly_instance: Option<bool>,
    /// 变更云盘版实例只读组时，`instance_id` 传实例 ID，需要额外指定该参数表示操作只读组。
    /// 如果操作读写节点则不需指定该参数。示例值：`cdb-xxx/readonly`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub op_resource_id: Option<String>,
}
