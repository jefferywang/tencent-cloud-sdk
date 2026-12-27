//! 图片处理相关接口 — 请求 / 响应与相关数据类型。

use bon::Builder;
use serde::{Deserialize, Serialize};

/// 图片审核片段。
///
/// 被如下接口引用：ReviewImage。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ReviewImageSegmentItem {
    /// 嫌疑片段涉及令人反感的信息的分数。示例值：`20`
    pub confidence: Option<f64>,
    /// 嫌疑片段鉴别涉及违规信息的结果建议，取值范围：`review`（疑似违规，建议复审）、`block`（确认违规，建议封禁）。示例值：`review`
    pub suggestion: Option<String>,
    /// 嫌疑片段最可能的违规的标签，取值范围：`Porn`、`Terror`、`Polity`、`Ad`、`Illegal`、`Abuse`。示例值：`Porn`
    pub label: Option<String>,
    /// 违规子标签。示例值：`Balenciaga`
    pub sub_label: Option<String>,
    /// 嫌疑片段违禁的形式，取值范围：`Image`（画面上的人物或图标）、`OCR`（画面上的文字）。示例值：`Image`
    pub form: Option<String>,
    /// 嫌疑人物、图标或文字出现的区域坐标 (像素级)，`[x1, y1, x2, y2]`，即左上角坐标、右下角坐标。示例值：`[529,212,580,242]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub area_coord_set: Vec<i64>,
    /// 当 Form 为 OCR 时有效，表示识别出来的 OCR 文本内容。示例值：`text`
    pub text: Option<String>,
    /// 当 Form 为 OCR 时有效，表示嫌疑片段命中的违规关键词列表。示例值：`["嫌疑片段1"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub keyword_set: Vec<String>,
}

/// 图片审核结果。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents, ReviewImage。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ReviewImageResult {
    /// 图片审核的结果建议，取值范围：`pass`（建议通过）、`review`（建议复审）、`block`（建议封禁）。示例值：`review`
    pub suggestion: Option<String>,
    /// 当 Suggestion 为 review 或 block 时有效，表示最可能的违规的标签，取值范围：`Porn`、`Terror`、`Polity`、`Ad`、`Illegal`、`Abuse`。示例值：`Porn`
    pub label: Option<String>,
    /// 当 Suggestion 为 review 或 block 时有效，表示最可能的违禁的形式，取值范围：`Image`、`OCR`。示例值：`Image`
    pub form: Option<String>,
    /// 有违规信息的嫌疑的视频片段列表。该列表最多仅展示前 10 个元素。如希望获得完整结果，请从 SegmentSetFileUrl 对应的文件中获取。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub segment_set: Vec<ReviewImageSegmentItem>,
    /// 涉及违规信息的嫌疑的视频片段列表文件 URL。文件的内容为 JSON，数据结构与 SegmentSet 字段一致。（文件不会永久存储，到达 SegmentSetFileUrlExpireTime 时间点后文件将被删除）。示例值：`http://example.com/xxx/a.mp4`
    pub segment_set_file_url: Option<String>,
    /// 涉及违规信息的嫌疑的视频片段列表文件 URL 失效时间，使用 ISO 日期格式。示例值：`2019-06-01T00:00:00+08:00`
    pub segment_set_file_url_expire_time: Option<String>,
}

/// `ReviewImageRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/73217>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ReviewImageRequest {
    /// 图片审核模板 ID，取值范围：`10`：预置模板，支持检测的违规标签包括色情（Porn）、暴力（Terror）和不适宜的信息（Polity）。示例值：`10`
    pub definition: u64,
    /// 媒体文件 ID，即该文件在云点播上的全局唯一标识符。本接口要求媒体文件必须是图片格式。FileId 和 MediaStoragePath 必须提供其中一个。示例值：`5285485487985271487`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub file_id: Option<String>,
    /// 媒体的存储路径。只有 FileID + Path 模式的子应用可以通过 MediaStoragePath 发起任务。FileId 和 MediaStoragePath 必须提供其中一个。示例值：`/dir1/video.mp4`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub media_storage_path: Option<String>,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1500000001`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}

/// `ReviewImageResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/73217>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ReviewImageResponse {
    /// 图片审核任务结果。注意：此字段可能返回 null，表示取不到有效值。
    pub media_review_result: Option<ReviewImageResult>,
}
