//! 智能分析、识别与审核结果类型。
//!
//! 官方文档：<https://cloud.tencent.com/document/product/266/31773>

use serde::{Deserialize, Serialize};

/// 智能分类结果
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MediaAiAnalysisClassificationItem {
    /// 智能分类的类别名称。示例值：`动物`
    pub classification: Option<String>,
    /// 智能分类的可信度，取值范围是 0 到 100。示例值：`90.0`
    pub confidence: Option<f64>,
}

/// 智能封面信息
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MediaAiAnalysisCoverItem {
    /// 智能封面地址。示例值：`https://example.com/1.jpg`
    pub cover_url: Option<String>,
    /// 智能封面的可信度，取值范围是 0 到 100。示例值：`90.0`
    pub confidence: Option<f64>,
}

/// 智能按帧标签结果信息
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MediaAiAnalysisFrameTagItem {
    /// 按帧标签名称。示例值：`塔楼`
    pub tag: Option<String>,
    /// 按帧标签名称的分类列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub category_set: Vec<String>,
    /// 按帧标签的可信度，取值范围是 0 到 100。示例值：`90.0`
    pub confidence: Option<f64>,
}

/// 按帧标签片段列表
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MediaAiAnalysisFrameTagSegmentItem {
    /// 按帧标签起始的偏移时间。单位：秒。示例值：`99.0`
    pub start_time_offset: Option<f64>,
    /// 按帧标签结束的偏移时间。单位：秒。示例值：`100.0`
    pub end_time_offset: Option<f64>,
    /// 时间片段内的标签列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tag_set: Vec<MediaAiAnalysisFrameTagItem>,
}

/// 智能精彩集锦片段列表。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct HighlightSegmentItem {
    /// 置信度。示例值：`99.01`
    pub confidence: Option<f64>,
    /// 片段起始时间偏移。单位：秒。示例值：`5.0`
    pub start_time_offset: Option<f64>,
    /// 片段结束时间偏移。单位：秒。示例值：`10.0`
    pub end_time_offset: Option<f64>,
}

/// 智能精彩片段信息
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MediaAiAnalysisHighlightItem {
    /// 智能精彩集锦地址。示例值：`https://example.com/highlight`
    pub highlight_url: Option<String>,
    /// 智能精彩集锦封面地址。示例值：`https://example.com/cover`
    pub cov_img_url: Option<String>,
    /// 智能精彩集锦的可信度，取值范围是 0 到 100。示例值：`90.0`
    pub confidence: Option<f64>,
    /// 智能精彩集锦持续时间。单位：秒。示例值：`10.0`
    pub duration: Option<f64>,
    /// 智能精彩集锦子片段列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub segment_set: Vec<HighlightSegmentItem>,
}

/// 智能标签结果信息
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MediaAiAnalysisTagItem {
    /// 标签名称。示例值：`动物`
    pub tag: Option<String>,
    /// 标签的可信度，取值范围是 0 到 100。示例值：`90.0`
    pub confidence: Option<f64>,
}

/// 音视频审核 Asr 文字的嫌疑片段
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MediaContentReviewAsrTextSegmentItem {
    /// 嫌疑片段起始的偏移时间，单位：秒。示例值：`0`
    pub start_time_offset: Option<f64>,
    /// 嫌疑片段结束的偏移时间，单位：秒。示例值：`10`
    pub end_time_offset: Option<f64>,
    /// 嫌疑片段置信度。示例值：`0`
    pub confidence: Option<f64>,
    /// 嫌疑片段音视频审核的结果建议，取值范围：pass、review、block。示例值：`pass`
    pub suggestion: Option<String>,
    /// 嫌疑关键词列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub keyword_set: Vec<String>,
}

/// 音视频审核 Ocr 文字的嫌疑片段
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MediaContentReviewOcrTextSegmentItem {
    /// 嫌疑片段起始的偏移时间，单位：秒。示例值：`0`
    pub start_time_offset: Option<f64>,
    /// 嫌疑片段结束的偏移时间，单位：秒。示例值：`10`
    pub end_time_offset: Option<f64>,
    /// 嫌疑片段置信度。示例值：`0`
    pub confidence: Option<f64>,
    /// 嫌疑片段音视频审核的结果建议，取值范围：pass、review、block。示例值：`pass`
    pub suggestion: Option<String>,
    /// 嫌疑关键词列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub keyword_set: Vec<String>,
    /// 嫌疑文字出现的区域坐标 (像素级)，[x1, y1, x2, y2]。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub area_coord_set: Vec<i64>,
    /// 嫌疑图片 URL。
    pub url: Option<String>,
    /// 嫌疑图片 URL 失效时间，使用 ISO 日期格式。示例值：`2023-09-08T02:23:29Z`
    pub pic_url_expire_time: Option<String>,
}

/// 音视频审核涉及令人不适宜信息的嫌疑片段
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MediaContentReviewPoliticalSegmentItem {
    /// 嫌疑片段起始的偏移时间，单位：秒。示例值：`0`
    pub start_time_offset: Option<f64>,
    /// 嫌疑片段结束的偏移时间，单位：秒。示例值：`10`
    pub end_time_offset: Option<f64>,
    /// 嫌疑片段分数。示例值：`0`
    pub confidence: Option<f64>,
    /// 嫌疑片段涉及令人不适宜的信息的结果建议。示例值：`pass`
    pub suggestion: Option<String>,
    /// 涉及令人不适宜的信息、违规图标名字。示例值：`违规图片名字`
    pub name: Option<String>,
    /// 嫌疑片段涉及令人不适宜的信息的结果标签。示例值：`violation_photo`
    pub label: Option<String>,
    /// 嫌疑图片 URL。
    pub url: Option<String>,
    /// 涉及令人不适宜的信息、违规图标出现的区域坐标。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub area_coord_set: Vec<i64>,
    /// 嫌疑图片 URL 失效时间，使用 ISO 日期格式。示例值：`2023-09-08T02:23:29Z`
    pub pic_url_expire_time: Option<String>,
}

/// 音视频审核涉及令人反感的信息、涉及令人不安全的信息的嫌疑片段
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MediaContentReviewSegmentItem {
    /// 嫌疑片段起始的偏移时间，单位：秒。示例值：`0`
    pub start_time_offset: Option<f64>,
    /// 嫌疑片段结束的偏移时间，单位：秒。示例值：`10`
    pub end_time_offset: Option<f64>,
    /// 嫌疑片段涉及令人反感的信息的分数。示例值：`0`
    pub confidence: Option<f64>,
    /// 嫌疑片段涉及令人反感的信息的结果标签。示例值：`porn`
    pub label: Option<String>,
    /// 嫌疑片段鉴别涉及令人反感的信息的结果建议。示例值：`pass`
    pub suggestion: Option<String>,
    /// 嫌疑图片 URL。
    pub url: Option<String>,
    /// 嫌疑图片 URL 失效时间，使用 ISO 日期格式。示例值：`2023-09-08T02:23:29Z`
    pub pic_url_expire_time: Option<String>,
}

macro_rules! ai_task_input {
    ($name:ident, $doc:expr, $def_doc:expr) => {
        #[doc = $doc]
        ///
        /// 被如下接口引用：DescribeTaskDetail, PullEvents。
        ///
        /// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
        #[derive(Debug, Clone, Serialize, Deserialize, Default)]
        #[serde(rename_all = "PascalCase", default)]
        #[non_exhaustive]
        pub struct $name {
            #[doc = $def_doc]
            pub definition: Option<u64>,
        }
    };
}

ai_task_input!(
    AiAnalysisTaskClassificationInput,
    "智能分类任务输入类型",
    "视频智能分类模板 ID。示例值：`10`"
);
ai_task_input!(
    AiAnalysisTaskCoverInput,
    "智能分类任务输入类型",
    "视频智能封面模板 ID。示例值：`10`"
);
ai_task_input!(
    AiAnalysisTaskFrameTagInput,
    "智能按帧标签任务输入类型",
    "视频智能按帧标签模板 ID。示例值：`10`"
);
ai_task_input!(
    AiAnalysisTaskHighlightInput,
    "智能精彩片段任务输入类型",
    "视频智能精彩片段模板 ID。示例值：`10`"
);
ai_task_input!(
    AiAnalysisTaskTagInput,
    "智能标签任务输入类型",
    "视频智能标签模板 ID。示例值：`10`"
);

/// 智能分类结果信息
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AiAnalysisTaskClassificationOutput {
    /// 视频智能分类列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub classification_set: Vec<MediaAiAnalysisClassificationItem>,
    /// 视频智能分类列表文件 URL。
    pub classification_set_file_url: Option<String>,
    /// 视频智能分类列表文件 URL 失效时间，使用 ISO 日期格式。示例值：`2018-10-01T10:00:00Z`
    pub classification_set_file_url_expire_time: Option<String>,
}

/// 智能封面结果信息
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AiAnalysisTaskCoverOutput {
    /// 智能封面列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub cover_set: Vec<MediaAiAnalysisCoverItem>,
    /// 智能封面列表文件 URL。
    pub cover_set_file_url: Option<String>,
    /// 智能封面列表文件 URL 失效时间，使用 ISO 日期格式。示例值：`2018-10-01T10:00:00Z`
    pub cover_set_file_url_expire_time: Option<String>,
}

/// 智能按帧标签结果信息
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AiAnalysisTaskFrameTagOutput {
    /// 视频按帧标签列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub segment_set: Vec<MediaAiAnalysisFrameTagSegmentItem>,
    /// 视频按帧标签列表文件 URL。
    pub segment_set_file_url: Option<String>,
    /// 视频按帧标签列表文件 URL 失效时间，使用 ISO 日期格式。示例值：`2018-10-01T10:00:00Z`
    pub segment_set_file_url_expire_time: Option<String>,
}

/// 智能精彩片段结果信息
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AiAnalysisTaskHighlightOutput {
    /// 视频智能精彩片段列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub highlight_set: Vec<MediaAiAnalysisHighlightItem>,
    /// 视频智能精彩片段列表文件 URL。
    pub highlight_set_file_url: Option<String>,
    /// 视频智能精彩片段列表文件 URL 失效时间，使用 ISO 日期格式。示例值：`2018-10-01T10:00:00Z`
    pub highlight_set_file_url_expire_time: Option<String>,
}

/// 智能标签结果信息
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AiAnalysisTaskTagOutput {
    /// 视频智能标签列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tag_set: Vec<MediaAiAnalysisTagItem>,
    /// 视频智能标签列表文件 URL。
    pub tag_set_file_url: Option<String>,
    /// 视频智能标签列表文件 URL 失效时间，使用 ISO 日期格式。示例值：`2018-10-01T10:00:00Z`
    pub tag_set_file_url_expire_time: Option<String>,
}

macro_rules! ai_analysis_result {
    ($name:ident, $doc:expr, $input:ty, $output:ty) => {
        #[doc = $doc]
        ///
        /// 被如下接口引用：DescribeTaskDetail, PullEvents。
        ///
        /// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
        #[derive(Debug, Clone, Serialize, Deserialize, Default)]
        #[serde(rename_all = "PascalCase", default)]
        #[non_exhaustive]
        pub struct $name {
            /// 任务状态，有 PROCESSING，SUCCESS 和 FAIL 三种。示例值：`FAIL`
            pub status: Option<String>,
            /// 错误码，空字符串表示成功。示例值：`InvalidInput`
            pub err_code_ext: Option<String>,
            /// 错误码，0 表示成功（该字段已不推荐使用，建议使用 ErrCodeExt）。示例值：`40000`
            pub err_code: Option<i64>,
            /// 错误信息。示例值：`Invalid input.`
            pub message: Option<String>,
            /// 任务输入。
            pub input: Option<$input>,
            /// 任务输出。
            pub output: Option<$output>,
            /// 任务进度，取值范围 [0-100]。示例值：`100`
            pub progress: Option<u64>,
            /// 任务开始执行的时间，采用 ISO 日期格式。示例值：`2025-03-25T10:00:00Z`
            pub begin_process_time: Option<String>,
            /// 任务执行完毕的时间，采用 ISO 日期格式。示例值：`2025-03-25T11:00:00Z`
            pub finish_time: Option<String>,
        }
    };
}

ai_analysis_result!(
    AiAnalysisTaskClassificationResult,
    "智能分类任务结果类型",
    AiAnalysisTaskClassificationInput,
    AiAnalysisTaskClassificationOutput
);
ai_analysis_result!(
    AiAnalysisTaskCoverResult,
    "智能封面结果类型",
    AiAnalysisTaskCoverInput,
    AiAnalysisTaskCoverOutput
);
ai_analysis_result!(
    AiAnalysisTaskFrameTagResult,
    "智能按帧标签结果类型",
    AiAnalysisTaskFrameTagInput,
    AiAnalysisTaskFrameTagOutput
);
ai_analysis_result!(
    AiAnalysisTaskHighlightResult,
    "智能精彩片段结果类型",
    AiAnalysisTaskHighlightInput,
    AiAnalysisTaskHighlightOutput
);
ai_analysis_result!(
    AiAnalysisTaskTagResult,
    "智能标签结果类型",
    AiAnalysisTaskTagInput,
    AiAnalysisTaskTagOutput
);

/// 智能分析结果
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AiAnalysisResult {
    /// 任务的类型，可以取的值有：Classification、Cover、Tag、FrameTag、Highlight。示例值：`Classification`
    pub r#type: Option<String>,
    /// 视频内容分析智能分类任务的查询结果，当任务类型为 Classification 时有效。
    pub classification_task: Option<AiAnalysisTaskClassificationResult>,
    /// 视频内容分析智能封面任务的查询结果，当任务类型为 Cover 时有效。
    pub cover_task: Option<AiAnalysisTaskCoverResult>,
    /// 视频内容分析智能标签任务的查询结果，当任务类型为 Tag 时有效。
    pub tag_task: Option<AiAnalysisTaskTagResult>,
    /// 视频内容分析智能按帧标签任务的查询结果，当任务类型为 FrameTag 时有效。
    pub frame_tag_task: Option<AiAnalysisTaskFrameTagResult>,
    /// 视频内容分析智能精彩集锦任务的查询结果，当任务类型为 Highlight 时有效。
    pub highlight_task: Option<AiAnalysisTaskHighlightResult>,
}

ai_task_input!(
    AiReviewPoliticalAsrTaskInput,
    "音视频审核 Asr 文字涉及令人不适宜的信息、违规任务输入参数类型",
    "鉴别涉及令人不适宜信息的模板 ID。示例值：`20`"
);
ai_task_input!(
    AiReviewPoliticalOcrTaskInput,
    "音视频审核 Ocr 文字涉及令人不适宜信息的任务输入参数类型",
    "鉴别涉及令人不适宜信息的模板 ID。示例值：`20`"
);
ai_task_input!(
    AiReviewPoliticalTaskInput,
    "音视频审核涉及令人不适宜信息的任务输入参数类型",
    "鉴别涉及令人不适宜信息的模板 ID。示例值：`20`"
);
ai_task_input!(
    AiReviewPornAsrTaskInput,
    "音视频审核 Asr 文字涉及令人反感的信息的任务输入参数类型",
    "鉴别涉及令人反感的信息的模板 ID。示例值：`20`"
);
ai_task_input!(
    AiReviewPornOcrTaskInput,
    "音视频审核 Ocr 文字涉及令人反感的信息的任务输入参数类型",
    "鉴别涉及令人反感的信息的模板 ID。示例值：`20`"
);
ai_task_input!(
    AiReviewPornTaskInput,
    "音视频审核涉及令人反感的信息的任务输入参数类型",
    "鉴别涉及令人反感的信息的模板 ID。示例值：`20`"
);
ai_task_input!(
    AiReviewProhibitedAsrTaskInput,
    "音视频审核 Asr 文字鉴违禁任务输入参数类型",
    "鉴违禁模板 ID。示例值：`20`"
);
ai_task_input!(
    AiReviewProhibitedOcrTaskInput,
    "音视频审核 Ocr 文字鉴违禁任务输入参数类型",
    "鉴违禁模板 ID。示例值：`20`"
);
ai_task_input!(
    AiReviewTerrorismOcrTaskInput,
    "音视频审核 Ocr 文字涉及令人不安全的信息的任务输入参数类型",
    "鉴别涉及令人不安全的信息的模板 ID。示例值：`20`"
);
ai_task_input!(
    AiReviewTerrorismTaskInput,
    "音视频审核涉及令人不安全的信息的任务输入参数类型",
    "鉴别涉及令人不安全的信息的模板 ID。示例值：`20`"
);

macro_rules! review_asr_output {
    ($name:ident, $doc:expr) => {
        #[doc = $doc]
        ///
        /// 被如下接口引用：DescribeTaskDetail, PullEvents。
        ///
        /// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
        #[derive(Debug, Clone, Serialize, Deserialize, Default)]
        #[serde(rename_all = "PascalCase", default)]
        #[non_exhaustive]
        pub struct $name {
            /// 评分，分值为0到100。示例值：`0`
            pub confidence: Option<f64>,
            /// 结果建议，取值范围：pass、review、block。示例值：`pass`
            pub suggestion: Option<String>,
            /// 嫌疑的视频片段列表。
            #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
            pub segment_set: Vec<MediaContentReviewAsrTextSegmentItem>,
            /// 嫌疑的视频片段列表文件 URL。
            pub segment_set_file_url: Option<String>,
            /// 嫌疑的视频片段列表文件 URL 失效时间，使用 ISO 日期格式。示例值：`2018-10-01T10:00:00Z`
            pub segment_set_file_url_expire_time: Option<String>,
        }
    };
}

macro_rules! review_ocr_output {
    ($name:ident, $doc:expr) => {
        #[doc = $doc]
        ///
        /// 被如下接口引用：DescribeTaskDetail, PullEvents。
        ///
        /// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
        #[derive(Debug, Clone, Serialize, Deserialize, Default)]
        #[serde(rename_all = "PascalCase", default)]
        #[non_exhaustive]
        pub struct $name {
            /// 评分，分值为0到100。示例值：`0`
            pub confidence: Option<f64>,
            /// 结果建议，取值范围：pass、review、block。示例值：`pass`
            pub suggestion: Option<String>,
            /// 嫌疑的视频片段列表。
            #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
            pub segment_set: Vec<MediaContentReviewOcrTextSegmentItem>,
            /// 嫌疑的视频片段列表文件 URL。
            pub segment_set_file_url: Option<String>,
            /// 嫌疑的视频片段列表文件 URL 失效时间，使用 ISO 日期格式。示例值：`2018-10-01T10:00:00Z`
            pub segment_set_file_url_expire_time: Option<String>,
        }
    };
}

review_asr_output!(
    AiReviewPoliticalAsrTaskOutput,
    "Asr 文字涉及令人不适宜的信息"
);
review_ocr_output!(
    AiReviewPoliticalOcrTaskOutput,
    "Ocr 文字涉及令人不适宜的信息"
);
review_asr_output!(AiReviewPornAsrTaskOutput, "Asr 文字涉及令人反感的信息");
review_ocr_output!(AiReviewPornOcrTaskOutput, "Ocr 文字涉及令人反感的信息");
review_asr_output!(AiReviewProhibitedAsrTaskOutput, "Asr 文字涉违禁信息");
review_ocr_output!(AiReviewProhibitedOcrTaskOutput, "Ocr 文字涉违禁信息");
review_ocr_output!(
    AiReviewTerrorismOcrTaskOutput,
    "Ocr 文字涉及令人不安全的信息"
);

/// 涉及令人不适宜的信息
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AiReviewPoliticalTaskOutput {
    /// 视频涉及令人不适宜信息的评分，分值为0到100。示例值：`0`
    pub confidence: Option<f64>,
    /// 涉及令人不适宜信息的结果建议，取值范围：pass、review、block。示例值：`pass`
    pub suggestion: Option<String>,
    /// 视频涉及令人不适宜信息的结果标签。示例值：`violation_photo`
    pub label: Option<String>,
    /// 有涉及令人不适宜信息嫌疑的视频片段列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub segment_set: Vec<MediaContentReviewPoliticalSegmentItem>,
    /// 有涉及令人不适宜的信息嫌疑的视频片段列表文件 URL。
    pub segment_set_file_url: Option<String>,
    /// 有涉及令人不适宜的信息嫌疑的视频片段列表文件 URL 失效时间。示例值：`2018-10-01T10:00:00Z`
    pub segment_set_file_url_expire_time: Option<String>,
}

/// 鉴别涉及令人反感的信息的结果信息
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AiReviewPornTaskOutput {
    /// 视频鉴别涉及令人反感的信息的评分，分值为0到100。示例值：`0`
    pub confidence: Option<f64>,
    /// 鉴别涉及令人反感的信息的结果建议。示例值：`pass`
    pub suggestion: Option<String>,
    /// 视频鉴别涉及令人反感的信息的结果标签。示例值：`porn`
    pub label: Option<String>,
    /// 有涉及令人反感的信息的嫌疑的视频片段列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub segment_set: Vec<MediaContentReviewSegmentItem>,
    /// 涉及令人反感的信息的嫌疑的视频片段列表文件 URL。
    pub segment_set_file_url: Option<String>,
    /// 涉及令人反感的信息的嫌疑的视频片段列表文件 URL 失效时间。示例值：`2018-10-01T10:00:00Z`
    pub segment_set_file_url_expire_time: Option<String>,
}

/// 暴恐信息
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AiReviewTerrorismTaskOutput {
    /// 视频暴恐评分，分值为0到100。示例值：`20`
    pub confidence: Option<f64>,
    /// 暴恐结果建议，取值范围：pass、review、block。示例值：`pass`
    pub suggestion: Option<String>,
    /// 视频暴恐结果标签。示例值：`crowd`
    pub label: Option<String>,
    /// 有暴恐嫌疑的视频片段列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub segment_set: Vec<MediaContentReviewSegmentItem>,
    /// 暴恐嫌疑的视频片段列表文件 URL。
    pub segment_set_file_url: Option<String>,
    /// 暴恐嫌疑的视频片段列表文件 URL 失效时间。示例值：`2018-10-01T10:00:00Z`
    pub segment_set_file_url_expire_time: Option<String>,
}

macro_rules! review_task_result {
    ($name:ident, $doc:expr, $input:ty, $output:ty) => {
        #[doc = $doc]
        ///
        /// 被如下接口引用：DescribeTaskDetail, PullEvents。
        ///
        /// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
        #[derive(Debug, Clone, Serialize, Deserialize, Default)]
        #[serde(rename_all = "PascalCase", default)]
        #[non_exhaustive]
        pub struct $name {
            /// 任务状态，有 PROCESSING，SUCCESS 和 FAIL 三种。示例值：`PROCESSING`
            pub status: Option<String>,
            /// 错误码，空字符串表示成功。示例值：`InvalidInput`
            pub err_code_ext: Option<String>,
            /// 错误码，0 表示成功。示例值：`0`
            pub err_code: Option<i64>,
            /// 错误信息。示例值：`text`
            pub message: Option<String>,
            /// 任务输入。
            pub input: Option<$input>,
            /// 任务输出。
            pub output: Option<$output>,
            /// 任务进度，取值范围 [0-100]。示例值：`100`
            pub progress: Option<u64>,
        }
    };
}

review_task_result!(
    AiReviewTaskPoliticalAsrResult,
    "音视频审核 Asr 文字涉及令人不适宜信息、违规任务结果类型",
    AiReviewPoliticalAsrTaskInput,
    AiReviewPoliticalAsrTaskOutput
);
review_task_result!(
    AiReviewTaskPoliticalOcrResult,
    "音视频审核 Ocr 文字涉及令人不适宜信息、违规任务结果类型",
    AiReviewPoliticalOcrTaskInput,
    AiReviewPoliticalOcrTaskOutput
);
review_task_result!(
    AiReviewTaskPoliticalResult,
    "音视频审核涉及令人不适宜信息的任务结果类型",
    AiReviewPoliticalTaskInput,
    AiReviewPoliticalTaskOutput
);
review_task_result!(
    AiReviewTaskPornAsrResult,
    "音视频审核 Asr 文字涉及令人反感的信息的任务结果类型",
    AiReviewPornAsrTaskInput,
    AiReviewPornAsrTaskOutput
);
review_task_result!(
    AiReviewTaskPornOcrResult,
    "音视频审核 Ocr 文字涉及令人反感的信息的任务结果类型",
    AiReviewPornOcrTaskInput,
    AiReviewPornOcrTaskOutput
);
review_task_result!(
    AiReviewTaskPornResult,
    "音视频审核涉及令人反感的信息的任务结果类型",
    AiReviewPornTaskInput,
    AiReviewPornTaskOutput
);
review_task_result!(
    AiReviewTaskProhibitedAsrResult,
    "音视频审核 Asr 文字鉴违禁任务结果类型",
    AiReviewProhibitedAsrTaskInput,
    AiReviewProhibitedAsrTaskOutput
);
review_task_result!(
    AiReviewTaskProhibitedOcrResult,
    "音视频审核 Ocr 文字鉴违禁任务结果类型",
    AiReviewProhibitedOcrTaskInput,
    AiReviewProhibitedOcrTaskOutput
);
review_task_result!(
    AiReviewTaskTerrorismOcrResult,
    "音视频审核 Ocr 文字鉴别涉及令人不安全的信息的任务结果类型",
    AiReviewTerrorismOcrTaskInput,
    AiReviewTerrorismOcrTaskOutput
);
review_task_result!(
    AiReviewTaskTerrorismResult,
    "音视频审核涉及令人不安全的信息的任务结果类型",
    AiReviewTerrorismTaskInput,
    AiReviewTerrorismTaskOutput
);

/// 音视频审核结果
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AiContentReviewResult {
    /// 任务的类型。示例值：`Porn`
    pub r#type: Option<String>,
    /// 视频音视频审核任务（画面涉及令人反感的信息）的查询结果，当任务类型为 Porn 时有效。
    pub porn_task: Option<AiReviewTaskPornResult>,
    /// 视频音视频审核任务（画面涉及令人不安全的信息）的查询结果，当任务类型为 Terrorism 时有效。
    pub terrorism_task: Option<AiReviewTaskTerrorismResult>,
    /// 视频音视频审核任务（画面涉及令人不适宜的信息）的查询结果，当任务类型为 Political 时有效。
    pub political_task: Option<AiReviewTaskPoliticalResult>,
    /// 视频音视频审核任务（Asr 文字涉及令人反感的信息）的查询结果，当任务类型为 Porn.Asr 时有效。
    pub porn_asr_task: Option<AiReviewTaskPornAsrResult>,
    /// 视频音视频审核任务（Ocr 文字涉及令人反感的信息）的查询结果，当任务类型为 Porn.Ocr 时有效。
    pub porn_ocr_task: Option<AiReviewTaskPornOcrResult>,
    /// 视频音视频审核任务（Asr 文字涉及令人不适宜的信息）的查询结果，当任务类型为 Political.Asr 时有效。
    pub political_asr_task: Option<AiReviewTaskPoliticalAsrResult>,
    /// 视频音视频审核任务（Ocr 文字涉及令人不适宜的信息）的查询结果，当任务类型为 Political.Ocr 时有效。
    pub political_ocr_task: Option<AiReviewTaskPoliticalOcrResult>,
    /// 视频音视频审核任务（Ocr 文字涉及令人不安全的信息）的查询结果，当任务类型为 Terrorism.Ocr 时有效。
    pub terrorism_ocr_task: Option<AiReviewTaskTerrorismOcrResult>,
    /// 视频音视频审核 Ocr 文字鉴违禁任务的查询结果，当任务类型为 Prohibited.Ocr 时有效。
    pub prohibited_ocr_task: Option<AiReviewTaskProhibitedOcrResult>,
    /// 视频音视频审核 Asr 文字鉴违禁任务的查询结果，当任务类型为 Prohibited.Asr 时有效。
    pub prohibited_asr_task: Option<AiReviewTaskProhibitedAsrResult>,
}

ai_task_input!(
    AiRecognitionTaskAsrFullTextResultInput,
    "语音全文识别的输入",
    "语音全文识别模板 ID。示例值：`10`"
);
ai_task_input!(
    AiRecognitionTaskAsrTranslateResultInput,
    "语音翻译的输入",
    "语音翻译模板 ID。示例值：`10`"
);
ai_task_input!(
    AiRecognitionTaskAsrWordsResultInput,
    "语音关键词识别输入",
    "语音关键词识别模板 ID。示例值：`10`"
);
ai_task_input!(
    AiRecognitionTaskFaceResultInput,
    "人脸识别输入",
    "人脸识别模板 ID。示例值：`10`"
);
ai_task_input!(
    AiRecognitionTaskHeadTailResultInput,
    "视频片头片尾识别的输入",
    "视频片头片尾识别模板 ID。示例值：`10`"
);
ai_task_input!(
    AiRecognitionTaskObjectResultInput,
    "物体识别任务输入类型",
    "物体识别模板 ID。示例值：`10`"
);
ai_task_input!(
    AiRecognitionTaskOcrFullTextResultInput,
    "文本全文识别输入",
    "文本全文识别模板 ID。示例值：`10`"
);
ai_task_input!(
    AiRecognitionTaskOcrWordsResultInput,
    "文本关键词识别输入",
    "文本关键词识别模板 ID。示例值：`10`"
);
ai_task_input!(
    AiRecognitionTaskSegmentResultInput,
    "视频拆条输入",
    "视频拆条模板 ID。示例值：`10`"
);

/// 字幕信息。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AiRecognitionTaskAsrFullTextResultOutputSubtitleItem {
    /// 媒资字幕 ID，用于媒资字幕管理，仅当 Format 为 vtt 时有效。示例值：`7iSNv9`
    pub id: Option<String>,
    /// 媒资字幕名字，用于播放器展示，仅当 Format 为 vtt 时有效。示例值：`en`
    pub name: Option<String>,
    /// 字幕语言。示例值：`en`
    pub language: Option<String>,
    /// 字幕文件格式，取值范围：vtt、srt。示例值：`vtt`
    pub format: Option<String>,
    /// 字幕文件 Url。
    pub url: Option<String>,
}

/// 语音全文识别片段。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AiRecognitionTaskAsrFullTextSegmentItem {
    /// 识别片段置信度。取值：0~100。示例值：`99`
    pub confidence: Option<f64>,
    /// 识别片段起始的偏移时间，单位：秒。示例值：`92.459`
    pub start_time_offset: Option<f64>,
    /// 识别片段终止的偏移时间，单位：秒。示例值：`92.859`
    pub end_time_offset: Option<f64>,
    /// 识别文本。示例值：`什么时候？`
    pub text: Option<String>,
}

/// 语音全文识别结果。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AiRecognitionTaskAsrFullTextResultOutput {
    /// 语音全文识别片段列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub segment_set: Vec<AiRecognitionTaskAsrFullTextSegmentItem>,
    /// 语音全文识别片段列表文件 URL。
    pub segment_set_file_url: Option<String>,
    /// 语音全文识别片段列表文件 URL 失效时间，使用 ISO 日期格式。示例值：`2018-10-01T10:00:00Z`
    pub segment_set_file_url_expire_time: Option<String>,
    /// 生成的字幕列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub subtitle_set: Vec<AiRecognitionTaskAsrFullTextResultOutputSubtitleItem>,
    /// 生成的字幕文件 Url，对应语音全文识别任务控制参数 SubtitleFormat。示例值：`http://123xxx`
    pub subtitle_url: Option<String>,
}

/// 语音翻译识别片段。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AiRecognitionTaskAsrTranslateSegmentItem {
    /// 语音翻译识别片段置信度。取值：0~100。示例值：`100`
    pub confidence: Option<f64>,
    /// 语音翻译识别片段起始的偏移时间，单位：秒。示例值：`92.459`
    pub start_time_offset: Option<f64>,
    /// 语音翻译识别片段终止的偏移时间，单位：秒。示例值：`92.859`
    pub end_time_offset: Option<f64>,
    /// 识别文本。示例值：`什么时候？`
    pub text: Option<String>,
    /// 翻译文本。示例值：`When?`
    pub translation: Option<String>,
}

/// 语音翻译结果。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AiRecognitionTaskAsrTranslateResultOutput {
    /// 语音翻译片段列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub segment_set: Vec<AiRecognitionTaskAsrTranslateSegmentItem>,
    /// 语音翻译片段列表文件 URL。
    pub segment_set_file_url: Option<String>,
    /// 语音翻译片段列表文件 URL 失效时间，使用 ISO 日期格式。示例值：`2018-10-01T10:00:00Z`
    pub segment_set_file_url_expire_time: Option<String>,
    /// 生成的字幕列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub subtitle_set: Vec<AiRecognitionTaskAsrFullTextResultOutputSubtitleItem>,
}

/// 语音识别片段。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AiRecognitionTaskAsrWordsSegmentItem {
    /// 识别片段起始的偏移时间，单位：秒。示例值：`92.459`
    pub start_time_offset: Option<f64>,
    /// 识别片段终止的偏移时间，单位：秒。示例值：`92.859`
    pub end_time_offset: Option<f64>,
    /// 识别片段置信度。取值：0~100。示例值：`99`
    pub confidence: Option<f64>,
}

/// 语音关键词识别结果。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AiRecognitionTaskAsrWordsResultItem {
    /// 语音关键词。示例值：`when`
    pub word: Option<String>,
    /// 语音关键词出现的时间片段列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub segment_set: Vec<AiRecognitionTaskAsrWordsSegmentItem>,
}

/// 语音关键词识别输出。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AiRecognitionTaskAsrWordsResultOutput {
    /// 语音关键词识别结果集。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub result_set: Vec<AiRecognitionTaskAsrWordsResultItem>,
    /// 语音关键词识别结果集文件 URL。
    pub result_set_file_url: Option<String>,
    /// 语音关键词识别结果集文件 URL 失效时间，使用 ISO 日期格式。示例值：`2018-10-01T10:00:00Z`
    pub result_set_file_url_expire_time: Option<String>,
}

/// 人脸识别结果片段
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AiRecognitionTaskFaceSegmentItem {
    /// 识别片段起始的偏移时间，单位：秒。示例值：`92.459`
    pub start_time_offset: Option<f64>,
    /// 识别片段终止的偏移时间，单位：秒。示例值：`92.859`
    pub end_time_offset: Option<f64>,
    /// 识别片段置信度。取值：0~100。示例值：`99`
    pub confidence: Option<f64>,
    /// 识别结果的区域坐标。数组包含 4 个元素 `[x1,y1,x2,y2]`。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub area_coord_set: Vec<i64>,
}

/// 人脸识别结果
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AiRecognitionTaskFaceResultItem {
    /// 人物唯一标识 ID。示例值：`8000`
    pub id: Option<String>,
    /// 人物库类型：Default、UserDefine。示例值：`UserDefine`
    pub r#type: Option<String>,
    /// 人物名称。示例值：`张亮`
    pub name: Option<String>,
    /// 人物出现的片段结果集。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub segment_set: Vec<AiRecognitionTaskFaceSegmentItem>,
}

/// 智能人脸识别输出。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AiRecognitionTaskFaceResultOutput {
    /// 智能人脸识别结果集。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub result_set: Vec<AiRecognitionTaskFaceResultItem>,
    /// 智能人脸识别结果集文件 URL。
    pub result_set_file_url: Option<String>,
    /// 智能人脸识别结果集文件 URL 失效时间，使用 ISO 日期格式。示例值：`2018-10-01T10:00:00Z`
    pub result_set_file_url_expire_time: Option<String>,
}

/// 视频片头片尾识别输出。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AiRecognitionTaskHeadTailResultOutput {
    /// 片头识别置信度。取值：0~100。示例值：`99`
    pub head_confidence: Option<f64>,
    /// 视频片头的结束时间点，单位：秒。示例值：`10.0`
    pub head_time_offset: Option<f64>,
    /// 片尾识别置信度。取值：0~100。示例值：`99`
    pub tail_confidence: Option<f64>,
    /// 视频片尾的开始时间点，单位：秒。示例值：`100.0`
    pub tail_time_offset: Option<f64>,
}

/// 物体识别结果片段。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AiRecognitionTaskObjectSegmentItem {
    /// 识别片段起始的偏移时间，单位：秒。示例值：`0`
    pub start_time_offset: Option<f64>,
    /// 识别片段终止的偏移时间，单位：秒。示例值：`10`
    pub end_time_offset: Option<f64>,
    /// 识别片段置信度。取值：0~100。示例值：`90`
    pub confidence: Option<f64>,
    /// 识别结果的区域坐标。数组包含 4 个元素 `[x1,y1,x2,y2]`。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub area_coord_set: Vec<i64>,
}

/// 单个物体识别结果。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AiRecognitionTaskObjectResultItem {
    /// 识别的物体名称。示例值：`眼镜`
    pub name: Option<String>,
    /// 物体出现的片段列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub recognition_segment_set: Vec<AiRecognitionTaskObjectSegmentItem>,
}

/// 智能物体识别输出。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AiRecognitionTaskObjectResultOutput {
    /// 智能物体识别结果集。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub result_set: Vec<AiRecognitionTaskObjectResultItem>,
    /// 智能物体识别结果集文件 URL。
    pub result_set_file_url: Option<String>,
    /// 智能物体识别结果集文件 URL 失效时间，使用 ISO 日期格式。示例值：`2018-10-01T10:00:00Z`
    pub result_set_file_url_expire_time: Option<String>,
}

/// 文本全文识别片段文本。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AiRecognitionTaskOcrFullTextSegmentTextItem {
    /// 识别片段置信度。取值：0~100。示例值：`99`
    pub confidence: Option<f64>,
    /// 识别结果的区域坐标。数组包含 4 个元素 `[x1,y1,x2,y2]`。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub area_coord_set: Vec<i64>,
    /// 识别文本。示例值：`when`
    pub text: Option<String>,
}

/// 文本全文识别片段。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AiRecognitionTaskOcrFullTextSegmentItem {
    /// 识别片段起始的偏移时间，单位：秒。示例值：`10.0`
    pub start_time_offset: Option<f64>,
    /// 识别片段终止的偏移时间，单位：秒。示例值：`20.0`
    pub end_time_offset: Option<f64>,
    /// 识别片段结果集。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub text_set: Vec<AiRecognitionTaskOcrFullTextSegmentTextItem>,
}

/// 文本全文识别输出。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AiRecognitionTaskOcrFullTextResultOutput {
    /// 文本全文识别结果集。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub segment_set: Vec<AiRecognitionTaskOcrFullTextSegmentItem>,
    /// 文本全文识别结果集文件 URL。
    pub segment_set_file_url: Option<String>,
    /// 文本全文识别结果集文件 URL 失效时间，使用 ISO 日期格式。示例值：`2018-10-01T10:00:00Z`
    pub segment_set_file_url_expire_time: Option<String>,
}

/// 文本识别片段。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AiRecognitionTaskOcrWordsSegmentItem {
    /// 识别片段起始的偏移时间，单位：秒。示例值：`92.459`
    pub start_time_offset: Option<f64>,
    /// 识别片段终止的偏移时间，单位：秒。示例值：`92.859`
    pub end_time_offset: Option<f64>,
    /// 识别片段置信度。取值：0~100。示例值：`99`
    pub confidence: Option<f64>,
    /// 识别结果的区域坐标。数组包含 4 个元素 `[x1,y1,x2,y2]`。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub area_coord_set: Vec<i64>,
}

/// 文本关键词识别结果。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AiRecognitionTaskOcrWordsResultItem {
    /// 文本关键词。示例值：`when`
    pub word: Option<String>,
    /// 文本关键出现的片段列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub segment_set: Vec<AiRecognitionTaskOcrWordsSegmentItem>,
}

/// 文本关键词识别输出。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AiRecognitionTaskOcrWordsResultOutput {
    /// 文本关键词识别结果集。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub result_set: Vec<AiRecognitionTaskOcrWordsResultItem>,
    /// 文本关键词识别结果集文件 URL。
    pub result_set_file_url: Option<String>,
    /// 文本关键词识别结果集文件 URL 失效时间，使用 ISO 日期格式。示例值：`2018-10-01T10:00:00Z`
    pub result_set_file_url_expire_time: Option<String>,
}

/// 视频拆条片段。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AiRecognitionTaskSegmentSegmentItem {
    /// 文件 ID。仅当处理的是点播文件并且拆条生成的子片段为点播文件时有效。
    pub file_id: Option<String>,
    /// 视频拆条片段 Url。
    pub segment_url: Option<String>,
    /// 拆条片段置信度。取值：0~100。示例值：`99`
    pub confidence: Option<f64>,
    /// 拆条片段起始的偏移时间，单位：秒。示例值：`10.0`
    pub start_time_offset: Option<f64>,
    /// 拆条片段终止的偏移时间，单位：秒。示例值：`100.0`
    pub end_time_offset: Option<f64>,
    /// 拆条封面图片 Url。
    pub cov_img_url: Option<String>,
    /// 特殊字段，请忽略。示例值：`nouse`
    pub special_info: Option<String>,
}

/// 视频拆条输出。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AiRecognitionTaskSegmentResultOutput {
    /// 视频拆条片段列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub segment_set: Vec<AiRecognitionTaskSegmentSegmentItem>,
    /// 视频拆条片段列表文件 URL。
    pub segment_set_file_url: Option<String>,
    /// 视频拆条片段列表文件 URL 失效时间，使用 ISO 日期格式。示例值：`2018-10-01T10:00:00Z`
    pub segment_set_file_url_expire_time: Option<String>,
}

ai_analysis_result!(
    AiRecognitionTaskAsrFullTextResult,
    "语音全文识别结果",
    AiRecognitionTaskAsrFullTextResultInput,
    AiRecognitionTaskAsrFullTextResultOutput
);
ai_analysis_result!(
    AiRecognitionTaskAsrTranslateResult,
    "语音翻译结果",
    AiRecognitionTaskAsrTranslateResultInput,
    AiRecognitionTaskAsrTranslateResultOutput
);
ai_analysis_result!(
    AiRecognitionTaskAsrWordsResult,
    "语音关键词识别结果",
    AiRecognitionTaskAsrWordsResultInput,
    AiRecognitionTaskAsrWordsResultOutput
);
ai_analysis_result!(
    AiRecognitionTaskFaceResult,
    "人脸识别结果",
    AiRecognitionTaskFaceResultInput,
    AiRecognitionTaskFaceResultOutput
);
ai_analysis_result!(
    AiRecognitionTaskHeadTailResult,
    "视频片头片尾识别结果",
    AiRecognitionTaskHeadTailResultInput,
    AiRecognitionTaskHeadTailResultOutput
);
ai_analysis_result!(
    AiRecognitionTaskObjectResult,
    "物体识别结果",
    AiRecognitionTaskObjectResultInput,
    AiRecognitionTaskObjectResultOutput
);
ai_analysis_result!(
    AiRecognitionTaskOcrFullTextResult,
    "文本全文识别结果",
    AiRecognitionTaskOcrFullTextResultInput,
    AiRecognitionTaskOcrFullTextResultOutput
);
ai_analysis_result!(
    AiRecognitionTaskOcrWordsResult,
    "文本关键识别结果",
    AiRecognitionTaskOcrWordsResultInput,
    AiRecognitionTaskOcrWordsResultOutput
);
ai_analysis_result!(
    AiRecognitionTaskSegmentResult,
    "视频拆条结果",
    AiRecognitionTaskSegmentResultInput,
    AiRecognitionTaskSegmentResultOutput
);

/// 智能识别结果。
///
/// 被如下接口引用：DescribeTaskDetail, PullEvents。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AiRecognitionResult {
    /// 任务的类型。示例值：`FaceRecognition`
    pub r#type: Option<String>,
    /// 视频片头片尾识别结果，当 Type 为 HeadTailRecognition 时有效。
    pub head_tail_task: Option<AiRecognitionTaskHeadTailResult>,
    /// 视频拆条识别结果，当 Type 为 SegmentRecognition 时有效。
    pub segment_task: Option<AiRecognitionTaskSegmentResult>,
    /// 人脸识别结果，当 Type 为 FaceRecognition 时有效。
    pub face_task: Option<AiRecognitionTaskFaceResult>,
    /// 语音关键词识别结果，当 Type 为 AsrWordsRecognition 时有效。
    pub asr_words_task: Option<AiRecognitionTaskAsrWordsResult>,
    /// 语音全文识别结果，当 Type 为 AsrFullTextRecognition 时有效。
    pub asr_full_text_task: Option<AiRecognitionTaskAsrFullTextResult>,
    /// 语音翻译结果，当 Type 为 AsrTranslateRecognition 时有效。
    pub asr_translate_task: Option<AiRecognitionTaskAsrTranslateResult>,
    /// 文本关键词识别结果，当 Type 为 OcrWordsRecognition 时有效。
    pub ocr_words_task: Option<AiRecognitionTaskOcrWordsResult>,
    /// 文本全文识别结果，当 Type 为 OcrFullTextRecognition 时有效。
    pub ocr_full_text_task: Option<AiRecognitionTaskOcrFullTextResult>,
    /// 物体识别结果，当 Type 为 ObjectRecognition 时有效。
    pub object_task: Option<AiRecognitionTaskObjectResult>,
}
