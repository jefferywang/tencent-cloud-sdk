//! AI 对话相关接口的请求、响应与数据类型。

use bon::Builder;
use serde::{Deserialize, Serialize};

/// `ChatCompletions` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/130043>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ChatCompletionsRequest {
    /// 功能名称。`text2sql`：智能生成检索分析语句；`text2insight`：智能分析日志洞察问题根因。
    #[builder(into)]
    pub model: String,
    /// 聊天上下文信息，按对话时间从旧到新排列。
    ///
    /// 长度最多为 11（5 轮历史会话 + 用户新提问），超出会丢弃旧会话数据。`user` 和 `assistant`
    /// 需交替出现，以 `user` 提问开始、`user` 提问结束，内容不能为空。
    #[builder(into)]
    pub messages: Vec<Message>,
    /// 流式调用开关，默认为 `false`（非流式）。
    ///
    /// 通常无需设置：流式调用请使用 [`crate::ClsClient::chat_completions_stream`]，SDK 会自动设为 `true`。
    /// 设为 `true` 后调用 [`crate::ClsClient::chat_completions`] 会返回参数错误。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub stream: Option<bool>,
    /// 额外元数据信息，如 `topic_id`、`topic_region`。
    ///
    /// 不传时将无法根据日志主题索引生成准确的检索语句，可能造成结果不准确。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub metadata: Option<Vec<MetadataItem>>,
}

/// `ChatCompletions` 返回数据
///
/// 非流式调用时为完整结果，内容在 [`Choice::message`]；流式调用时为一段增量数据，内容在 [`Choice::delta`]。
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/130043>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ChatCompletionsResponse {
    /// Unix 时间戳，单位：秒。
    pub created: Option<i64>,
    /// Token 统计信息。
    pub usage: Option<ChatUsage>,
    /// 本次请求的 ID。
    pub id: Option<String>,
    /// 回复内容。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub choices: Vec<Choice>,
    /// 功能名称。`text2sql`：智能生成检索分析语句；`text2insight`：智能分析日志洞察问题根因。
    pub model: Option<String>,
}

/// 会话内容
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Message {
    /// 角色。`user`：用户；`assistant`：AI 助手。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub role: Option<String>,
    /// 文本内容。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub content: Option<String>,
    /// 思维链内容，用于展示模型思考过程，仅深度思考模式可用。
    ///
    /// 仅作为输出参数返回，进行多轮对话时无需传入。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub reasoning_content: Option<String>,
    /// 模型生成的工具调用，仅支持输出参数返回。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tool_calls: Option<Vec<ToolCall>>,
}

/// 元数据项
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MetadataItem {
    /// 元数据标签键，如 `topic_region`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub key: Option<String>,
    /// 元数据标签值，如 `ap-guangzhou`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub value: Option<String>,
}

/// Token 消耗量
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ChatUsage {
    /// 输入 token 数。
    pub prompt_tokens: Option<u64>,
    /// 输出 token 数。
    pub completion_tokens: Option<u64>,
    /// 总 token 数。
    pub total_tokens: Option<u64>,
}

/// 返回的回复
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Choice {
    /// 结束标志位。
    ///
    /// - `stop`：输出正常结束
    /// - `sensitive`：安全审核未通过
    /// - `tool_calls`：标识函数调用
    pub finish_reason: Option<String>,
    /// 增量返回值，流式调用时使用该字段。
    pub delta: Option<Delta>,
    /// 返回值，非流式调用时使用该字段。
    pub message: Option<Message>,
    /// 索引值，流式调用时使用该字段。
    pub index: Option<u64>,
}

/// 流式调用返回的增量内容
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Delta {
    /// 角色。`user`：用户；`assistant`：AI 助手。
    pub role: Option<String>,
    /// 内容详情。
    pub content: Option<String>,
    /// 思维链内容，用于展示模型思考过程，仅深度思考模式可用。
    pub reasoning_content: Option<String>,
    /// 模型生成的工具调用。
    ///
    /// 对于每一次的输出值，应以 ID 为标识对类型、名称、参数字段进行合并。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tool_calls: Vec<ToolCall>,
}

/// 模型生成的工具调用
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ToolCall {
    /// 工具调用 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub id: Option<String>,
    /// 工具调用类型，当前只支持 `function`。
    #[serde(rename = "Type", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub r#type: Option<String>,
    /// 具体的函数调用。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub function: Option<ToolCallFunction>,
    /// 索引值。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub index: Option<u64>,
    /// 模型返回的思考签名，执行工具后需在后续请求中原样回传。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub thought_signature: Option<String>,
}

/// 具体的函数调用
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ToolCallFunction {
    /// 函数名称。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 函数参数，一般为 JSON 字符串。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub arguments: Option<String>,
}
