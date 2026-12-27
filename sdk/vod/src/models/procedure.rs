//! 任务流相关接口 — 请求 / 响应与相关数据类型。

use bon::Builder;
use serde::{Deserialize, Serialize};

use super::common::SortBy;
use super::process::{
    AiAnalysisTaskInput, AiContentReviewTaskInput, AiRecognitionTaskInput,
    ImportMediaKnowledgeTaskInput, MediaProcessTaskInput,
};

/// 任务流模板音视频审核输入参数类型。
///
/// 被如下接口引用：CreateProcedureTemplate, DescribeProcedureTemplates, ResetProcedureTemplate。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ProcedureReviewAudioVideoTaskInput {
    /// 审核模板。示例值：`10`
    pub definition: Option<u64>,
    /// 审核的内容，可选值：`Media`（原始音视频）、`Cover`（封面）。不填或填空数组时，默认为审核 Media。示例值：`["Media","Cover"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub review_contents: Vec<String>,
}

/// 微信小程序发布任务类型
///
/// 被如下接口引用：DescribeProcedureTemplates。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct WechatMiniProgramPublishTaskInput {
    /// 发布视频所对应的转码模板 ID，为 0 代表原始视频。示例值：`10001`
    pub source_definition: Option<u64>,
}

/// 任务流模板详情
///
/// 被如下接口引用：DescribeProcedureTemplates。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ProcedureTemplate {
    /// 任务流名字。示例值：`MyProcedureName`
    pub name: Option<String>,
    /// 任务流模板类型，取值范围：`Preset`（系统预置任务流模板）、`Custom`（用户自定义任务流模板）。示例值：`Custom`
    pub r#type: Option<String>,
    /// 模板描述信息，长度限制：256 个字符。示例值：`示例模板`
    pub comment: Option<String>,
    /// 视频处理类型任务参数。注意：此字段可能返回 null，表示取不到有效值。
    pub media_process_task: Option<MediaProcessTaskInput>,
    /// AI 智能审核类型任务参数。该参数用于发起旧版审核，不建议使用。推荐使用 ReviewAudioVideoTask 参数发起审核。注意：此字段可能返回 null，表示取不到有效值。
    pub ai_content_review_task: Option<AiContentReviewTaskInput>,
    /// AI 智能内容分析类型任务参数。注意：此字段可能返回 null，表示取不到有效值。
    pub ai_analysis_task: Option<AiAnalysisTaskInput>,
    /// AI 内容识别类型任务参数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub ai_recognition_task_set: Vec<AiRecognitionTaskInput>,
    /// 微信小程序发布任务参数。注意：此字段可能返回 null，表示取不到有效值。
    pub mini_program_publish_task: Option<WechatMiniProgramPublishTaskInput>,
    /// 音视频审核类型任务参数。注意：此字段可能返回 null，表示取不到有效值。
    pub review_audio_video_task: Option<ProcedureReviewAudioVideoTaskInput>,
    /// 导入智能媒资知识库任务参数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub import_media_knowledge_task_set: Vec<ImportMediaKnowledgeTaskInput>,
    /// 模板创建时间，使用 ISO 日期格式。示例值：`2023-09-08T02:23:29Z`
    pub create_time: Option<String>,
    /// 模板最后修改时间，使用 ISO 日期格式。示例值：`2023-09-08T02:23:29Z`
    pub update_time: Option<String>,
}

/// `CreateProcedureTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/33897>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateProcedureTemplateRequest {
    /// 任务流名字（支持中文，不超过20个字）。示例值：`我的一个任务流`
    #[builder(into)]
    pub name: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 模板描述信息，长度限制：256 个字符。示例值：`test template`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub comment: Option<String>,
    /// 视频处理类型任务参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media_process_task: Option<MediaProcessTaskInput>,
    /// AI 内容审核类型任务参数。该参数用于发起旧版审核，不建议使用。推荐使用 ReviewAudioVideoTask 参数发起审核。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ai_content_review_task: Option<AiContentReviewTaskInput>,
    /// AI 内容分析类型任务参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ai_analysis_task: Option<AiAnalysisTaskInput>,
    /// AI 内容识别类型任务参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ai_recognition_task_set: Option<Vec<AiRecognitionTaskInput>>,
    /// 音视频审核类型任务参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub review_audio_video_task: Option<ProcedureReviewAudioVideoTaskInput>,
    /// 导入智能媒资知识库任务参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub import_media_knowledge_task_set: Option<Vec<ImportMediaKnowledgeTaskInput>>,
}

/// `DescribeProcedureTemplatesRequest` 请求参数
///
/// 本接口支持通过 `Offset` / `Limit` 分页拉取任务流模板列表。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/33895>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeProcedureTemplatesRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 任务流模板名字过滤条件，数组长度限制：100。示例值：`["我的任务流A"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub names: Option<Vec<String>>,
    /// 任务流模板类型过滤条件，可选值：`Preset`（系统预置任务流模板）、`Custom`（用户自定义任务流模板）。示例值：`Custom`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub r#type: Option<String>,
    /// 分页偏移量，默认值：0。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 返回记录条数，默认值：10，最大值：100。示例值：`10`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 指定字段对返回结果进行升序或者降序。Sort.Field 目前只支持 `CreateTime`。Sort.Order 为 `desc`（降序）或者 `asc`（升序）。当前仅支持排序字段为 CreateTime。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sort_by: Option<Vec<SortBy>>,
}

/// `DescribeProcedureTemplatesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/33895>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeProcedureTemplatesResponse {
    /// 符合过滤条件的记录总数。示例值：`1`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 任务流模板详情列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub procedure_template_set: Vec<ProcedureTemplate>,
}

/// `ResetProcedureTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/33894>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ResetProcedureTemplateRequest {
    /// 任务流名字。示例值：`我的一个任务流`
    #[builder(into)]
    pub name: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1500000001`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 模板描述信息，长度限制：256 个字符。示例值：`我的模板`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub comment: Option<String>,
    /// 视频处理类型任务参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media_process_task: Option<MediaProcessTaskInput>,
    /// AI 智能内容审核类型任务参数。该参数用于发起旧版审核，不建议使用。推荐使用 ReviewAudioVideoTask 参数发起审核。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ai_content_review_task: Option<AiContentReviewTaskInput>,
    /// AI 智能内容分析类型任务参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ai_analysis_task: Option<AiAnalysisTaskInput>,
    /// AI 内容识别类型任务参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ai_recognition_task_set: Option<Vec<AiRecognitionTaskInput>>,
    /// 音视频审核类型任务参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub review_audio_video_task: Option<ProcedureReviewAudioVideoTaskInput>,
    /// 导入智能媒资知识库任务参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub import_media_knowledge_task_set: Option<Vec<ImportMediaKnowledgeTaskInput>>,
}

/// `DeleteProcedureTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/33896>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteProcedureTemplateRequest {
    /// 任务流名字。示例值：`我的一个任务流`
    #[builder(into)]
    pub name: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}
