//! MCP相关接口 — 请求 / 响应与相关数据类型。

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// `CreateMcpServerRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/122838>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateMcpServerRequest {
    /// 实例ID。可通过[DescribeInstances](https://cloud.tencent.com/document/api/1207/47573)接口返回值中的InstanceId获取。
    #[builder(into)]
    pub instance_id: String,
    /// MCP Server名称。最大长度：64
    #[builder(into)]
    pub name: String,
    /// Base64编码后的MCP Server启动命令。最大长度：2048
    #[builder(into)]
    pub command: String,
    /// MCP Server备注。最大长度：2048
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub description: Option<String>,
    /// MCP Server环境变量。最大长度：10
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub envs: Option<Vec<McpServerEnv>>,
    /// 传输类型。枚举值如下： STREAMABLE_HTTP：HTTP协议的流式传输方式。未传传输类型字段时，默认创建此类型的MCP Server SSE：Server-Sent
    /// Events，服务器发送事件
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub transport_type: Option<String>,
}

/// `CreateMcpServerResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/122838>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateMcpServerResponse {
    /// MCP Server ID。
    pub mcp_server_id: Option<String>,
}

/// `DescribeMcpServerTemplatesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/123433>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeMcpServerTemplatesRequest {
    /// 过滤器列表。 name-description 按照MCP Server模板名称或描述进行过滤（支持模糊匹配）。 类型：String 必选：否 每次请求的 Filters 的上限为
    /// 10，Filter.Values 的上限为 5。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
    /// 返回数量，默认为 20，最大值为 100。关于`Limit`的更进一步介绍请参考 API [简介](https://cloud.tencent.com/document/product/1207/47578)中的相关小节。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 偏移量，默认为 0。关于`Offset`的更进一步介绍请参考 API [简介](https://cloud.tencent.com/document/product/1207/47578)中的相关小节。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
}

/// `DescribeMcpServerTemplatesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/123433>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeMcpServerTemplatesResponse {
    /// MCP Server模板列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub mcp_server_template_set: Vec<McpServerTemplate>,
    /// 符合条件的MCP Server模板数量。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
}

/// `DescribeMcpServersRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/122837>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeMcpServersRequest {
    /// 实例ID。可通过[DescribeInstances](https://cloud.tencent.com/document/api/1207/47573)接口返回值中的InstanceId获取。
    #[builder(into)]
    pub instance_id: String,
    /// MCP Server ID列表。列表为空时此条件不生效。最大长度：10
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub mcp_server_ids: Option<Vec<String>>,
    /// 返回数量，默认为 20，最大值为 100。关于`Limit`的更进一步介绍请参考 API [简介](https://cloud.tencent.com/document/product/1207/47578)中的相关小节。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 偏移量，默认为 0。关于`Offset`的更进一步介绍请参考 API [简介](https://cloud.tencent.com/document/product/1207/47578)中的相关小节。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
}

/// `DescribeMcpServersResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/122837>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeMcpServersResponse {
    /// MCP Server列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub mcp_server_set: Vec<McpServer>,
    /// 符合条件的MCP Server数量。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 实例 ID。
    pub instance_id: Option<String>,
    /// 实例名称。
    pub instance_name: Option<String>,
}

/// MCP Server信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct McpServer {
    /// MCP Server ID
    pub mcp_server_id: Option<String>,
    /// MCP Server名称。最大长度：64
    pub name: Option<String>,
    /// MCP Server类型。枚举值如下： PUBLIC_PACKAGE：公共包安装 AGENT_GENERATED：AI生成
    pub mcp_server_type: Option<String>,
    /// MCP Server图标地址
    pub icon_url: Option<String>,
    /// Base64编码后的MCP Server启动命令。最大长度：2048
    pub command: Option<String>,
    /// MCP Server状态。枚举值如下： PENDING：表示创建中 LAUNCH_FAILED：表示创建失败 RUNNING：表示运行中 STOPPED：表示关闭 STARTING：表示开启中
    /// STOPPING：表示关闭中 RESTARTING：表示重启中 REMOVING：表示删除中 UNKNOWN：表示未知 ENV_ERROR：表示环境错误
    pub state: Option<String>,
    /// MCP Server访问地址。传输类型 TransportType 为 STREAMABLE_HTTP 时以 /mcp结尾，为 SSE 时以 /sse结尾。
    pub server_url: Option<String>,
    /// MCP Server配置
    pub config: Option<String>,
    /// MCP Server备注
    pub description: Option<String>,
    /// MCP Server创建时间。按照 ISO8601 标准表示，并且使用 UTC 时间。 格式为： YYYY-MM-DDThh:mm:ssZ。
    pub created_time: Option<String>,
    /// MCP Server修改时间。按照 ISO8601 标准表示，并且使用 UTC 时间。 格式为： YYYY-MM-DDThh:mm:ssZ。
    pub updated_time: Option<String>,
    /// MCP Server环境变量
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub env_set: Vec<McpServerEnv>,
    /// 传输类型。枚举值如下： STREAMABLE_HTTP：HTTP协议的流式传输方式 SSE：Server-Sent Events，服务器发送事件
    pub transport_type: Option<String>,
}

/// MCP Server环境变量
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct McpServerEnv {
    /// MCP Server的环境变量键。最大长度：128
    #[builder(into)]
    pub key: Option<String>,
    /// MCP Server的环境变量值。最大长度：1024。该字段可能存储密钥，出参时将固定返回“**********”，避免明文泄露。
    #[builder(into)]
    pub value: Option<String>,
}

/// MCP Server 模板
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct McpServerTemplate {
    /// MCP Server名称
    pub name: Option<String>,
    /// Base64编码之后的MCP Server启动命令。
    pub command: Option<String>,
    /// 描述
    pub description: Option<String>,
    /// MCP Server图标地址
    pub icon_url: Option<String>,
    /// MCP Server社区地址
    pub community_url: Option<String>,
    /// MCP Server关联的开发平台地址或开放平台地址
    pub platform_url: Option<String>,
    /// MCP Server环境变量
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub env_set: Vec<McpServerTemplateEnv>,
}

/// MCP Server 模板环境变量
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct McpServerTemplateEnv {
    /// MCP Server模板的环境变量键
    pub key: Option<String>,
    /// MCP Server模板的环境变量值
    pub value: Option<String>,
}

/// `ModifyMcpServerRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/122836>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyMcpServerRequest {
    /// 实例ID。可以通过[DescribeInstances](https://cloud.tencent.com/document/api/1207/47573)接口返回值中的InstanceId获取。
    #[builder(into)]
    pub instance_id: String,
    /// MCP Server ID。可以通[DescribeMcpServers](https://cloud.tencent.com/document/product/1207/122837)接口返回值中的McpServerId获取。
    #[builder(into)]
    pub mcp_server_id: String,
    /// MCP Server名称。最大长度：64
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// Base64编码后的MCP Server启动命令。最大长度：2048
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub command: Option<String>,
    /// MCP Server备注。最大长度：2048
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub description: Option<String>,
    /// MCP Server环境变量。最大长度：10。用于完整替换MCP Server的环境变量。当该字段为空时，系统将清除当前所有环境变量。若无需修改环境变量，请勿传递该字段。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub envs: Option<Vec<McpServerEnv>>,
    /// 传输类型。枚举值如下： STREAMABLE_HTTP：HTTP协议的流式传输方式 SSE：Server-Sent Events，服务器发送事件
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub transport_type: Option<String>,
}

/// `RemoveMcpServersRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/122835>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct RemoveMcpServersRequest {
    /// 实例ID。可以通过[DescribeInstances](https://cloud.tencent.com/document/api/1207/47573)接口返回值中的InstanceId获取。
    #[builder(into)]
    pub instance_id: String,
    /// MCP Server ID列表。可通过DescribeMcpServers接口返回值中的McpServerId获取。最大长度：10
    #[builder(into)]
    pub mcp_server_ids: Vec<String>,
}

/// `RestartMcpServersRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/122834>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct RestartMcpServersRequest {
    /// 实例 ID。可通过[DescribeInstances](https://cloud.tencent.com/document/api/1207/47573)接口返回值中的InstanceId获取。
    #[builder(into)]
    pub instance_id: String,
    /// MCP Server ID列表。可通过DescribeMcpServers接口返回值中的McpServerId获取。最大长度：10
    #[builder(into)]
    pub mcp_server_ids: Vec<String>,
}

/// `StartMcpServersRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/122833>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct StartMcpServersRequest {
    /// 实例 ID。可通过[DescribeInstances](https://cloud.tencent.com/document/api/1207/47573)接口返回值中的InstanceId获取。
    #[builder(into)]
    pub instance_id: String,
    /// MCP Server ID列表。可通过DescribeMcpServers接口返回值中的McpServerId获取。最大长度：10
    #[builder(into)]
    pub mcp_server_ids: Vec<String>,
}

/// `StopMcpServersRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/122832>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct StopMcpServersRequest {
    /// 实例 ID。可通过[DescribeInstances](https://cloud.tencent.com/document/api/1207/47573)接口返回值中的InstanceId获取。
    #[builder(into)]
    pub instance_id: String,
    /// MCP Server ID列表。可通过DescribeMcpServers接口返回值中的McpServerId获取。最大长度：10
    #[builder(into)]
    pub mcp_server_ids: Vec<String>,
}
