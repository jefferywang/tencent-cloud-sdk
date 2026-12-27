//! 事件通知相关接口 — 请求 / 响应与相关数据类型。

use bon::Builder;
use secrecy::SecretString;
use serde::{Deserialize, Serialize};

use super::aigc::*;
use super::common::expose_option_secret;
use super::task::*;

/// 事件通知内容，其中，TranscodeCompleteEvent、ConcatCompleteEvent、ClipCompleteEvent、CreateImageSpriteCompleteEvent、SnapshotByTimeOffsetCompleteEvent 为兼容 2017 版接口发起任务的事件通知。
///
/// 被如下接口引用：PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct EventContent {
    /// 事件句柄，调用方必须调用 ConfirmEvents 来确认消息已经收到，确认有效时间 30 秒。失效后，事件可重新被获取。示例值：`14253**42576`
    pub event_handle: Option<String>,
    /// 支持事件类型：`NewFileUpload`、`ProcedureStateChanged`、`FileDeleted`、`RestoreMediaComplete`、`PullComplete`、`EditMediaComplete`、`SplitMediaComplete`、`ComposeMediaComplete`、`WechatMiniProgramPublishComplete`、`RemoveWatermark`、`RebuildMediaComplete`、`ReviewAudioVideoComplete`、`ExtractTraceWatermarkComplete`、`ExtractCopyRightWatermarkComplete`、`DescribeFileAttributesComplete`、`QualityInspectComplete`、`QualityEnhanceComplete`、`PersistenceComplete`、`ComplexAdaptiveDynamicStreamingComplete`、`ProcessMediaByMPSComplete`、`AigcImageTaskComplete`、`AigcVideoTaskComplete`、`AigcHunyuan3DTaskComplete`、`DescribeAigcFaceInfoAsyncComplete`。兼容 2017 版的事件类型：`TranscodeComplete`、`ConcatComplete`、`ClipComplete`、`CreateImageSpriteComplete`、`CreateSnapshotByTimeOffsetComplete`。
    pub event_type: Option<String>,
    /// 视频上传完成事件，当事件类型为 NewFileUpload 时有效。注意：此字段可能返回 null，表示取不到有效值。
    pub file_upload_event: Option<FileUploadTask>,
    /// 任务流状态变更事件，当事件类型为 ProcedureStateChanged 时有效。注意：此字段可能返回 null，表示取不到有效值。
    pub procedure_state_change_event: Option<ProcedureTask>,
    /// 文件删除事件，当事件类型为 FileDeleted 时有效。注意：此字段可能返回 null，表示取不到有效值。
    pub file_delete_event: Option<FileDeleteTask>,
    /// 视频转拉完成事件，当事件类型为 PullComplete 时有效。注意：此字段可能返回 null，表示取不到有效值。
    pub pull_complete_event: Option<PullUploadTask>,
    /// 视频编辑完成事件，当事件类型为 EditMediaComplete 时有效。注意：此字段可能返回 null，表示取不到有效值。
    pub edit_media_complete_event: Option<EditMediaTask>,
    /// 视频拆分完成事件，当事件类型为 SplitMediaComplete 时有效。注意：此字段可能返回 null，表示取不到有效值。
    pub split_media_complete_event: Option<SplitMediaTask>,
    /// 制作媒体文件任务完成事件，当事件类型为 ComposeMediaComplete 时有效。注意：此字段可能返回 null，表示取不到有效值。
    pub compose_media_complete_event: Option<ComposeMediaTask>,
    /// 视频剪辑完成事件，当事件类型为 ClipComplete 时有效。注意：此字段可能返回 null，表示取不到有效值。
    pub clip_complete_event: Option<ClipTask2017>,
    /// 视频转码完成事件，当事件类型为 TranscodeComplete 时有效。注意：此字段可能返回 null，表示取不到有效值。
    pub transcode_complete_event: Option<TranscodeTask2017>,
    /// 视频截取雪碧图完成事件，当事件类型为 CreateImageSpriteComplete 时有效。注意：此字段可能返回 null，表示取不到有效值。
    pub create_image_sprite_complete_event: Option<CreateImageSpriteTask2017>,
    /// 视频拼接完成事件，当事件类型为 ConcatComplete 时有效。注意：此字段可能返回 null，表示取不到有效值。
    pub concat_complete_event: Option<ConcatTask2017>,
    /// 视频按时间点截图完成事件，当事件类型为 CreateSnapshotByTimeOffsetComplete 时有效。注意：此字段可能返回 null，表示取不到有效值。
    pub snapshot_by_time_offset_complete_event: Option<SnapshotByTimeOffsetTask2017>,
    /// 微信发布完成事件，当事件类型为 WechatPublishComplete 时有效。注意：此字段可能返回 null，表示取不到有效值。
    pub wechat_publish_complete_event: Option<WechatPublishTask>,
    /// 微信小程序发布任务完成事件，当事件类型为 WechatMiniProgramPublishComplete 时有效。注意：此字段可能返回 null，表示取不到有效值。
    pub wechat_mini_program_publish_complete_event: Option<WechatMiniProgramPublishTask>,
    /// 智能去除水印完成事件，当事件类型为 RemoveWatermark 有效。注意：此字段可能返回 null，表示取不到有效值。
    pub remove_watermark_complete_event: Option<RemoveWatermarkTask>,
    /// 视频取回完成事件，当事件类型为 RestoreMediaComplete 时有效。注意：此字段可能返回 null，表示取不到有效值。
    pub restore_media_complete_event: Option<RestoreMediaTask>,
    /// 音画质重生完成事件，当事件类型为 RebuildMediaComplete 时有效。注意：此字段可能返回 null，表示取不到有效值。
    pub rebuild_media_complete_event: Option<RebuildMediaTask>,
    /// 溯源水印提取完成事件，当事件类型为 ExtractTraceWatermarkComplete 时有效。注意：此字段可能返回 null，表示取不到有效值。
    pub extract_trace_watermark_complete_event: Option<ExtractTraceWatermarkTask>,
    /// 版权水印提取完成事件，当事件类型为 ExtractCopyRightWatermarkComplete 时有效。注意：此字段可能返回 null，表示取不到有效值。
    pub extract_copy_right_watermark_complete_event: Option<ExtractCopyRightWatermarkTask>,
    /// 音视频审核完成事件，当事件类型为 ReviewAudioVideoComplete 时有效。注意：此字段可能返回 null，表示取不到有效值。
    pub review_audio_video_complete_event: Option<ReviewAudioVideoTask>,
    /// 该字段已无效。注意：此字段可能返回 null，表示取不到有效值。
    pub reduce_media_bitrate_complete_event: Option<ReduceMediaBitrateTask>,
    /// 获取文件属性完成事件，当事件类型为 DescribeFileAttributesComplete 时有效。注意：此字段可能返回 null，表示取不到有效值。
    pub describe_file_attributes_complete_event: Option<DescribeFileAttributesTask>,
    /// 音画质检测完成事件，当事件类型为 QualityInspectComplete 时有效。注意：此字段可能返回 null，表示取不到有效值。
    pub quality_inspect_complete_event: Option<QualityInspectTask>,
    /// 音画质重生完成事件，当事件类型为 QualityEnhanceComplete 时有效。注意：此字段可能返回 null，表示取不到有效值。
    pub quality_enhance_complete_event: Option<QualityEnhanceTask>,
    /// 媒体转推状态变化事件，当事件类型为 MediaCastStatusChanged 时有效。注意：此字段可能返回 null，表示取不到有效值。
    pub media_cast_status_changed_event: Option<MediaCastEvent>,
    /// 剪辑固化完成事件，当事件类型为 PersistenceComplete 时有效。注意：此字段可能返回 null，表示取不到有效值。
    pub persistence_complete_event: Option<PersistenceCompleteTask>,
    /// 自适应码流任务信息，仅当 EventType 为 ComplexAdaptiveDynamicStreamingComplete 时有效。注意：此字段可能返回 null，表示取不到有效值。
    pub complex_adaptive_dynamic_streaming_complete_event:
        Option<ComplexAdaptiveDynamicStreamingTask>,
    /// MPS 视频处理任务信息，仅当 EventType 为 ProcessMediaByMPSComplete 时有效。
    #[serde(rename = "ProcessMediaByMPSCompleteEvent")]
    pub process_media_by_mps_complete_event: Option<ProcessMediaByMPS>,
    /// AIGC 生图任务信息，仅当 EventType 为 AigcImageTaskComplete 时有效。
    pub aigc_image_complete_event: Option<AigcImageTask>,
    /// AIGC 生视频任务信息，仅当 EventType 为 AigcVideoTaskComplete 时有效。
    pub aigc_video_complete_event: Option<AigcVideoTask>,
    /// 提取数字水印信息，仅当 EventType 为 ExtractBlindWatermarkComplete 时有效。
    pub extract_blind_watermark_complete: Option<ExtractBlindWatermarkTask>,
    /// AIGC 场景化生图任务信息，仅当 EventType 为 SceneAigcImageCompleteEvent 时有效。
    pub scene_aigc_image_complete_event: Option<SceneAigcImageTask>,
    /// 图片异步处理任务信息，仅当 EventType 为 ProcessImageAsyncCompleteEvent 时有效。
    pub process_image_async_complete_event: Option<ProcessImageAsyncTask>,
    /// AIGC 自定义主体信息，仅当 EventType 为 CreateAigcAdvancedCustomElementCompleteEvent，该字段有值。
    pub create_aigc_advanced_custom_element_complete_event:
        Option<CreateAigcAdvancedCustomElementTask>,
    /// AIGC 自定义音色信息，仅当 EventType 为 CreateAigcCustomVoiceCompleteEvent，该字段有值。
    pub create_aigc_custom_voice_complete_event: Option<CreateAigcCustomVoiceTask>,
    /// 异步获取 AIGC 人脸信息，仅当 EventType 为 DescribeAigcFaceInfoAsyncComplete，该字段有值。
    pub describe_aigc_face_info_async_complete_event: Option<DescribeAigcFaceInfoAsyncTask>,
    /// AIGC 混元 3D 任务信息，仅当 EventType 为 AigcHunyuan3DTaskComplete，该字段有值。
    pub aigc_hunyuan3_d_complete_event: Option<AigcHunyuan3DTask>,
    /// 爆款复刻任务信息，仅当 EventType 为 CloneViralComplete，该字段有值。
    pub clone_viral_complete_event: Option<CloneViralTask>,
}

/// `ConfirmEventsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/33434>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ConfirmEventsRequest {
    /// 事件句柄，即拉取事件通知接口输出参数中的 EventSet.EventHandle 字段。数组长度限制：16。示例值：`["12ae8d8e"]`
    #[builder(into)]
    pub event_handles: Vec<String>,
    /// 保留字段，特殊用途时使用。示例值：`ExtInfo`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ext_info: Option<String>,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}

/// `PullEventsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/33433>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct PullEventsRequest {
    /// 保留字段，特殊用途时使用。示例值：`Reserved`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ext_info: Option<String>,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1500000001`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}

/// `PullEventsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/33433>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PullEventsResponse {
    /// 事件列表。注意：此字段可能返回 null，表示取不到有效值。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub event_set: Vec<EventContent>,
}

/// `DescribeEventConfigRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/55296>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeEventConfigRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}

/// `DescribeEventConfigResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/55296>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeEventConfigResponse {
    /// 接收事件通知的方式。`"PUSH"` 为普通回调，`"PULL"` 为可靠回调。示例值：`PUSH`
    pub mode: Option<String>,
    /// 采用普通回调模式时，用于接收 V3 版本事件通知的地址。示例值：`http://mydemo.com/receiveevent`
    pub notification_url: Option<String>,
    /// 是否接收视频上传完成事件通知，`"OFF"` 为忽略该事件通知，`"ON"` 为接收事件通知。示例值：`ON`
    pub upload_media_complete_event_switch: Option<String>,
    /// 是否接收视频删除完成事件通知，`"OFF"` 为忽略该事件通知，`"ON"` 为接收事件通知。示例值：`OFF`
    pub delete_media_complete_event_switch: Option<String>,
    /// 是否接收剪辑固化完成事件通知，`"OFF"` 为忽略该事件通知，`"ON"` 为接收事件通知。示例值：`ON`
    pub persistence_complete_event_switch: Option<String>,
}

/// `DescribeEventsStateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/48758>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeEventsStateRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}

/// `DescribeEventsStateResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/48758>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeEventsStateResponse {
    /// 待进行拉取的事件通知数，为近似值，约有3分钟延迟。注意：不建议使用此字段作为是否拉取事件通知的依据。示例值：`1`
    pub count_of_events_to_pull: Option<u64>,
}

/// `ModifyEventConfigRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/55244>
#[derive(Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ModifyEventConfigRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1500000001`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 接收事件通知的方式。`PUSH`：HTTP 回调通知；`PULL`：基于消息队列的可靠通知。示例值：`PUSH`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub mode: Option<String>,
    /// 采用 HTTP 回调通知接收方式时，用于接收 3.0 格式回调的地址。如果带 NotificationUrl 参数且值为空字符串时将会清空 3.0 格式回调地址。示例值：`http://mydemo.com/receiveevent`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub notification_url: Option<String>,
    /// 是否接收视频上传完成事件通知，默认 `"OFF"` 为忽略该事件通知，`"ON"` 为接收事件通知。示例值：`ON`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub upload_media_complete_event_switch: Option<String>,
    /// 是否接收视频删除完成事件通知，默认 `"OFF"` 为忽略该事件通知，`"ON"` 为接收事件通知。示例值：`ON`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub delete_media_complete_event_switch: Option<String>,
    /// 是否接收剪辑固化完成事件通知，默认 `"OFF"` 为忽略该事件通知，`"ON"` 为接收事件通知。示例值：`OFF`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub persistence_complete_event_switch: Option<String>,
    /// 回调密钥，由大小写字母及数字组成，最长32字符。配置后将在回调中发送 Sign 与 T 字段，可用于鉴权。敏感字段，受 [`SecretString`] 保护。示例值：`mysignkey`
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "tencent_cloud_common::serialize_option_secret"
    )]
    #[builder(into)]
    pub sign_key: Option<SecretString>,
}

impl std::fmt::Debug for ModifyEventConfigRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ModifyEventConfigRequest")
            .field("sub_app_id", &self.sub_app_id)
            .field("mode", &self.mode)
            .field("notification_url", &self.notification_url)
            .field(
                "upload_media_complete_event_switch",
                &self.upload_media_complete_event_switch,
            )
            .field(
                "delete_media_complete_event_switch",
                &self.delete_media_complete_event_switch,
            )
            .field(
                "persistence_complete_event_switch",
                &self.persistence_complete_event_switch,
            )
            .field("sign_key", &self.sign_key.as_ref().map(|_| "***"))
            .finish()
    }
}

impl ModifyEventConfigRequest {
    /// 暴露回调密钥明文。
    pub fn sign_key(&self) -> Option<&str> {
        expose_option_secret(&self.sign_key)
    }
}
