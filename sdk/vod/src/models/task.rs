//! 任务管理相关接口 — 请求 / 响应与相关数据类型。

use bon::Builder;
use serde::{Deserialize, Serialize};

use super::ai::*;
use super::aigc::*;
use super::media::*;
use super::process::*;
use super::review::*;

/// 任务概要信息
///
/// 被如下接口引用：DescribeTasks。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TaskSimpleInfo {
    /// 任务 ID。示例值：`125xxx65-procedurev2-bffb15f07530b57bc1aabb01fac74bca`
    pub task_id: Option<String>,
    /// 任务状态。取值：WAITING（等待中）、PROCESSING（处理中）、FINISH（已完成）、ABORTED（已终止）。示例值：`FINISH`
    pub status: Option<String>,
    /// 视频 ID。示例值：`5285485487985271487`
    pub file_id: Option<String>,
    /// 任务类型。示例值：`Procedure`
    pub task_type: Option<String>,
    /// 任务创建时间，使用 ISO 日期格式。示例值：`2020-09-07T00:00:00+08:00`
    pub create_time: Option<String>,
    /// 任务开始执行时间，使用 ISO 日期格式。若任务尚未开始，该字段为空。示例值：`2020-09-07T00:00:00+08:00`
    pub begin_process_time: Option<String>,
    /// 任务结束时间，使用 ISO 日期格式。若任务尚未完成，该字段为空。示例值：`2020-09-07T00:10:00+08:00`
    pub finish_time: Option<String>,
    /// 用于去重的识别码。示例值：`6bb56a09278740bc80c5dc6dab783eff`
    pub session_id: Option<String>,
    /// 来源上下文，用于透传用户请求信息。
    pub session_context: Option<String>,
}

/// `ManageTaskRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/51502>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ManageTaskRequest {
    /// 视频处理的任务 ID。示例值：`251000333-procedure-c27bdf65ea06646171e714f25f5aac6`
    #[builder(into)]
    pub task_id: String,
    /// 操作类型，取值范围：`Abort`（终止任务。只能终止已发起且状态为等待中（WAITING）的任务）。示例值：`Abort`
    #[builder(into)]
    pub operation_type: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`251000333`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}

/// `DescribeTasksRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/33430>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeTasksRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`251007502`
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 过滤条件：任务状态，可选值：WAITING（等待中）、PROCESSING（处理中）、FINISH（已完成）。示例值：`FINISH`
    #[builder(into)]
    pub status: Option<String>,
    /// 过滤条件：文件 ID。示例值：`52815465466793`
    #[builder(into)]
    pub file_id: Option<String>,
    /// 过滤条件：任务创建时间。
    pub create_time: Option<crate::TimeRange>,
    /// 过滤条件：任务结束时间。
    pub finish_time: Option<crate::TimeRange>,
    /// 排序方式。Sort.Field 可选：CreateTime、FinishTime。
    pub sort: Option<crate::SortBy>,
    /// 返回记录条数，默认值：10，最大值：100。示例值：`5`
    #[builder(into)]
    pub limit: Option<u64>,
    /// 翻页标识，分批拉取时使用。示例值：`taskId6`
    #[builder(into)]
    pub scroll_token: Option<String>,
}

/// `DescribeTasksResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/33430>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeTasksResponse {
    /// 任务概要列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub task_set: Vec<TaskSimpleInfo>,
    /// 翻页标识，当请求未返回所有数据，该字段表示下一条记录的 ID。当该字段为空，说明已无更多数据。示例值：`taskId6`
    pub scroll_token: Option<String>,
}

/// `DescribeTaskDetailRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/33431>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeTaskDetailRequest {
    /// 视频处理任务的任务 ID。示例值：`1490013579-procedurev2-acd135`
    #[builder(into)]
    pub task_id: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}

/// 文件上传任务信息
///
/// 被如下接口引用：PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct FileUploadTask {
    /// 文件唯一 ID。示例值：`5285485487985271487`
    pub file_id: Option<String>,
    /// 上传完成后生成的媒体文件基础信息。
    pub media_basic_info: Option<MediaBasicInfo>,
    /// 任务类型为 Procedure 的任务 ID。示例值：`125xxx65-procedurev2-bffb15f07530b57bc1aabb01fac74bca`
    pub procedure_task_id: Option<String>,
    /// 任务类型为 ReviewAudioVideo 的任务 ID。示例值：`125xxx65-ReviewAudioVideo-bffb15f07530b57bc1aabb01fac74bca`
    pub review_audio_video_task_id: Option<String>,
    /// 元信息。包括大小、时长、视频流信息、音频流信息等。注意：此字段可能返回 null，表示取不到有效值。
    pub meta_data: Option<MediaMetaData>,
}

/// 文件删除结果信息
///
/// 被如下接口引用：PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct FileDeleteResultItem {
    /// 删除的文件 ID。示例值：`7447398156998994860`
    pub file_id: Option<String>,
    /// 本次删除的文件部分。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub delete_parts: Vec<MediaDeleteItem>,
}

/// 文件删除任务
///
/// 被如下接口引用：PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct FileDeleteTask {
    /// 删除文件 ID 列表。示例值：`["id1", "id2"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub file_id_set: Vec<String>,
    /// 删除文件结果信息列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub file_delete_result_info: Vec<FileDeleteResultItem>,
}

/// 拉取上传任务信息
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PullUploadTask {
    /// 拉取上传任务 ID。示例值：`12530xxx`
    pub task_id: Option<String>,
    /// 任务流状态，取值：PROCESSING（处理中）、FINISH（已完成）。示例值：`FINISH`
    pub status: Option<String>,
    /// 错误码，0 表示成功，其他值表示失败。示例值：`0`
    pub err_code: Option<i64>,
    /// 错误信息。示例值：`success`
    pub message: Option<String>,
    /// 拉取上传完成后生成的视频 ID。示例值：`825xxx`
    pub file_id: Option<String>,
    /// 拉取上传完成后生成的媒体文件基础信息。注意：此字段可能返回 null，表示取不到有效值。
    pub media_basic_info: Option<MediaBasicInfo>,
    /// 输出视频的元信息。
    pub meta_data: Option<MediaMetaData>,
    /// 拉取上传完成后生成的播放地址。示例值：`http://example.com/xxx/xxx/xxx.mp4`
    pub file_url: Option<String>,
    /// 任务类型为 Procedure 的任务 ID。示例值：`12530xxx`
    pub procedure_task_id: Option<String>,
    /// 任务类型为 ReviewAudioVideo 的任务 ID。示例值：`12530xxx`
    pub review_audio_video_task_id: Option<String>,
    /// 来源上下文，用于透传用户请求信息。示例值：`kkktddge`
    pub session_context: Option<String>,
    /// 用于去重的识别码。示例值：`sessionid1`
    pub session_id: Option<String>,
    /// 拉取上传进度，取值范围 [0-100]。示例值：`100`
    pub progress: Option<u64>,
}

/// 编辑视频任务的输入。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct EditMediaTaskInput {
    /// 输入视频的来源类型，可以取的值为 File，Stream 两种。示例值：`File`
    pub input_type: Option<String>,
    /// 输入的视频文件信息，当 InputType 为 File 时，该字段有值。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub file_info_set: Vec<EditMediaFileInfo>,
    /// 输入的流信息，当 InputType 为 Stream 时，该字段有值。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub stream_info_set: Vec<EditMediaStreamInfo>,
}

/// 编辑视频任务的输出
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct EditMediaTaskOutput {
    /// 文件类型，例如 mp4、flv 等。示例值：`mp4`
    pub file_type: Option<String>,
    /// 媒体文件播放地址。示例值：`http://example.com/xxx/xxx/xx.mp4`
    pub file_url: Option<String>,
    /// 媒体文件 ID。示例值：`523xxx`
    pub file_id: Option<String>,
    /// 输出文件名，最长 64 个字符。缺省由系统指定生成文件名。示例值：`fileName`
    pub media_name: Option<String>,
    /// 分类ID，用于对媒体进行分类管理。默认值：0，表示其他分类。示例值：`0`
    pub class_id: Option<i64>,
    /// 输出文件的过期时间。示例值：`9999-12-31T23:59:59Z`
    pub expire_time: Option<String>,
}

/// 编辑视频任务信息
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct EditMediaTask {
    /// 任务 ID。示例值：`12530xxx-procedurev2-xxx`
    pub task_id: Option<String>,
    /// 任务流状态，取值：PROCESSING（处理中）、FINISH（已完成）。示例值：`FINISH`
    pub status: Option<String>,
    /// 错误码，0 表示成功，其他值表示失败。示例值：`0`
    pub err_code: Option<i64>,
    /// 错误码，空字符串表示成功，其他值表示失败。示例值：`InvalidParameter`
    pub err_code_ext: Option<String>,
    /// 错误信息。示例值：`SUCCESS`
    pub message: Option<String>,
    /// 编辑视频任务进度，取值范围 [0-100]。示例值：`0`
    pub progress: Option<u64>,
    /// 视频编辑任务的输入。
    pub input: Option<EditMediaTaskInput>,
    /// 视频编辑任务的输出。
    pub output: Option<EditMediaTaskOutput>,
    /// 输出视频的元信息。
    pub meta_data: Option<MediaMetaData>,
    /// 任务类型为 Procedure 的任务 ID。示例值：`12530xxx-procedurev2-xxx`
    pub procedure_task_id: Option<String>,
    /// 任务类型为 ReviewAudioVideo 的任务 ID。示例值：`1000000000-review-2fe36a647bfa0e6b319c545277f1405dtt0`
    pub review_audio_video_task_id: Option<String>,
    /// 用于去重的识别码。示例值：`Example`
    pub session_id: Option<String>,
    /// 来源上下文，用于透传用户请求信息。示例值：`Example`
    pub session_context: Option<String>,
}

/// 制作媒体文件任务的输入。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ComposeMediaTaskInput {
    /// 输入的媒体轨道列表，包括视频、音频、图片等素材组成的多个轨道信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tracks: Vec<MediaTrack>,
    /// 制作视频文件时使用的画布。注意：此字段可能返回 null，表示取不到有效值。
    pub canvas: Option<Canvas>,
    /// 输出的媒体文件信息。
    pub output: Option<ComposeMediaOutput>,
}

/// 制作媒体文件任务的输出。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ComposeMediaTaskOutput {
    /// 文件类型，例如 mp4、mp3 等。示例值：`mp4`
    pub file_type: Option<String>,
    /// 媒体文件 ID。示例值：`523xxx`
    pub file_id: Option<String>,
    /// 媒体文件播放地址。示例值：`http://example.com/xxx/xxx/xx.mp4`
    pub file_url: Option<String>,
    /// 文件名称，最长 64 个字符。示例值：`fileName`
    pub media_name: Option<String>,
    /// 分类ID，用于对媒体进行分类管理。默认值：0，表示其他分类。示例值：`0`
    pub class_id: Option<i64>,
    /// 输出文件的过期时间。示例值：`9999-12-31T23:59:59Z`
    pub expire_time: Option<String>,
}

/// 制作媒体文件任务信息
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ComposeMediaTask {
    /// 任务 ID。示例值：`12530xxx-procedurev2-xxx`
    pub task_id: Option<String>,
    /// 任务流状态，取值：PROCESSING（处理中）、FINISH（已完成）。示例值：`FINISH`
    pub status: Option<String>,
    /// 错误码 0：成功；其他值：失败。示例值：`0`
    pub err_code: Option<i64>,
    /// 错误信息。示例值：`SUCCESS`
    pub message: Option<String>,
    /// 制作媒体文件任务进度，取值范围 [0-100]。示例值：`0`
    pub progress: Option<u64>,
    /// 制作媒体文件任务的输入。
    pub input: Option<ComposeMediaTaskInput>,
    /// 制作媒体文件任务的输出。
    pub output: Option<ComposeMediaTaskOutput>,
    /// 输出视频的元信息。注意：此字段可能返回 null，表示取不到有效值。
    pub meta_data: Option<MediaMetaData>,
    /// 用于去重的识别码。示例值：`example`
    pub session_id: Option<String>,
    /// 来源上下文，用于透传用户请求信息。示例值：`example`
    pub session_context: Option<String>,
}

/// 视频拆条任务输入信息
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SplitMediaTaskInput {
    /// 视频的 ID。示例值：`4424135347123456789`
    pub file_id: Option<String>,
    /// 视频拆条起始的偏移时间，单位：秒。示例值：`1.0`
    pub start_time_offset: Option<f64>,
    /// 视频拆条结束的偏移时间，单位：秒。示例值：`5.0`
    pub end_time_offset: Option<f64>,
    /// 任务流名称，如果要对生成的新视频执行任务流时填写。示例值：`procedure-test`
    pub procedure_name: Option<String>,
    /// 视频拆条输出信息。
    pub output_config: Option<SplitMediaOutputConfig>,
}

/// 视频处理任务的输出媒体文件信息
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TaskOutputMediaInfo {
    /// 媒体文件 ID。示例值：`4424135347123456789`
    pub file_id: Option<String>,
    /// 转拉完成后生成的媒体文件基础信息。
    pub media_basic_info: Option<MediaBasicInfo>,
}

/// 视频拆条任务信息。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SplitMediaTaskSegmentInfo {
    /// 视频拆条任务输入信息。
    pub input: Option<SplitMediaTaskInput>,
    /// 视频拆条任务输出信息。
    pub output: Option<TaskOutputMediaInfo>,
    /// 任务类型为 Procedure 的任务 ID。示例值：`125xxx65-procedurev2-bffb15f07530b57bc1aabb01fac74bca`
    pub procedure_task_id: Option<String>,
    /// 任务类型为 ReviewAudioVideo 的任务 ID。示例值：`125xxx65-ReviewAudioVideo-bffb15f07530b57bc1aabb01fac74bcb`
    pub review_audio_video_task_id: Option<String>,
}

/// 视频拆条任务信息，仅当 TaskType 为 SplitMedia，该字段有值。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SplitMediaTask {
    /// 任务 ID。示例值：`12xx-SplitMedia-xx`
    pub task_id: Option<String>,
    /// 任务流状态，取值：PROCESSING（处理中）、FINISH（已完成）。示例值：`PROCESSING`
    pub status: Option<String>,
    /// 错误码，空字符串表示成功，其他值表示失败。示例值：`InvalidInput`
    pub err_code_ext: Option<String>,
    /// 错误码，0 表示成功，其他值表示失败（该字段已不推荐使用，建议使用新的错误码字段 ErrCodeExt）。示例值：`0`
    pub err_code: Option<i64>,
    /// 错误信息。示例值：`SUCCESS`
    pub message: Option<String>,
    /// 视频拆条任务详细信息列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub file_info_set: Vec<SplitMediaTaskSegmentInfo>,
    /// 来源上下文，用于透传用户请求信息。
    pub session_context: Option<String>,
    /// 用于去重的识别码。示例值：`6bb56a09278740bc80c5dc6dab783eff`
    pub session_id: Option<String>,
    /// 视频拆条任务进度，取值范围 [0-100]。示例值：`100`
    pub progress: Option<u64>,
}

/// 视频剪辑输出的文件信息（2017 版）
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ClipFileInfo2017 {
    /// 错误码 0：成功；其他值：失败。示例值：`0`
    pub err_code: Option<i64>,
    /// 错误描述。示例值：`SUCCESS`
    pub message: Option<String>,
    /// 输出目标文件的文件 ID。示例值：`4424135347123456789`
    pub file_id: Option<String>,
    /// 输出目标文件的文件地址。
    pub file_url: Option<String>,
    /// 输出目标文件的文件类型。示例值：`mp4`
    pub file_type: Option<String>,
}

/// 视频剪辑任务信息，该结构仅用于对 2017 版视频剪辑接口发起的任务。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ClipTask2017 {
    /// 视频剪辑任务 ID。示例值：`1000000000-procedurev2-2fe36a647bfa0e6b319c545277f1405dtt0`
    pub task_id: Option<String>,
    /// 视频剪辑任务源文件 ID。示例值：`4424135347123456789`
    pub src_file_id: Option<String>,
    /// 视频剪辑输出的文件信息。
    pub file_info: Option<ClipFileInfo2017>,
}

/// 视频转码播放信息（2017 版）
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TranscodePlayInfo2017 {
    /// 播放地址。
    pub url: Option<String>,
    /// 转码规格 ID，参见转码参数模板。示例值：`10`
    pub definition: Option<u64>,
    /// 视频流码率平均值与音频流码率平均值之和，单位：bps。示例值：`1000`
    pub bitrate: Option<u64>,
    /// 视频流高度的最大值，单位：px。示例值：`720`
    pub height: Option<u64>,
    /// 视频流宽度的最大值，单位：px。示例值：`1280`
    pub width: Option<u64>,
}

/// 视频转码任务信息，该结构仅用于对 2017 版视频转码接口发起的任务。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TranscodeTask2017 {
    /// 转码任务 ID。示例值：`1000000000-procedurev2-2fe36a647bfa0e6b319c545277f1405dtt0`
    pub task_id: Option<String>,
    /// 错误码 0：成功；其他值：失败。示例值：`0`
    pub err_code: Option<i64>,
    /// 错误信息。示例值：`SUCCESS`
    pub message: Option<String>,
    /// 被转码文件 ID。示例值：`4424135347123456789`
    pub file_id: Option<String>,
    /// 被转码文件名称。示例值：`example-video`
    pub file_name: Option<String>,
    /// 视频时长，单位：秒。示例值：`100`
    pub duration: Option<u64>,
    /// 封面地址。
    pub cover_url: Option<String>,
    /// 视频转码后生成的播放信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub play_info_set: Vec<TranscodePlayInfo2017>,
}

/// 视频截取雪碧图任务，该结构仅用于对 2017 版截取雪碧图接口发起的任务。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateImageSpriteTask2017 {
    /// 截图雪碧图任务 ID。示例值：`1000000000-procedurev2-2fe36a647bfa0e6b319c545277f1405dtt0`
    pub task_id: Option<String>,
    /// 错误码 0：成功；其他值：失败。示例值：`0`
    pub err_code: Option<i64>,
    /// 错误信息。示例值：`SUCCESS`
    pub message: Option<String>,
    /// 截取雪碧图文件 ID。示例值：`4424135347123456789`
    pub file_id: Option<String>,
    /// 雪碧图规格，参见雪碧图截图模板。示例值：`10`
    pub definition: Option<u64>,
    /// 雪碧图小图总数量。示例值：`100`
    pub total_count: Option<u64>,
    /// 截取雪碧图输出的地址。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub image_sprite_url_set: Vec<String>,
    /// 雪碧图子图位置与时间关系 WebVtt 文件地址。
    pub web_vtt_url: Option<String>,
}

/// 视频拼接源文件信息（2017 版）
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ConcatFileInfo2017 {
    /// 错误码 0：成功；其他值：失败。示例值：`0`
    pub err_code: Option<i64>,
    /// 错误信息。示例值：`SUCCESS`
    pub message: Option<String>,
    /// 视频拼接源文件的 ID。示例值：`4424135347123456789`
    pub file_id: Option<String>,
    /// 视频拼接源文件的地址。
    pub file_url: Option<String>,
    /// 视频拼接源文件的格式。示例值：`mp4`
    pub file_type: Option<String>,
}

/// 视频拼接任务信息，该结构仅用于对 2017 版视频拼接接口发起的任务。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ConcatTask2017 {
    /// 视频拼接任务 ID。示例值：`1000000000-procedurev2-2fe36a647bfa0e6b319c545277f1405dtt0`
    pub task_id: Option<String>,
    /// 视频拼接源文件信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub file_info_set: Vec<ConcatFileInfo2017>,
}

/// 截图输出信息（2017 版）
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SnapshotByTimeOffset2017 {
    /// 错误码 0：成功；其他值：失败。示例值：`0`
    pub err_code: Option<i64>,
    /// 截图的具体时间点，单位：毫秒。示例值：`10`
    pub time_offset: Option<u64>,
    /// 截图输出文件地址。
    pub url: Option<String>,
}

/// 视频指定时间点截图任务信息，该结构仅用于 2017 版指定时间点截图接口发起的任务。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SnapshotByTimeOffsetTask2017 {
    /// 截图任务 ID。示例值：`1000000000-procedurev2-2fe36a647bfa0e6b319c545277f1405dtt0`
    pub task_id: Option<String>,
    /// 截图文件 ID。示例值：`4424135347123456789`
    pub file_id: Option<String>,
    /// 截图规格，参见指定时间点截图参数模板。示例值：`10`
    pub definition: Option<u64>,
    /// 截图结果信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub snapshot_info_set: Vec<SnapshotByTimeOffset2017>,
}

/// 微信发布任务信息
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct WechatPublishTask {
    /// 任务 ID。示例值：`TaskId`
    pub task_id: Option<String>,
    /// 任务状态，取值：WAITING、PROCESSING、FINISH。示例值：`FINISH`
    pub status: Option<String>,
    /// 错误码 0：成功；其他值：失败。示例值：`0`
    pub err_code: Option<i64>,
    /// 错误信息。示例值：`success`
    pub message: Option<String>,
    /// 发布视频文件 ID。示例值：`5285485487985271487`
    pub file_id: Option<String>,
    /// 微信发布模板 ID。示例值：`10`
    pub definition: Option<u64>,
    /// 发布视频所对应的转码模板 ID，为 0 代表原始视频。示例值：`10`
    pub source_definition: Option<u64>,
    /// 微信发布状态，取值：FAIL、SUCCESS、AUDITNOTPASS、NOTTRIGGERED。示例值：`SUCCESS`
    pub wechat_status: Option<String>,
    /// 微信 Vid。示例值：`WechatVid`
    pub wechat_vid: Option<String>,
    /// 微信地址。示例值：`WechatUrl`
    pub wechat_url: Option<String>,
}

/// 微信小程序发布任务信息
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct WechatMiniProgramPublishTask {
    /// 任务 ID。示例值：`15000xxxxx-wechat-mini-program-publish-b7e430d49d733a7bd55e261488e4cb4ctt0`
    pub task_id: Option<String>,
    /// 任务状态，取值：WAITING、PROCESSING、FINISH。示例值：`FINISH`
    pub status: Option<String>,
    /// 错误码 0：成功；其他值：失败。示例值：`0`
    pub err_code: Option<i64>,
    /// 错误信息。示例值：`SUCCESS`
    pub message: Option<String>,
    /// 发布视频文件 ID。示例值：`5285485487985271487`
    pub file_id: Option<String>,
    /// 发布视频所对应的转码模板 ID，为 0 代表原始视频。示例值：`0`
    pub source_definition: Option<u64>,
    /// 微信小程序视频发布状态，取值：Pass、Failed、Rejected。示例值：`Pass`
    pub publish_result: Option<String>,
}

/// 智能去除水印任务的输入。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RemoveWaterMarkTaskInput {
    /// 媒体文件 ID。示例值：`5285485487985271487`
    pub file_id: Option<String>,
}

/// 智能去除水印任务的输出。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RemoveWaterMarkTaskOutput {
    /// 媒体文件 ID。示例值：`5285485487985271487`
    pub file_id: Option<String>,
    /// 文件类型，例如 mp4、mp3 等。示例值：`mp4`
    pub file_type: Option<String>,
    /// 媒体文件播放地址。示例值：`http://example.com/xxx/xxx/abc.mp4`
    pub file_url: Option<String>,
    /// 文件名称，最长 64 个字符。示例值：`MyVideo`
    pub media_name: Option<String>,
    /// 元信息。包括大小、时长、视频流信息、音频流信息等。
    pub meta_data: Option<MediaMetaData>,
}

/// 智能去除水印任务信息，仅当 TaskType 为 RemoveWatermark，该字段有值。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RemoveWatermarkTask {
    /// 任务 ID。示例值：`125xxx-procedurev2-xxx`
    pub task_id: Option<String>,
    /// 任务流状态，取值：PROCESSING、FINISH。示例值：`FINISH`
    pub status: Option<String>,
    /// 错误码，空字符串表示成功，其他值表示失败。示例值：`InvalidParameter`
    pub err_code_ext: Option<String>,
    /// 错误码，0 表示成功，其他值表示失败。示例值：`0`
    pub err_code: Option<i64>,
    /// 错误信息。示例值：`SUCCESS`
    pub message: Option<String>,
    /// 智能去除水印任务的输入。
    pub input: Option<RemoveWaterMarkTaskInput>,
    /// 智能去除水印任务的输出。注意：此字段可能返回 null，表示取不到有效值。
    pub output: Option<RemoveWaterMarkTaskOutput>,
    /// 用于去重的识别码。示例值：`demo`
    pub session_id: Option<String>,
    /// 来源上下文，用于透传用户请求信息。示例值：`demo`
    pub session_context: Option<String>,
}

/// 取回视频任务信息
///
/// 被如下接口引用：PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RestoreMediaTask {
    /// 文件ID。示例值：`5430000000000000001`
    pub file_id: Option<String>,
    /// 文件原始存储类型。示例值：`ARCHIVE`
    pub original_storage_class: Option<String>,
    /// 文件目标存储类型。对于临时取回，目标存储类型与原始存储类型相同。示例值：`STANDARD`
    pub target_storage_class: Option<String>,
    /// 取回模式，取值：Expedited、Standard、Bulk。示例值：`Expedited`
    pub restore_tier: Option<String>,
    /// 临时取回副本有效期，单位：天。对于永久取回，取值为0。示例值：`5`
    pub restore_day: Option<u64>,
}

/// 画质修复控制参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RepairInfo {
    /// 画质修复控制开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
    /// 画质修复类型，仅当画质修复控制开关为 ON 时有效，可选值：weak、normal、strong。默认值：weak。示例值：`weak`
    #[builder(into)]
    pub r#type: Option<String>,
}

/// 智能插帧控制参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct VideoFrameInterpolationInfo {
    /// 智能插帧控制开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
    /// 智能插帧帧率，帧率范围为 (0, 100]，仅当智能插帧控制开关为 ON 时有效。默认跟源文件帧率一致。示例值：`25`
    #[builder(into)]
    pub fps: Option<u64>,
}

/// 画面超分控制参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SuperResolutionInfo {
    /// 画面超分控制开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
    /// 画面超分类型，仅当画面超分控制开关为 ON 时有效，可选值：lq、hq。默认值：lq。示例值：`lq`
    #[builder(into)]
    pub r#type: Option<String>,
    /// 超分倍数，可选值：2。默认值：2。示例值：`2`
    #[builder(into)]
    pub size: Option<u64>,
}

/// 高动态范围类型控制参数。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct HDRInfo {
    /// 高动态范围类型控制开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
    /// 高动态范围类型，可选值：hdr10、hlg。示例值：`hlg`
    #[builder(into)]
    pub r#type: Option<String>,
}

/// 视频降噪控制参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct VideoDenoiseInfo {
    /// 视频降噪控制开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
    /// 视频降噪类型，仅当视频降噪控制开关为 ON 时有效，可选值：weak、strong。默认值：weak。示例值：`weak`
    #[builder(into)]
    pub r#type: Option<String>,
}

/// 音频降噪控制信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AudioDenoiseInfo {
    /// 音频降噪控制开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
    /// 音频降噪类型，仅当音频降噪控制开关为 ON 时有效，可选值：normal。默认值：normal。示例值：`normal`
    #[builder(into)]
    pub r#type: Option<String>,
}

/// 色彩增强控制参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ColorEnhanceInfo {
    /// 色彩增强控制开关。枚举值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
    /// 色彩增强类型，仅当色彩增强控制开关为 ON 时有效，可选值：weak、normal、strong。默认值：weak。示例值：`weak`
    #[builder(into)]
    pub r#type: Option<String>,
}

/// 细节增强控制
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SharpEnhanceInfo {
    /// 细节增强控制开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
    /// 细节增强强度，仅当细节增强控制开关为 ON 时有效，取值范围：0.0~1.0。默认：0.0。示例值：`0`
    #[builder(into)]
    pub intensity: Option<f64>,
}

/// 人脸增强控制
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct FaceEnhanceInfo {
    /// 人脸增强控制开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
    /// 人脸增强强度，仅当人脸增强控制开关为 ON 时有效，取值范围：0.0~1.0。默认：0.0。示例值：`0`
    #[builder(into)]
    pub intensity: Option<f64>,
}

/// 低光照增强控制
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct LowLightEnhanceInfo {
    /// 低光照增强控制开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
    /// 低光照增强类型，仅当低光照增强控制开关为 ON 时有效，可选值：normal。默认值：normal。示例值：`normal`
    #[builder(into)]
    pub r#type: Option<String>,
}

/// 去划痕控制信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ScratchRepairInfo {
    /// 去划痕控制开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
    /// 去划痕强度，仅当去划痕控制开关为 ON 时有效，取值范围：0.0~1.0。默认：0.0。示例值：`0.0`
    #[builder(into)]
    pub intensity: Option<f64>,
    /// 去划痕类型，仅当去划痕控制开关为 ON 时有效，可选值：normal。默认值：normal。示例值：`normal`
    #[builder(into)]
    pub r#type: Option<String>,
}

/// 去伪影（毛刺）控制信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ArtifactRepairInfo {
    /// 去伪影（毛刺）控制开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
    /// 去伪影（毛刺）类型，仅当去伪影（毛刺）控制开关为 ON 时有效，可选值：weak、strong。默认值：weak。示例值：`weak`
    #[builder(into)]
    pub r#type: Option<String>,
}

/// 画质重生输出的视频信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RebuildMediaTargetVideoStream {
    /// 视频流的编码格式，可选值：libx264、libx265、av1。默认视频流的编码格式为 H.264 编码。示例值：`libx264`
    #[builder(into)]
    pub codec: Option<String>,
    /// 视频流的码率，取值范围：0 和 [128, 35000]，单位：kbps。当取值为 0，表示由云点播自动设置码率。示例值：`1000`
    #[builder(into)]
    pub bitrate: Option<u64>,
    /// 视频帧率，取值范围：[0, 100]，单位：Hz。当取值为 0，表示帧率和原始视频保持一致。示例值：`25`
    #[builder(into)]
    pub fps: Option<u64>,
    /// 分辨率自适应，可选值：open、close。默认值：open。示例值：`open`
    #[builder(into)]
    pub resolution_adaptive: Option<String>,
    /// 视频流宽度（或长边）的最大值，取值范围：0 和 [128, 4096]，单位：px。默认值：0。示例值：`128`
    #[builder(into)]
    pub width: Option<u64>,
    /// 视频流高度（或短边）的最大值，取值范围：0 和 [128, 4096]，单位：px。默认值：0。示例值：`128`
    #[builder(into)]
    pub height: Option<u64>,
    /// 填充方式，可选值：stretch、black。默认值：stretch。示例值：`black`
    #[builder(into)]
    pub fill_type: Option<String>,
    /// 关键帧 I 帧之间的间隔，取值范围：0 和 [1, 100000]，单位：帧数。示例值：`125`
    #[builder(into)]
    pub gop: Option<u64>,
}

/// 画质重生输出的音频信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RebuildMediaTargetAudioStream {
    /// 音频流的编码格式。示例值：`libfdk_aac`
    #[builder(into)]
    pub codec: Option<String>,
    /// 音频流的码率，取值范围：0 和 [26, 256]，单位：kbps。当取值为 0，表示由云点播自动设置码率。示例值：`128`
    #[builder(into)]
    pub bitrate: Option<u64>,
    /// 音频流的采样率，可选值：32000、44100、48000，单位：Hz。示例值：`44100`
    #[builder(into)]
    pub sample_rate: Option<u64>,
    /// 音频通道方式，可选值：1、2、6。默认值：2。示例值：`2`
    #[builder(into)]
    pub audio_channel: Option<u64>,
}

/// 画质重生目标参数
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents, RebuildMedia。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RebuildMediaTargetInfo {
    /// 输出文件名，最长 64 个字符。缺省由系统指定生成文件名。示例值：`name`
    #[builder(into)]
    pub media_name: Option<String>,
    /// 描述信息，最长 128 个字符。缺省描述信息为空。示例值：`desc`
    #[builder(into)]
    pub description: Option<String>,
    /// 分类ID，用于对媒体进行分类管理。默认值：0，表示其他分类。示例值：`0`
    #[builder(into)]
    pub class_id: Option<i64>,
    /// 输出文件的过期时间。示例值：`2018-10-01T10:00:00Z`
    #[builder(into)]
    pub expire_time: Option<String>,
    /// 输出文件封装格式，可选值：mp4、flv、hls。默认mp4。示例值：`flv`
    #[builder(into)]
    pub container: Option<String>,
    /// 输出的视频信息。
    pub video_stream: Option<RebuildMediaTargetVideoStream>,
    /// 输出的音频信息。
    pub audio_stream: Option<RebuildMediaTargetAudioStream>,
    /// 是否去除视频数据，可选值：0（保留）、1（去除）。默认值：0。示例值：`0`
    #[builder(into)]
    pub remove_video: Option<u64>,
    /// 是否去除音频数据，可选值：0（保留）、1（去除）。默认值：0。示例值：`0`
    #[builder(into)]
    pub remove_audio: Option<u64>,
}

/// 音画质重生任务的输入。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RebuildMediaTaskInput {
    /// 媒体文件 ID。示例值：`5285485487985271487`
    pub file_id: Option<String>,
    /// 起始偏移时间，单位：秒，不填表示从视频开始截取。示例值：`0`
    pub start_time_offset: Option<f64>,
    /// 结束偏移时间，单位：秒，不填表示截取到视频末尾。示例值：`0`
    pub end_time_offset: Option<f64>,
    /// 音画质重生模板号。示例值：`10`
    pub definition: Option<u64>,
    /// 画质修复控制参数。
    pub repair_info: Option<RepairInfo>,
    /// 智能插帧控制参数。
    pub video_frame_interpolation_info: Option<VideoFrameInterpolationInfo>,
    /// 画面超分控制参数。
    pub super_resolution_info: Option<SuperResolutionInfo>,
    /// 高动态范围类型控制参数。
    #[serde(rename = "HDRInfo")]
    pub hdr_info: Option<HDRInfo>,
    /// 视频降噪控制参数。
    pub video_denoise_info: Option<VideoDenoiseInfo>,
    /// 音频降噪控制参数。
    pub audio_denoise_info: Option<AudioDenoiseInfo>,
    /// 色彩增强控制参数。
    pub color_info: Option<ColorEnhanceInfo>,
    /// 细节增强控制参数。
    pub sharp_info: Option<SharpEnhanceInfo>,
    /// 人脸增强控制参数。
    pub face_info: Option<FaceEnhanceInfo>,
    /// 低光照控制参数。
    pub low_light_info: Option<LowLightEnhanceInfo>,
    /// 去划痕控制参数。
    pub scratch_repair_info: Option<ScratchRepairInfo>,
    /// 去伪影（毛刺）控制参数。
    pub artifact_repair_info: Option<ArtifactRepairInfo>,
    /// 音画质重生输出目标参数。
    pub target_info: Option<RebuildMediaTargetInfo>,
}

/// 音画质重生任务输出
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RebuildMediaTaskOutput {
    /// 文件类型，例如 mp4、flv 等。示例值：`mp4`
    pub file_type: Option<String>,
    /// 媒体文件播放地址。示例值：`http://125.xxx.mp4`
    pub file_url: Option<String>,
    /// 媒体文件 ID。示例值：`5285485487985271487`
    pub file_id: Option<String>,
    /// 输出文件名，最长 64 个字符。缺省由系统指定生成文件名。示例值：`mediaName`
    pub media_name: Option<String>,
    /// 分类ID，用于对媒体进行分类管理。默认值：0，表示其他分类。示例值：`0`
    pub class_id: Option<i64>,
    /// 输出文件的过期时间。示例值：`9999-12-31T23:59:59Z`
    pub expire_time: Option<String>,
}

/// 音画质重生任务
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RebuildMediaTask {
    /// 任务 ID。示例值：`1000000000-procedurev2-2fe36a647bfa0e6b319c545277f1405dtt0`
    pub task_id: Option<String>,
    /// 任务流状态，取值：PROCESSING、FINISH。示例值：`FINISH`
    pub status: Option<String>,
    /// 错误码，0 表示成功，其他值表示失败。示例值：`0`
    pub err_code: Option<i64>,
    /// 错误信息。示例值：`SUCCESS`
    pub message: Option<String>,
    /// 错误码，空字符串表示成功，其他值表示失败。示例值：`InvalidParameter`
    pub err_code_ext: Option<String>,
    /// 音画质重生任务进度，取值范围 [0-100]。示例值：`0`
    pub progress: Option<u64>,
    /// 音画质重生任务的输入。
    pub input: Option<RebuildMediaTaskInput>,
    /// 音画质重生任务的输出。
    pub output: Option<RebuildMediaTaskOutput>,
    /// 音画质重生输出视频的元信息。
    pub meta_data: Option<MediaMetaData>,
    /// 用于去重的识别码。示例值：`sessionid-test`
    pub session_id: Option<String>,
    /// 来源上下文，用于透传用户请求信息。示例值：`sessioncontext-test`
    pub session_context: Option<String>,
}

/// 提取溯源水印输入
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ExtractTraceWatermarkTaskInput {
    /// 需要提取水印的媒体 URL。
    pub url: Option<String>,
    /// 媒体文件 ID。Url 对应的原始媒体文件 ID。示例值：`4424135347123456789`
    pub file_id: Option<String>,
}

/// 提取溯源水印输出信息
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ExtractTraceWatermarkTaskOutput {
    /// 播放者的 ID，以十六进制表示，共6位。示例值：`5E678F`
    pub uv: Option<String>,
}

/// 提取溯源水印任务。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ExtractTraceWatermarkTask {
    /// 任务 ID。示例值：`123-xxx-xx`
    pub task_id: Option<String>,
    /// 任务状态，取值：PROCESSING、FINISH。示例值：`FINISH`
    pub status: Option<String>,
    /// 错误码，0 表示成功，其他值表示失败。示例值：`0`
    pub err_code: Option<i64>,
    /// 错误信息。示例值：`SUCCESS`
    pub message: Option<String>,
    /// 错误码，空字符串表示成功，其他值表示失败。示例值：`SUCCESS`
    pub err_code_ext: Option<String>,
    /// 提取溯源水印任务输入信息。
    pub input: Option<ExtractTraceWatermarkTaskInput>,
    /// 提取溯源水印任务输出信息。
    pub output: Option<ExtractTraceWatermarkTaskOutput>,
    /// 用于去重的识别码。示例值：`sid`
    pub session_id: Option<String>,
    /// 来源上下文，用于透传用户请求信息。示例值：`scontext`
    pub session_context: Option<String>,
}

/// 提取版权水印任务输入
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ExtractCopyRightWatermarkTaskInput {
    /// 需要提取水印的媒体 URL。示例值：`http://www.test.com`
    pub url: Option<String>,
}

/// 提取版权水印输出信息
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ExtractCopyRightWatermarkTaskOutput {
    /// 版权信息。示例值：`text`
    pub text: Option<String>,
}

/// 提取版权水印任务。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ExtractCopyRightWatermarkTask {
    /// 任务 ID。示例值：`1000000000-procedurev2-2fe36a647bfa0e6b319c545277f1405dtt0`
    pub task_id: Option<String>,
    /// 任务状态，取值：PROCESSING、FINISH。示例值：`PROCESSING`
    pub status: Option<String>,
    /// 错误码，0 表示成功，其他值表示失败。示例值：`0`
    pub err_code: Option<i64>,
    /// 错误信息。示例值：`SUCCESS`
    pub message: Option<String>,
    /// 错误码，空字符串表示成功，其他值表示失败。示例值：`InvalidParameter`
    pub err_code_ext: Option<String>,
    /// 提取版权水印任务输入信息。
    pub input: Option<ExtractCopyRightWatermarkTaskInput>,
    /// 提取版权水印任务输出信息。
    pub output: Option<ExtractCopyRightWatermarkTaskOutput>,
    /// 用于去重的识别码。示例值：`text`
    pub session_id: Option<String>,
    /// 来源上下文，用于透传用户请求信息。示例值：`text`
    pub session_context: Option<String>,
}

/// 音视频审核片段。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ReviewAudioVideoSegmentItem {
    /// 嫌疑片段起始的偏移时间，单位：秒。示例值：`0`
    pub start_time_offset: Option<f64>,
    /// 嫌疑片段结束的偏移时间，单位：秒。示例值：`10`
    pub end_time_offset: Option<f64>,
    /// 嫌疑片段涉及令人反感的信息的分数。示例值：`20`
    pub confidence: Option<f64>,
    /// 嫌疑片段鉴别涉及违规信息的结果建议，取值范围：review、block。示例值：`review`
    pub suggestion: Option<String>,
    /// 嫌疑片段最可能的违规的标签。示例值：`Terror`
    pub label: Option<String>,
    /// 违规子标签。示例值：`SubLabel`
    pub sub_label: Option<String>,
    /// 嫌疑片段违禁的形式，取值范围：Image、OCR、ASR、Voice。示例值：`Image`
    pub form: Option<String>,
    /// 当 Form 为 Image 或 OCR 时有效，表示嫌疑人物、图标或文字出现的区域坐标。示例值：`[0,0,0,0]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub area_coord_set: Vec<i64>,
    /// 当 Form 为 OCR 或 ASR 时有效，表示识别出来的 OCR 或 ASR 文本内容。示例值：`Test`
    pub text: Option<String>,
    /// 当 Form 为 OCR 或 ASR 时有效，表示嫌疑片段命中的违规关键词列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub keyword_set: Vec<String>,
    /// 嫌疑图片 URL。
    pub url: Option<String>,
    /// 嫌疑图片 URL 失效时间，使用 ISO 日期格式。示例值：`2023-06-01T00:00:00+08:00`
    pub pic_url_expire_time: Option<String>,
}

/// 音视频审核任务的输入。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ReviewAudioVideoTaskInput {
    /// 媒体文件 ID。示例值：`5285485487985271487`
    pub file_id: Option<String>,
    /// 音视频审核模板 ID。示例值：`10`
    pub definition: Option<u64>,
    /// 审核的内容，可选值：Media、Cover。示例值：`["Media"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub review_contents: Vec<String>,
}

/// 音视频审核任务的输出。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ReviewAudioVideoTaskOutput {
    /// 音视频内容审核的结果建议，取值范围：pass、review、block。示例值：`review`
    pub suggestion: Option<String>,
    /// 当 Suggestion 为 review 或 block 时有效，表示音视频最可能的违规的标签。示例值：`Porn`
    pub label: Option<String>,
    /// 当 Suggestion 为 review 或 block 时有效，表示音视频最可能的违禁的形式。示例值：`Image`
    pub form: Option<String>,
    /// 有违规信息的嫌疑的视频片段列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub segment_set: Vec<ReviewAudioVideoSegmentItem>,
    /// 涉及违规信息的嫌疑的视频片段列表文件 URL。
    pub segment_set_file_url: Option<String>,
    /// 涉及违规信息的嫌疑的视频片段列表文件 URL 失效时间，使用 ISO 日期格式。示例值：`2019-06-01T00:00:00+08:00`
    pub segment_set_file_url_expire_time: Option<String>,
    /// 封面审核结果。注意：此字段可能返回 null，表示取不到有效值。
    pub cover_review_result: Option<ReviewImageResult>,
}

/// 音视频审核任务信息。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ReviewAudioVideoTask {
    /// 任务 ID。示例值：`12567683xx-Procedure-2e1af2456351812be963e309cc133403t0`
    pub task_id: Option<String>,
    /// 任务状态，取值：PROCESSING、FINISH。示例值：`PROCESSING`
    pub status: Option<String>,
    /// 错误码，空字符串表示成功，其他值表示失败。示例值：`SourceFileError`
    pub err_code_ext: Option<String>,
    /// 错误信息。示例值：`SourceFileError`
    pub message: Option<String>,
    /// 音视频审核任务的输入。
    pub input: Option<ReviewAudioVideoTaskInput>,
    /// 音视频审核任务的输出。
    pub output: Option<ReviewAudioVideoTaskOutput>,
    /// 用于去重的识别码。示例值：`SessionId`
    pub session_id: Option<String>,
    /// 来源上下文，用于透传用户请求信息。示例值：`SessionContext`
    pub session_context: Option<String>,
}

/// 降码率任务转码结果类型
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ReduceMediaBitrateTranscodeResult {
    /// 任务状态，有 PROCESSING，SUCCESS 和 FAIL 三种。示例值：`SUCCESS`
    pub status: Option<String>,
    /// 错误码，空字符串表示成功，其他值表示失败。示例值：`SourceFileError`
    pub err_code_ext: Option<String>,
    /// 错误信息。示例值：`Success`
    pub message: Option<String>,
    /// 转码任务的输入。
    pub input: Option<TranscodeTaskInput>,
    /// 转码任务的输出。
    pub output: Option<MediaTranscodeItem>,
    /// 转码进度，取值范围 [0-100]。示例值：`100`
    pub progress: Option<u64>,
    /// 转码任务开始执行的时间，采用 ISO 日期格式。示例值：`2023-06-01T00:00:00+08:00`
    pub begin_process_time: Option<String>,
    /// 转码任务执行完毕的时间，采用 ISO 日期格式。示例值：`2023-06-02T00:00:00+08:00`
    pub finish_time: Option<String>,
}

/// 降码率任务转自适应码流结果类型
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ReduceMediaBitrateAdaptiveDynamicStreamingResult {
    /// 任务状态，有 PROCESSING，SUCCESS 和 FAIL 三种。示例值：`SUCCESS`
    pub status: Option<String>,
    /// 错误码，空字符串表示成功，其他值表示失败。示例值：`SourceFileError`
    pub err_code_ext: Option<String>,
    /// 错误信息。示例值：`Success`
    pub message: Option<String>,
    /// 对视频转自适应码流任务的输入。
    pub input: Option<AdaptiveDynamicStreamingTaskInput>,
    /// 对视频转自适应码流任务的输出。
    pub output: Option<AdaptiveDynamicStreamingInfoItem>,
}

/// 降码率任务结果
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ReduceMediaBitrateMediaProcessTaskResult {
    /// 任务的类型，可以取的值有：Transcode、AdaptiveDynamicStreaming。示例值：`Transcode`
    pub r#type: Option<String>,
    /// 降码率任务中视频转码任务的查询结果，当任务类型为 Transcode 时有效。
    pub transcode_task: Option<ReduceMediaBitrateTranscodeResult>,
    /// 降码率任务中对视频转自适应码流任务的查询结果，当任务类型为 AdaptiveDynamicStreaming 时有效。
    pub adaptive_dynamic_streaming_task: Option<ReduceMediaBitrateAdaptiveDynamicStreamingResult>,
}

/// 降码率任务信息
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ReduceMediaBitrateTask {
    /// 视频处理任务 ID。示例值：`15000xxxxx-procedurev2-e3a6d5a29038805a22e2617d39abc16btt0`
    pub task_id: Option<String>,
    /// 任务流状态，取值：PROCESSING、FINISH。示例值：`FINISH`
    pub status: Option<String>,
    /// 媒体文件 ID。示例值：`557667xxxxx96721813`
    pub file_id: Option<String>,
    /// 媒体文件名称。示例值：`a.mp4`
    pub file_name: Option<String>,
    /// 媒体文件地址。示例值：`http://example.com/xxx/xxx/a.mp4`
    pub file_url: Option<String>,
    /// 原始视频的元信息。
    pub meta_data: Option<MediaMetaData>,
    /// 降码率任务执行状态与结果。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub media_process_result_set: Vec<ReduceMediaBitrateMediaProcessTaskResult>,
    /// 任务流的优先级，取值范围为 [-10, 10]。示例值：`0`
    pub tasks_priority: Option<i64>,
    /// 任务流状态变更通知模式。Finish、None。示例值：`Finish`
    pub tasks_notify_mode: Option<String>,
    /// 来源上下文，用于透传用户请求信息。示例值：`SessionContext`
    pub session_context: Option<String>,
    /// 用于去重的识别码。示例值：`SessionId`
    pub session_id: Option<String>,
}

/// 获取文件属性任务输出
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeFileAttributesTaskOutput {
    /// 媒体文件的 Md5 值。示例值：`757a58b047367f4bab5fb92a55aba2b5`
    pub md5: Option<String>,
    /// 媒体文件的 Sha1 值。示例值：`891fedd90cac00fa0e0c183094d3306e13a7d415`
    pub sha1: Option<String>,
}

/// 获取文件属性任务信息
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeFileAttributesTask {
    /// 任务 ID。示例值：`1000000000-procedurev2-2fe36a647bfa0e6b319c545277f1405dtt0`
    pub task_id: Option<String>,
    /// 任务状态，有 PROCESSING，SUCCESS 和 FAIL 三种。示例值：`PROCESSING`
    pub status: Option<String>,
    /// 错误码，0 表示成功，其他值表示失败。示例值：`0`
    pub err_code: Option<i64>,
    /// 错误码，空字符串表示成功，其他值表示失败。示例值：`InvalidParameter`
    pub err_code_ext: Option<String>,
    /// 错误信息。示例值：`SUCCESS`
    pub message: Option<String>,
    /// 任务进度，取值范围 [0-100]。示例值：`0`
    pub progress: Option<u64>,
    /// 媒体文件 ID。示例值：`4424135347123456789`
    pub file_id: Option<String>,
    /// 获取媒体文件属性任务的输出。注意：此字段可能返回 null，表示取不到有效值。
    pub output: Option<DescribeFileAttributesTaskOutput>,
    /// 用于去重的识别码。示例值：`sessionid-test`
    pub session_id: Option<String>,
    /// 来源上下文，用于透传用户请求信息。示例值：`sessioncontext-test`
    pub session_context: Option<String>,
}

/// 音画质检测异常片段信息。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct QualityInspectItem {
    /// 异常片段起始的偏移时间，单位：秒。示例值：`0`
    pub start_time_offset: Option<f64>,
    /// 异常片段终止的偏移时间，单位：秒。示例值：`10`
    pub end_time_offset: Option<f64>,
    /// 检测出异常的区域坐标。数组包含 4 个元素 `[x1,y1,x2,y2]`。示例值：`[529,212,580,242]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub area_coord_set: Vec<i64>,
    /// 置信度，取值范围：[0, 100]。示例值：`90`
    pub confidence: Option<u64>,
}

/// 音画质检测异常结果信息。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct QualityInspectResultItem {
    /// 异常类型。示例值：`Jitter`
    pub r#type: Option<String>,
    /// 异常片段列表。该列表最多仅展示前 100 个元素。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub segment_set: Vec<QualityInspectItem>,
    /// 异常片段列表文件 URL。
    pub segment_set_file_url: Option<String>,
    /// 异常片段列表文件 URL 失效时间，使用 ISO 日期格式。示例值：`2023-09-08T02:23:29Z`
    pub segment_set_file_url_expire_time: Option<String>,
}

/// 音画质检测的格式诊断检出异常项。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct QualityInspectContainerDiagnoseResultItem {
    /// 诊断出的异常类别。示例值：`DecodeParamException`
    pub category: Option<String>,
    /// 诊断出的具体异常类型。示例值：`VideoResolutionChanged`
    pub r#type: Option<String>,
    /// 诊断出的异常级别。示例值：`Error`
    pub severity_level: Option<String>,
    /// 时间戳。示例值：`[43.708]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub timestamp_set: Vec<f64>,
}

/// 音画质检测的LLM 大模型检测发现的单条问题。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct QualityInspectLLMDetectionIssue {
    /// 问题分类标签。示例值：`Body proportion coordination`
    pub tag: Option<String>,
    /// 问题描述。
    pub description: Option<String>,
    /// 该问题的质量得分，取值范围：[0, 100]。示例值：`85`
    pub score: Option<f64>,
    /// 该问题的判断置信度，取值范围：[0, 100]。示例值：`90`
    pub confidence: Option<f64>,
    /// 问题起始时间。单位：毫秒。示例值：`28000`
    pub start_time_ms: Option<u64>,
    /// 问题结束时间。单位：毫秒。示例值：`28000`
    pub end_time_ms: Option<u64>,
    /// 附加数据（JSON 格式），如严重程度等补充信息。示例值：`{"severity":"low"}`
    pub extra_data: Option<String>,
}

/// 音画质检测的LLM 大模型单个检测项的聚合结果。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct QualityInspectLLMDetectionResultItem {
    /// 检测分类。示例值：`AIGCQualityCharacteristics`
    pub category: Option<String>,
    /// 检测分组。示例值：`AIGCAuthenticity`
    pub group: Option<String>,
    /// 检测类型名称。示例值：`BodyPoseCheck`
    pub r#type: Option<String>,
    /// 整体质量得分，范围 [0, 100]，越高表示越好。示例值：`98.75`
    pub score: Option<f64>,
    /// 判断置信度，范围 [0, 100]，越高表示越确定。示例值：`97.66304347826087`
    pub confidence: Option<f64>,
    /// 检测发现的问题列表，无问题时为空。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub issue_set: Vec<QualityInspectLLMDetectionIssue>,
}

/// 音画质检测的LLM大模型AIGC质量检测结果。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct QualityInspectLLMDetectionReport {
    /// 检测结果数量。示例值：`1`
    pub result_count: Option<u64>,
    /// 各检测项结果列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub result_set: Vec<QualityInspectLLMDetectionResultItem>,
}

/// 音画质检测任务的输入。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct QualityInspectTaskInput {
    /// 媒体文件 ID。
    pub file_id: Option<String>,
    /// 音画质检测模板 ID。示例值：`10`
    pub definition: Option<u64>,
}

/// 音画质检测任务的输出。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct QualityInspectTaskOutput {
    /// 媒体文件是否无音频轨，取值范围：0（否）、1（是）。示例值：`1`
    pub no_audio: Option<u64>,
    /// 媒体文件是否无视频轨，取值范围：0（否）、1（是）。示例值：`1`
    pub no_video: Option<u64>,
    /// 视频画面质量评分，取值范围：[0, 100]。示例值：`90`
    pub quality_evaluation_score: Option<u64>,
    /// 音画质检测出的异常项列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub quality_inspect_result_set: Vec<QualityInspectResultItem>,
    /// 视频无参考质量评分，MOS分数。示例值：`4.75`
    pub quality_evaluation_mean_opinion_score: Option<f64>,
    /// 视频美学评分，范围：`[0,100]`。示例值：`80`
    pub aesthetic_evaluation_score: Option<u64>,
    /// 格式诊断检出异常项。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub container_diagnose_result_set: Vec<QualityInspectContainerDiagnoseResultItem>,
    /// LLM 大模型 AIGC 质量检测结果。
    #[serde(rename = "LLMDetectionReport")]
    pub llm_detection_report: Option<QualityInspectLLMDetectionReport>,
}

/// 音画质检测任务信息。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct QualityInspectTask {
    /// 任务 ID。示例值：`1000000000-procedurev2-2fe36a647bfa0e6b319c545277f1405dtt0`
    pub task_id: Option<String>,
    /// 任务状态，取值：PROCESSING、FINISH。示例值：`FINISH`
    pub status: Option<String>,
    /// 错误码，空字符串表示成功，其他值表示失败。示例值：`InvalidParameter`
    pub err_code_ext: Option<String>,
    /// 错误信息。示例值：`SUCCESS`
    pub message: Option<String>,
    /// 音画质检测输入音视频的元信息。注意：此字段可能返回 null，表示取不到有效值。
    pub meta_data: Option<MediaMetaData>,
    /// 音画质检测任务输入。
    pub input: Option<QualityInspectTaskInput>,
    /// 音画质检测任务输出。
    pub output: Option<QualityInspectTaskOutput>,
    /// 用于去重的识别码。示例值：`sessionid-test`
    pub session_id: Option<String>,
    /// 来源上下文，用于透传用户请求信息。示例值：`sessioncontext-test`
    pub session_context: Option<String>,
}

/// 音画质重生任务的输入。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct QualityEnhanceTaskInput {
    /// 媒体文件 ID。
    pub file_id: Option<String>,
    /// 音画质重生模板 ID。示例值：`10`
    pub definition: Option<u64>,
}

/// 音画质重生任务输出
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct QualityEnhanceTaskOutput {
    /// 文件类型，例如 mp4、flv 等。示例值：`mp4`
    pub file_type: Option<String>,
    /// 媒体文件播放地址。示例值：`http://125.xxx.mp4`
    pub file_url: Option<String>,
    /// 媒体文件 ID。示例值：`5285485487985271487`
    pub file_id: Option<String>,
    /// 输出文件名，最长 64 个字符。缺省由系统指定生成文件名。示例值：`mediaName`
    pub media_name: Option<String>,
    /// 分类ID，用于对媒体进行分类管理。默认值：0，表示其他分类。示例值：`0`
    pub class_id: Option<i64>,
    /// 输出文件的过期时间。示例值：`9999-12-31T23:59:59Z`
    pub expire_time: Option<String>,
}

/// 音画质重生任务
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct QualityEnhanceTask {
    /// 任务 ID。示例值：`1000000000-procedurev2-2fe36a647bfa0e6b319c545277f1405dtt0`
    pub task_id: Option<String>,
    /// 任务流状态，取值：PROCESSING、FINISH。示例值：`FINISH`
    pub status: Option<String>,
    /// 错误码，0 表示成功，其他值表示失败。示例值：`0`
    pub err_code: Option<i64>,
    /// 错误信息。示例值：`SUCCESS`
    pub message: Option<String>,
    /// 错误码，空字符串表示成功，其他值表示失败。示例值：`InvalidParameter`
    pub err_code_ext: Option<String>,
    /// 音画质重生任务进度，取值范围 [0-100]。示例值：`0`
    pub progress: Option<u64>,
    /// 音画质重生任务的输入。
    pub input: Option<QualityEnhanceTaskInput>,
    /// 音画质重生任务的输出。
    pub output: Option<QualityEnhanceTaskOutput>,
    /// 音画质重生输出视频的元信息。
    pub meta_data: Option<MediaMetaData>,
    /// 用于去重的识别码。示例值：`sessionid-test`
    pub session_id: Option<String>,
    /// 来源上下文，用于透传用户请求信息。示例值：`sessioncontext-test`
    pub session_context: Option<String>,
}

/// 媒体转推事件通知消息。
///
/// 被如下接口引用：PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MediaCastEvent {
    /// 媒体转推 ID。示例值：`cid_07de729068074300011c0efe`
    pub cast_id: Option<String>,
    /// 转推状态，取值有：Working、Scheduled、Stopped、Idle。示例值：`Working`
    pub status: Option<String>,
}

/// 剪辑固化任务信息。
///
/// 被如下接口引用：PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PersistenceCompleteTask {
    /// 固化生成的媒体 ID。示例值：`4424135347900333234`
    pub file_id: Option<String>,
    /// 剪辑固化的来源。SimpleHlsClip、FastEditMedia、LiveRealTimeClip。示例值：`SimpleHlsClip`
    pub persistence_source: Option<String>,
}

/// 自适应码流任务的输入参数。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ComplexAdaptiveDynamicStreamingTaskInput {
    /// 自适应码流参数。
    pub stream_para: Option<ComplexAdaptiveDynamicStreamingTaskStreamPara>,
}

/// 自适应码流任务的输出结果。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ComplexAdaptiveDynamicStreamingTaskOutput {
    /// 自适应码流模板 ID。示例值：`10`
    pub definition: Option<u64>,
    /// 自适应码流打包格式。可选值：HLS、MPEG-DASH。示例值：`HLS`
    pub format: Option<String>,
    /// DRM 方案类型。可选值：空字符串、SimpleAES、Widevine、FairPlay。示例值：`SimpleAES`
    pub drm_type: Option<String>,
    /// 自适应码流的播放地址。
    pub url: Option<String>,
}

/// 自适应码流任务信息。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ComplexAdaptiveDynamicStreamingTaskResult {
    /// 任务状态，取值：PROCESSING、SUCCESS、FAIL。示例值：`SUCCESS`
    pub status: Option<String>,
    /// 错误码，空字符串表示成功，其他值表示失败。示例值：`InvalidParameter`
    pub err_code_ext: Option<String>,
    /// 错误信息。示例值：`SUCCESS`
    pub message: Option<String>,
    /// 转码进度，取值范围 [0-100]。示例值：`100`
    pub progress: Option<u64>,
    /// 自适应码流任务的输入。
    pub input: Option<ComplexAdaptiveDynamicStreamingTaskInput>,
    /// 自适应码流任务的输出。
    pub output: Option<ComplexAdaptiveDynamicStreamingTaskOutput>,
}

/// 自适应码流任务信息。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ComplexAdaptiveDynamicStreamingTask {
    /// 任务 ID。示例值：`1250000000-procedurev2-23b0ab79ee23ba1340b2ee55c7733563tt1`
    pub task_id: Option<String>,
    /// 任务状态，取值：PROCESSING、FINISH。示例值：`PROCESSING`
    pub status: Option<String>,
    /// 自适应码流任务的执行状态与结果，每个元素对应一个自适应码流模板。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub complex_adaptive_dynamic_streaming_task_result_set:
        Vec<ComplexAdaptiveDynamicStreamingTaskResult>,
}

/// 用于描述 MPS 视频处理任务中的返回文件结果。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MPSOutputFile {
    /// 文件类型。示例值：`AiAnalysis.DeLogo.Video`
    pub file_type: Option<String>,
    /// 存储形式。取值有：Permanent、Temporary。示例值：`Temporary`
    pub storage_mode: Option<String>,
    /// 媒体文件 ID。当 Type 为 Permanent 时有效。示例值：`5233524878`
    pub file_id: Option<String>,
    /// 结果文件的可下载 Url。示例值：`https://example.com/dir/a.mp4`
    pub url: Option<String>,
    /// 转码规格 ID。当 FileType 等于 MediaProcess.Transcode.Video时有效。示例值：`21214`
    pub definition: Option<String>,
    /// 过期时间。当 StorageMode 为 Temporary 时有效，单位为秒。示例值：`720`
    pub expired_time: Option<u64>,
}

/// MPS 子任务输出返回结果。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MPSTaskOutput {
    /// 任务返回结果中的文件类型结果。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub output_files: Vec<MPSOutputFile>,
    /// 任务返回的结果，该字段对应 MPS 任务返回中的Output结果，以 JSON 格式返回。
    pub output_text: Option<String>,
}

/// MPS 具体子任务查询结果类型。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MPSSubTaskResult {
    /// 任务类型。示例值：`AiAnalysis.DeLogo`
    pub task_type: Option<String>,
    /// 任务状态。有 PROCESSING，SUCCESS 和 FAIL 三种。示例值：`PROCESSING`
    pub status: Option<String>,
    /// 错误码。返回0时成功，其他值为失败。示例值：`0`
    pub err_code: Option<String>,
    /// 错误信息。示例值：`SUCCESS`
    pub message: Option<String>,
    /// MPS 视频处理任务输入。该字段对应 MPS 任务返回中的 Input 结果，以 JSON 格式返回。示例值：`{"Definition": 24}`
    pub input: Option<String>,
    /// MPS 视频处理任务输出。
    pub output: Option<MPSTaskOutput>,
}

/// MPS 媒体处理任务信息。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ProcessMediaByMPS {
    /// 任务 ID。示例值：`150000001-ProcessMediaByMPS-2fe36a647bfa0e6b319c545277f1405dtt0`
    pub task_id: Option<String>,
    /// 任务状态，取值：PROCESSING、FINISH。示例值：`FINISH`
    pub status: Option<String>,
    /// 错误码。源异常时返回非0错误码，返回0时请使用各个具体任务的 ErrCode。示例值：`0`
    pub err_code: Option<i64>,
    /// 错误信息。源异常时返回对应异常 Message，否则请使用各个具体任务的 Message。示例值：`SUCCESS`
    pub message: Option<String>,
    /// MPS 视频处理任务。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub sub_task_set: Vec<MPSSubTaskResult>,
}

/// 提取视频数字水印任务信息
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ExtractBlindWatermarkTask {
    /// 媒体处理任务 ID。示例值：`125xxx65-ExtractBlindWatermark-bffb15f07530b57bc1aabb01fac74bca`
    pub task_id: Option<String>,
    /// 任务流状态，取值：WAITING、PROCESSING、FINISH。示例值：`PROCESSING`
    pub status: Option<String>,
    /// 错误码，0 表示成功，其他值表示失败。示例值：`0`
    pub err_code: Option<i64>,
    /// 错误信息。示例值：`NULL`
    pub message: Option<String>,
    /// 提取数字水印的文件输入信息。
    pub input_info: Option<ExtractBlindWatermarkInputInfo>,
    /// 数字水印类型，可选值：blind-basic、blind-ab。示例值：`blind-basic`
    pub r#type: Option<String>,
    /// 标记是否检测到水印。示例值：`false`
    pub is_detected: Option<bool>,
    /// 提取出的数字水印内容，当没有检测到水印时该字段不会返回。示例值：`数字水印文本`
    pub result: Option<String>,
    /// 溯源水印提取出的播放者的 ID，以十六进制表示，共6位。示例值：`abc123`
    #[serde(rename = "ResultUV")]
    pub result_uv: Option<String>,
    /// 提取数字水印配置。
    pub extract_blind_watermark_config: Option<ExtractBlindWatermarkTaskConfig>,
    /// 来源上下文，用于透传用户请求信息。
    pub session_context: Option<String>,
    /// 用于去重的识别码。示例值：`6bb56a09278740bc80c5dc6dab783eff`
    pub session_id: Option<String>,
}

/// 对视频截图做封面任务输出类型
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CoverBySnapshotTaskOutput {
    /// 封面 URL。
    pub cover_url: Option<String>,
}

/// 视频转码任务的查询结果
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MediaProcessTaskTranscodeResult {
    /// 任务状态，有 PROCESSING，SUCCESS 和 FAIL 三种。示例值：`SUCCESS`
    pub status: Option<String>,
    /// 错误码，空字符串表示成功，其他值表示失败。示例值：`InvalidParameter`
    pub err_code_ext: Option<String>,
    /// 错误码，0 表示成功，其他值表示失败（该字段已不推荐使用，建议使用新的错误码字段 ErrCodeExt）。示例值：`0`
    pub err_code: Option<i64>,
    /// 错误信息。示例值：`SUCCESS`
    pub message: Option<String>,
    /// 转码任务的输入。
    pub input: Option<TranscodeTaskInput>,
    /// 转码任务的输出。注意：此字段可能返回 null，表示取不到有效值。
    pub output: Option<MediaTranscodeItem>,
    /// 转码进度，取值范围 [0-100]。示例值：`100`
    pub progress: Option<u64>,
    /// 转码任务开始执行的时间，采用 ISO 日期格式。示例值：`2023-09-08T02:23:29Z`
    pub begin_process_time: Option<String>,
    /// 转码任务执行完毕的时间，采用 ISO 日期格式。示例值：`2023-09-08T03:23:29Z`
    pub finish_time: Option<String>,
}

/// 转动图任务结果类型
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MediaProcessTaskAnimatedGraphicResult {
    /// 任务状态，有 PROCESSING，SUCCESS 和 FAIL 三种。示例值：`PROCESSING`
    pub status: Option<String>,
    /// 错误码，空字符串表示成功，其他值表示失败。示例值：`InvalidParameter`
    pub err_code_ext: Option<String>,
    /// 错误码，0 表示成功，其他值表示失败（该字段已不推荐使用，建议使用新的错误码字段 ErrCodeExt）。示例值：`0`
    pub err_code: Option<i64>,
    /// 错误信息。示例值：`SUCCESS`
    pub message: Option<String>,
    /// 转动图任务的输入。
    pub input: Option<AnimatedGraphicTaskInput>,
    /// 转动图任务的输出。注意：此字段可能返回 null，表示取不到有效值。
    pub output: Option<MediaAnimatedGraphicsItem>,
    /// 转动图任务进度，取值范围 [0-100]。示例值：`100`
    pub progress: Option<u64>,
    /// 转动图任务开始执行的时间，采用 ISO 日期格式。示例值：`2023-09-08T02:23:29Z`
    pub begin_process_time: Option<String>,
    /// 转动图任务执行完毕的时间，采用 ISO 日期格式。示例值：`2023-09-08T03:23:29Z`
    pub finish_time: Option<String>,
}

/// 对视频按指定时间点截图任务结果类型
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MediaProcessTaskSnapshotByTimeOffsetResult {
    /// 任务状态，有 PROCESSING，SUCCESS 和 FAIL 三种。示例值：`PROCESSING`
    pub status: Option<String>,
    /// 错误码，空字符串表示成功，其他值表示失败。示例值：`InvalidParameter`
    pub err_code_ext: Option<String>,
    /// 错误码，0 表示成功，其他值表示失败（该字段已不推荐使用，建议使用新的错误码字段 ErrCodeExt）。示例值：`0`
    pub err_code: Option<i64>,
    /// 错误信息。示例值：`SUCCESS`
    pub message: Option<String>,
    /// 对视频按指定时间点截图任务输入。
    pub input: Option<SnapshotByTimeOffsetTaskInput>,
    /// 对视频按指定时间点截图任务输出。注意：此字段可能返回 null，表示取不到有效值。
    pub output: Option<MediaSnapshotByTimeOffsetItem>,
    /// 对视频按指定时间点截图任务进度，取值范围 [0-100]。示例值：`100`
    pub progress: Option<u64>,
    /// 时间点截图任务开始执行的时间，采用 ISO 日期格式。示例值：`2023-09-08T02:23:29Z`
    pub begin_process_time: Option<String>,
    /// 时间点截图任务执行完毕的时间，采用 ISO 日期格式。示例值：`2023-09-08T03:23:29Z`
    pub finish_time: Option<String>,
}

/// 对视频做采样截图任务结果类型
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MediaProcessTaskSampleSnapshotResult {
    /// 任务状态，有 PROCESSING，SUCCESS 和 FAIL 三种。示例值：`PROCESSING`
    pub status: Option<String>,
    /// 错误码，空字符串表示成功，其他值表示失败。示例值：`InvalidParameter`
    pub err_code_ext: Option<String>,
    /// 错误码，0 表示成功，其他值表示失败（该字段已不推荐使用，建议使用新的错误码字段 ErrCodeExt）。示例值：`0`
    pub err_code: Option<i64>,
    /// 错误信息。示例值：`SUCCESS`
    pub message: Option<String>,
    /// 对视频做采样截图任务输入。
    pub input: Option<SampleSnapshotTaskInput>,
    /// 对视频做采样截图任务输出。注意：此字段可能返回 null，表示取不到有效值。
    pub output: Option<MediaSampleSnapshotItem>,
    /// 对视频做采样截图任务进度，取值范围 [0-100]。示例值：`100`
    pub progress: Option<u64>,
    /// 采样截图任务开始执行的时间，采用 ISO 日期格式。示例值：`2023-09-08T02:23:29Z`
    pub begin_process_time: Option<String>,
    /// 采样截图任务执行完毕的时间，采用 ISO 日期格式。示例值：`2023-09-08T03:23:29Z`
    pub finish_time: Option<String>,
}

/// 对视频截雪碧图任务结果类型
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MediaProcessTaskImageSpriteResult {
    /// 任务状态，有 PROCESSING，SUCCESS 和 FAIL 三种。示例值：`PROCESSING`
    pub status: Option<String>,
    /// 错误码，空字符串表示成功，其他值表示失败。示例值：`InvalidParameter`
    pub err_code_ext: Option<String>,
    /// 错误码，0 表示成功，其他值表示失败（该字段已不推荐使用，建议使用新的错误码字段 ErrCodeExt）。示例值：`0`
    pub err_code: Option<i64>,
    /// 错误信息。示例值：`SUCCESS`
    pub message: Option<String>,
    /// 对视频截雪碧图任务的输入。
    pub input: Option<ImageSpriteTaskInput>,
    /// 对视频截雪碧图任务的输出。注意：此字段可能返回 null，表示取不到有效值。
    pub output: Option<MediaImageSpriteItem>,
    /// 对视频截雪碧图任务进度，取值范围 [0-100]。示例值：`100`
    pub progress: Option<u64>,
    /// 截雪碧图任务开始执行的时间，采用 ISO 日期格式。示例值：`2023-09-08T02:23:29Z`
    pub begin_process_time: Option<String>,
    /// 截雪碧图任务执行完毕的时间，采用 ISO 日期格式。示例值：`2023-09-08T03:23:29Z`
    pub finish_time: Option<String>,
}

/// 对视频截图做封面任务结果类型
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MediaProcessTaskCoverBySnapshotResult {
    /// 任务状态，有 PROCESSING，SUCCESS 和 FAIL 三种。示例值：`PROCESSING`
    pub status: Option<String>,
    /// 错误码，空字符串表示成功，其他值表示失败。示例值：`InvalidParameter`
    pub err_code_ext: Option<String>,
    /// 错误码，0 表示成功，其他值表示失败（该字段已不推荐使用，建议使用新的错误码字段 ErrCodeExt）。示例值：`0`
    pub err_code: Option<i64>,
    /// 错误信息。示例值：`SUCCESS`
    pub message: Option<String>,
    /// 对视频截图做封面任务的输入。
    pub input: Option<CoverBySnapshotTaskInput>,
    /// 对视频截图做封面任务的输出。
    pub output: Option<CoverBySnapshotTaskOutput>,
    /// 对视频截图做封面任务进度，取值范围 [0-100]。示例值：`100`
    pub progress: Option<u64>,
    /// 截图做封面任务开始执行的时间，采用 ISO 日期格式。示例值：`2023-09-08T02:23:29Z`
    pub begin_process_time: Option<String>,
    /// 截图做封面任务执行完毕的时间，采用 ISO 日期格式。示例值：`2023-09-08T03:23:29Z`
    pub finish_time: Option<String>,
}

/// 对视频转自适应码流任务结果类型
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MediaProcessTaskAdaptiveDynamicStreamingResult {
    /// 任务状态，有 PROCESSING，SUCCESS 和 FAIL 三种。示例值：`PROCESSING`
    pub status: Option<String>,
    /// 错误码，空字符串表示成功，其他值表示失败。示例值：`InvalidParameter`
    pub err_code_ext: Option<String>,
    /// 错误码，0 表示成功，其他值表示失败（该字段已不推荐使用，建议使用新的错误码字段 ErrCodeExt）。示例值：`0`
    pub err_code: Option<i64>,
    /// 错误信息。示例值：`SUCCESS`
    pub message: Option<String>,
    /// 转自适应码流任务进度，取值范围 [0-100]。示例值：`100`
    pub progress: Option<u64>,
    /// 对视频转自适应码流任务的输入。
    pub input: Option<AdaptiveDynamicStreamingTaskInput>,
    /// 对视频转自适应码流任务的输出。
    pub output: Option<AdaptiveDynamicStreamingInfoItem>,
    /// 转自适应码流任务开始执行的时间，采用 ISO 日期格式。示例值：`2023-09-08T02:23:29Z`
    pub begin_process_time: Option<String>,
    /// 转自适应码流任务执行完毕的时间，采用 ISO 日期格式。示例值：`2023-09-08T03:23:29Z`
    pub finish_time: Option<String>,
}

/// 任务查询结果类型
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MediaProcessTaskResult {
    /// 任务的类型。示例值：`Transcode`
    pub r#type: Option<String>,
    /// 视频转码任务的查询结果，当任务类型为 Transcode 时有效。注意：此字段可能返回 null，表示取不到有效值。
    pub transcode_task: Option<MediaProcessTaskTranscodeResult>,
    /// 视频转动图任务的查询结果，当任务类型为 AnimatedGraphics 时有效。注意：此字段可能返回 null，表示取不到有效值。
    pub animated_graphic_task: Option<MediaProcessTaskAnimatedGraphicResult>,
    /// 对视频按时间点截图任务的查询结果，当任务类型为 SnapshotByTimeOffset 时有效。注意：此字段可能返回 null，表示取不到有效值。
    pub snapshot_by_time_offset_task: Option<MediaProcessTaskSnapshotByTimeOffsetResult>,
    /// 对视频采样截图任务的查询结果，当任务类型为 SampleSnapshot 时有效。注意：此字段可能返回 null，表示取不到有效值。
    pub sample_snapshot_task: Option<MediaProcessTaskSampleSnapshotResult>,
    /// 对视频截雪碧图任务的查询结果，当任务类型为 ImageSprite 时有效。注意：此字段可能返回 null，表示取不到有效值。
    pub image_sprite_task: Option<MediaProcessTaskImageSpriteResult>,
    /// 对视频截图做封面任务的查询结果，当任务类型为 CoverBySnapshot 时有效。注意：此字段可能返回 null，表示取不到有效值。
    pub cover_by_snapshot_task: Option<MediaProcessTaskCoverBySnapshotResult>,
    /// 对视频转自适应码流任务的查询结果，当任务类型为 AdaptiveDynamicStreaming 时有效。注意：此字段可能返回 null，表示取不到有效值。
    pub adaptive_dynamic_streaming_task: Option<MediaProcessTaskAdaptiveDynamicStreamingResult>,
}

/// 媒体导入知识库任务
///
/// 被如下接口引用：DescribeTaskDetail。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ImportMediaKnowledgeTask {
    /// 任务 ID。示例值：`260038383-ImportMediaKnowledge-d716b4aed5acd161bc80ec8a7fc339bat`
    pub task_id: Option<String>,
    /// 媒体文件 ID。
    pub file_id: Option<String>,
    /// 导入知识库任务的输入。
    pub input: Option<ImportMediaKnowledgeTaskInput>,
    /// 任务状态，取值：PROCESSING、FINISH。示例值：`FINISH`
    pub status: Option<String>,
    /// 错误码，0 表示成功，其他值表示失败。示例值：`70000`
    pub err_code: Option<i64>,
    /// 错误信息。示例值：`success`
    pub message: Option<String>,
}

/// 图片异步处理任务信息。
///
/// 被如下接口引用：DescribeTaskDetail。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ProcessImageAsyncInput {
    /// 图片处理的FileId。示例值：`237957913124`
    pub file_id: Option<String>,
    /// 图片URL。示例值：`https://xxx.jpeg`
    pub url: Option<String>,
    /// 图片处理参数。
    pub image_task_input: Option<ProcessImageAsyncTaskInput>,
    /// 图片处理任务的输出媒体文件配置。
    pub output_config: Option<ProcessImageAsyncOutputConfig>,
}

/// 图片异步处理任务的输出文件信息。
///
/// 被如下接口引用：DescribeTaskDetail。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ProcessImageAsyncOutputFileInfo {
    /// 输出文件名，最长 64 个字符。缺省由系统指定生成文件名。示例值：`myfile`
    pub media_name: Option<String>,
    /// 分类ID，用于对媒体进行分类管理。当 StorageMode 为 Permanent 时有效。示例值：`1`
    pub class_id: Option<i64>,
    /// 输出文件的过期时间。示例值：`2025-12-28T00:35:00Z`
    pub expire_time: Option<String>,
    /// 文件类型，例如 mp4、flv 等。示例值：`png`
    pub file_type: Option<String>,
    /// 媒体文件播放地址。
    pub file_url: Option<String>,
    /// 媒体文件 ID。当 StorageMode 为 Permanent 时有效。
    pub file_id: Option<String>,
    /// 输出视频的元信息。当 StorageMode 为 Permanent 时有效。
    pub meta_data: Option<MediaMetaData>,
}

/// 图片异步处理任务的输出。
///
/// 被如下接口引用：DescribeTaskDetail。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ProcessImageAsyncOutput {
    /// 图片异步处理任务的输出文件信息。
    pub file_info: Option<ProcessImageAsyncOutputFileInfo>,
    /// 图片理解结果。示例值：`理解图片`
    pub output_text: Option<String>,
}

/// 图片异步处理任务信息
///
/// 被如下接口引用：DescribeTaskDetail。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ProcessImageAsync {
    /// 任务 ID。示例值：`251007502-ProcessImageAsync-ca5fdd3e74c6bd1b28974b6c136de507t`
    pub task_id: Option<String>,
    /// 任务状态，取值：PROCESSING、FINISH。示例值：`FINISH`
    pub status: Option<String>,
    /// 错误码。源异常时返回非0错误码，返回0时请使用各个具体任务的 ErrCode。示例值：`70000`
    pub err_code: Option<i64>,
    /// 错误信息。示例值：`fail`
    pub message: Option<String>,
    /// 任务进度，取值范围 [0-100]。示例值：`100`
    pub progress: Option<u64>,
    /// 图片异步处理任务的输入信息。
    pub input: Option<ProcessImageAsyncInput>,
    /// 图片异步处理任务的输出信息。
    pub output: Option<ProcessImageAsyncOutput>,
    /// 用于去重的识别码。示例值：`mySessionId`
    pub session_id: Option<String>,
    /// 来源上下文，用于透传用户请求信息。示例值：`mySessionContext`
    pub session_context: Option<String>,
}

/// 印花提取配置。
///
/// 被如下接口引用：CreateProcessImageAsyncTemplate, ModifyProcessImageAsyncTemplate, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PatternConfig {
    /// 透明度阈值，取值范围：[0, 255]。默认值：30。示例值：`30`
    #[builder(into)]
    pub transparency_threshold: Option<u64>,
    /// 不透明阈值，必须大于TransparencyThreshold。取值范围：[0, 255]。默认值：127。示例值：`127`
    #[builder(into)]
    pub opaque_threshold: Option<u64>,
    /// 边缘采样步数，取值范围：[1, 10]。默认值：5。示例值：`5`
    #[builder(into)]
    pub edge_sampling_step: Option<u64>,
    /// 边缘扩展步数。默认值：5。示例值：`6`
    #[builder(into)]
    pub edge_expansion_step: Option<u64>,
    /// 边缘融合强度，取值范围：[0.0, 1.0]。默认值：0.5。示例值：`0.5`
    #[builder(into)]
    pub edge_blending_intensity: Option<f64>,
}

/// 智能抠图配置。
///
/// 被如下接口引用：CreateProcessImageAsyncTemplate, ModifyProcessImageAsyncTemplate, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AiCutOutConfig {
    /// 能力配置开关，可选值：ON、OFF。默认值：ON。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
    /// 抠图目标类型指定："foreground" / "pattern"。示例值：`foreground`
    #[builder(into)]
    pub r#type: Option<String>,
    /// 图案抠图配置。仅在Type为pattern时生效。注意：此字段可能返回 null，表示取不到有效值。
    pub pattern_config: Option<PatternConfig>,
    /// 抠图模型选择，可不填。枚举值：cutout-1.0-lite、cutout-1.0-flash。示例值：`cutout-1.0-lite`
    #[builder(into)]
    pub model: Option<String>,
}

/// 综合增强控制
///
/// 被如下接口引用：CreateProcessImageAsyncTemplate, CreateTranscodeTemplate, ModifyProcessImageAsyncTemplate, ModifyTranscodeTemplate, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ImageQualityEnhanceInfo {
    /// 综合增强控制开关，可选值：ON、OFF。示例值：`ON`
    #[builder(into)]
    pub switch: Option<String>,
    /// 综合增强类型，仅当综合增强控制开关为 ON 时有效，可选值：weak、normal、strong。默认值：weak。示例值：`weak`
    #[builder(into)]
    pub r#type: Option<String>,
}

/// 音视频处理任务信息
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ProcedureTask {
    /// 音视频处理任务 ID。
    pub task_id: Option<String>,
    /// 任务流状态，取值：PROCESSING、FINISH。示例值：`FINISH`
    pub status: Option<String>,
    /// 媒体文件 ID。
    pub file_id: Option<String>,
    /// 媒体文件名称。示例值：`MyFileName`
    pub file_name: Option<String>,
    /// 媒体文件地址。
    pub file_url: Option<String>,
    /// 原始音视频的元信息。注意：此字段可能返回 null，表示取不到有效值。
    pub meta_data: Option<MediaMetaData>,
    /// 音视频处理任务的执行状态与结果。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub media_process_result_set: Vec<MediaProcessTaskResult>,
    /// 音视频审核任务的执行状态与结果。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub ai_content_review_result_set: Vec<AiContentReviewResult>,
    /// 音视频内容分析任务的执行状态与结果。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub ai_analysis_result_set: Vec<AiAnalysisResult>,
    /// 音视频内容识别任务的执行状态与结果。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub ai_recognition_result_set: Vec<AiRecognitionResult>,
    /// 任务流的优先级，取值范围为 [-10, 10]。示例值：`10`
    pub tasks_priority: Option<i64>,
    /// 任务流状态变更通知模式。示例值：`Finish`
    pub tasks_notify_mode: Option<String>,
    /// 来源上下文，用于透传用户请求信息。
    pub session_context: Option<String>,
    /// 用于去重的识别码。
    pub session_id: Option<String>,
    /// 操作者。取值范围：System。示例值：`System`
    pub operator: Option<String>,
    /// 操作类型。取值范围：TSC。示例值：`TSC`
    pub operation_type: Option<String>,
}

/// `DescribeTaskDetailResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/33431>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeTaskDetailResponse {
    /// 任务类型。示例值：`Procedure`
    pub task_type: Option<String>,
    /// 任务状态，取值：WAITING、PROCESSING、FINISH、ABORTED。示例值：`FINISH`
    pub status: Option<String>,
    /// 任务的创建时间，采用 ISO 日期格式。示例值：`2019-02-21T08:27:42Z`
    pub create_time: Option<String>,
    /// 任务开始执行的时间，采用 ISO 日期格式。示例值：`2019-02-21T08:27:43Z`
    pub begin_process_time: Option<String>,
    /// 任务执行完毕的时间，采用 ISO 日期格式。示例值：`2019-02-21T08:27:44Z`
    pub finish_time: Option<String>,
    /// 视频处理任务信息，仅当 TaskType 为 Procedure，该字段有值。
    pub procedure_task: Option<ProcedureTask>,
    /// 视频编辑任务信息，仅当 TaskType 为 EditMedia，该字段有值。
    pub edit_media_task: Option<EditMediaTask>,
    /// 微信发布任务信息，仅当 TaskType 为 WechatPublish，该字段有值。
    pub wechat_publish_task: Option<WechatPublishTask>,
    /// 制作媒体文件任务信息，仅当 TaskType 为 ComposeMedia，该字段有值。
    pub compose_media_task: Option<ComposeMediaTask>,
    /// 视频拆条任务信息，仅当 TaskType 为 SplitMedia，该字段有值。
    pub split_media_task: Option<SplitMediaTask>,
    /// 微信小程序发布任务信息，仅当 TaskType 为 WechatMiniProgramPublish，该字段有值。
    pub wechat_mini_program_publish_task: Option<WechatMiniProgramPublishTask>,
    /// 拉取上传媒体文件任务信息，仅当 TaskType 为 PullUpload，该字段有值。
    pub pull_upload_task: Option<PullUploadTask>,
    /// 视频转码任务信息，仅当 TaskType 为 Transcode，该字段有值。
    pub transcode_task: Option<TranscodeTask2017>,
    /// 视频拼接任务信息，仅当 TaskType 为 Concat，该字段有值。
    pub concat_task: Option<ConcatTask2017>,
    /// 视频剪辑任务信息，仅当 TaskType 为 Clip，该字段有值。
    pub clip_task: Option<ClipTask2017>,
    /// 截取雪碧图任务信息，仅当 TaskType 为 ImageSprite，该字段有值。
    pub create_image_sprite_task: Option<CreateImageSpriteTask2017>,
    /// 视频指定时间点截图任务信息，仅当 TaskType 为 SnapshotByTimeOffset，该字段有值。
    pub snapshot_by_time_offset_task: Option<SnapshotByTimeOffsetTask2017>,
    /// 智能去除水印任务信息，仅当 TaskType 为 RemoveWatermark，该字段有值。
    pub remove_watermark_task: Option<RemoveWatermarkTask>,
    /// 音画质重生任务信息，仅当 TaskType 为 RebuildMedia，该字段有值。
    pub rebuild_media_task: Option<RebuildMediaTask>,
    /// 提取溯源水印任务信息，仅当 TaskType 为 ExtractTraceWatermark，该字段有值。
    pub extract_trace_watermark_task: Option<ExtractTraceWatermarkTask>,
    /// 提取版权水印任务信息，仅当 TaskType 为 ExtractCopyRightWatermark，该字段有值。
    pub extract_copy_right_watermark_task: Option<ExtractCopyRightWatermarkTask>,
    /// 音视频审核任务信息，仅当 TaskType 为 ReviewAudioVideo，该字段有值。
    pub review_audio_video_task: Option<ReviewAudioVideoTask>,
    /// 该字段已无效。
    pub reduce_media_bitrate_task: Option<ReduceMediaBitrateTask>,
    /// 获取文件属性任务信息，仅当 TaskType 为 DescribeFileAttributes，该字段有值。
    pub describe_file_attributes_task: Option<DescribeFileAttributesTask>,
    /// 音画质检测任务信息，仅当 TaskType 为 QualityInspect 时该字段有值。
    pub quality_inspect_task: Option<QualityInspectTask>,
    /// 音画质重生任务信息，仅当 TaskType 为 QualityEnhance，该字段有值。
    pub quality_enhance_task: Option<QualityEnhanceTask>,
    /// 复杂自适应码流任务信息，仅当 TaskType 为 ComplexAdaptiveDynamicStreaming，该字段有值。
    pub complex_adaptive_dynamic_streaming_task: Option<ComplexAdaptiveDynamicStreamingTask>,
    /// MPS 视频处理任务信息，仅当 TaskType 为 ProcessMediaByMPS，该字段有值。
    #[serde(rename = "ProcessMediaByMPSTask")]
    pub process_media_by_mps_task: Option<ProcessMediaByMPS>,
    /// AIGC 生图任务信息，仅当 TaskType 为 AigcImageTask，该字段有值。
    pub aigc_image_task: Option<AigcImageTask>,
    /// AIGC 生视频任务信息，仅当 TaskType 为 AigcVideoTask，该字段有值。
    pub aigc_video_task: Option<AigcVideoTask>,
    /// 媒体导入知识库任务信息，仅当 TaskType 为 ImportMediaKnowledge，该字段有值。
    pub import_media_knowledge: Option<ImportMediaKnowledgeTask>,
    /// 场景化 AIGC 生图任务信息，仅当 TaskType 为 SceneAigcImageTask，该字段有值。
    pub scene_aigc_image_task: Option<SceneAigcImageTask>,
    /// 场景化 AIGC 生视频任务信息，仅当 TaskType 为 SceneAigcVideoTask，该字段有值。
    pub scene_aigc_video_task: Option<SceneAigcVideoTask>,
    /// 图像异步处理任务信息，仅当 TaskType 为 ProcessImageAsync，该字段有值。
    pub process_image_async_task: Option<ProcessImageAsync>,
    /// 提取数字水印任务信息，仅当 TaskType 为 ExtractBlindWatermark，该字段有值。
    pub extract_blind_watermark_task: Option<ExtractBlindWatermarkTask>,
    /// 创建自定义主体信息，仅当 TaskType 为 CreateAigcAdvancedCustomElement，该字段有值。
    pub create_aigc_advanced_custom_element_task: Option<CreateAigcAdvancedCustomElementTask>,
    /// 创建自定义音色信息，仅当 TaskType 为 CreateAigcCustomVoice，该字段有值。
    pub create_aigc_custom_voice_task: Option<CreateAigcCustomVoiceTask>,
    /// 创建主体信息，仅当 TaskType 为 CreateAigcSubject，该字段有值。
    pub create_aigc_subject_task: Option<CreateAigcSubjectTask>,
    /// AIGC 视频转绘信息，仅当 TaskType 为 AigcVideoRedrawTask，该字段有值。
    pub aigc_video_redraw_task: Option<AigcVideoRedrawTask>,
    /// AIGC音效信息，仅当 TaskType 为 AigcAudioTask，该字段有值。
    pub aigc_audio_task: Option<AigcAudioTask>,
    /// AIGC 声音复刻信息，仅当 TaskType 为 CreateAigcAudioClone，该字段有值。
    pub create_aigc_audio_clone_task: Option<CreateAigcAudioCloneTask>,
    /// 异步获取 AIGC 人脸信息，仅当 TaskType 为 DescribeAigcFaceInfoAsync，该字段有值。
    pub describe_aigc_face_info_async_task: Option<DescribeAigcFaceInfoAsyncTask>,
    /// 混元 3D 任务，仅当 TaskType 为 AigcHunyuan3DTask，该字段有值。
    #[serde(rename = "AigcHunyuan3DTask")]
    pub aigc_hunyuan3_d_task: Option<AigcHunyuan3DTask>,
    /// 音色设计，仅当 TaskType 为 DesignVoiceAsync，该字段有值。
    pub design_voice_async_task: Option<DesignVoiceAsyncTask>,
    /// 音色克隆，仅当 TaskType 为 CloneVoiceAsync，该字段有值。
    pub clone_voice_async_task: Option<CloneVoiceAsyncTask>,
    /// 语音合成，仅当 TaskType 为 TextToSpeechAsync，该字段有值。
    pub text_to_speech_async_task: Option<TextToSpeechAsyncTask>,
    /// 视频翻译配音，仅当 TaskType 为VideoDubbingAsync，该字段有值。
    pub video_dubbing_async_task: Option<VideoDubbingAsyncTask>,
    /// 视频深度估算任务，仅当 TaskType 为VideoDepthEstimation，该字段有值。
    pub video_depth_estimation_task: Option<VideoDepthEstimationTask>,
    /// DNA查重任务，仅当TaskType为CreateDnaTask，该字段有值。
    #[serde(rename = "DNATask")]
    pub dna_task: Option<DNATask>,
    /// 异步按语义搜索媒体任务，仅当TaskType为SearchMediaBySemanticsAsync，该字段有值。
    pub search_media_by_semantics_async: Option<SearchMediaBySemanticsAsync>,
    /// 爆款复刻信息，仅当 TaskType 为 CloneViral 时，该字段有值。
    pub clone_viral_task: Option<CloneViralTask>,
    /// 视频形象重建任务信息，仅当 TaskType 为 VideoFaceSwap 时，该字段有值。
    pub video_face_swap_task: Option<VideoFaceSwap>,
    /// 视频人物重建任务信息，仅当 TaskType 为 VideoCharacterSwap 时，该字段有值。
    pub video_character_swap_task: Option<VideoCharacterSwap>,
}

/// 图片异步处理配置。
///
/// 被如下接口引用：CreateProcessImageAsyncTemplate, DescribeProcessImageAsyncTemplates, ModifyProcessImageAsyncTemplate, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ProcessImageAsyncTask {
    /// 图片转码输出配置。注意：此字段可能返回 null，表示取不到有效值。
    pub encode_config: Option<crate::ImageEncodeConfig>,
    /// 图片增强配置。注意：此字段可能返回 null，表示取不到有效值。
    pub enhance_config: Option<crate::ImageEnhanceConfig>,
    /// 图片美颜配置。注意：此字段可能返回 null，表示取不到有效值。
    pub beauty_config: Option<crate::ImageBeautyConfig>,
    /// Ai抠图配置
    pub ai_cut_out_config: Option<AiCutOutConfig>,
}
