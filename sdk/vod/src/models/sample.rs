//! AI 样本管理相关接口 — 请求 / 响应与相关数据类型。

use bon::Builder;
use serde::{Deserialize, Serialize};

/// AI 样本管理，人脸信息。
///
/// 被如下接口引用：CreatePersonSample, DescribePersonSamples, ModifyPersonSample。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AiSampleFaceInfo {
    /// 人脸图片 ID。示例值：`fid41a`
    pub face_id: Option<String>,
    /// 人脸图片地址。示例值：`http://example.com/face.png`
    pub url: Option<String>,
}

/// AI 样本管理，人脸数据操作。
///
/// 被如下接口引用：ModifyPersonSample。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct AiSampleFaceOperation {
    /// 操作类型，可选值：`add`（添加）、`delete`（删除）、`reset`（重置）。重置操作将清空该人物已有人脸数据，并添加 FaceContents 指定人脸数据。示例值：`add`
    #[builder(into)]
    pub r#type: String,
    /// 人脸 ID 集合，当 Type 为 `delete` 时，该字段必填。示例值：`["id1", "id2"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub face_ids: Option<Vec<String>>,
    /// 人脸图片 Base64 编码后的字符串集合，仅支持 jpeg、png 图片格式。当 Type 为 `add` 或 `reset` 时，该字段必填；数组长度限制：5 张图片。注意：图片必须是单人像正面人脸较清晰的照片，像素不低于 200*200。示例值：`["content1","content2"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub face_contents: Option<Vec<String>>,
}

/// AI 样本管理，处理失败的人脸信息。
///
/// 被如下接口引用：CreatePersonSample, ModifyPersonSample。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AiSampleFailFaceInfo {
    /// 对应入参 FaceContents 中错误图片下标，从 0 开始。示例值：`0`
    pub index: Option<u64>,
    /// 错误码，取值：`0`：成功；其他：失败。示例值：`0`
    pub err_code: Option<u64>,
    /// 错误描述。示例值：`Succ`
    pub message: Option<String>,
}

/// AI 样本管理，人物信息。
///
/// 被如下接口引用：CreatePersonSample, DescribePersonSamples, ModifyPersonSample。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AiSamplePerson {
    /// 人物 ID。示例值：`personId`
    pub person_id: Option<String>,
    /// 人物名称。示例值：`name`
    pub name: Option<String>,
    /// 人物描述。示例值：`desc`
    pub description: Option<String>,
    /// 人脸信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub face_info_set: Vec<AiSampleFaceInfo>,
    /// 人物标签。示例值：`["tag1", "tag2"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tag_set: Vec<String>,
    /// 应用场景。示例值：`["usage1", "usage2"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub usage_set: Vec<String>,
    /// 创建时间，使用 ISO 日期格式。示例值：`2023-09-08T02:23:29Z`
    pub create_time: Option<String>,
    /// 最后修改时间，使用 ISO 日期格式。示例值：`2023-09-08T03:23:29Z`
    pub update_time: Option<String>,
}

/// AI 样本管理，标签操作。
///
/// 被如下接口引用：ModifyPersonSample, ModifyWordSample。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct AiSampleTagOperation {
    /// 操作类型，可选值：`add`（添加）、`delete`（删除）、`reset`（重置）。示例值：`add`
    #[builder(into)]
    pub r#type: String,
    /// 标签，长度限制：128 个字符。示例值：`["tag1", "tag2"]`
    #[builder(into)]
    pub tags: Vec<String>,
}

/// AI 样本管理，关键词输出信息。
///
/// 被如下接口引用：DescribeWordSamples。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AiSampleWord {
    /// 关键词。示例值：`keyword`
    pub keyword: Option<String>,
    /// 关键词标签。示例值：`["tag1", "tag2"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tag_set: Vec<String>,
    /// 关键词应用场景。示例值：`["usage1", "usage2"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub usage_set: Vec<String>,
    /// 创建时间，使用 ISO 日期格式。示例值：`2023-09-08T02:23:29Z`
    pub create_time: Option<String>,
    /// 最后修改时间，使用 ISO 日期格式。示例值：`2023-09-08T03:23:29Z`
    pub update_time: Option<String>,
}

/// AI 样本管理，关键词输入信息。
///
/// 被如下接口引用：CreateWordSamples。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct AiSampleWordInfo {
    /// 关键词，长度限制：20 个字符。示例值：`keyword`
    #[builder(into)]
    pub keyword: String,
    /// 关键词标签。数组长度限制：20 个标签；单个标签长度限制：128 个字符。示例值：`["tag1","tag2"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tags: Option<Vec<String>>,
}

/// `CreatePersonSampleRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/34800>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreatePersonSampleRequest {
    /// 素材名称，长度限制：20 个字符。示例值：`张三`
    #[builder(into)]
    pub name: String,
    /// 素材应用场景，可选值：`Recognition`（用于内容识别，等价于 Recognition.Face）、`Review`（用于内容不适宜，等价于 Review.Face）、`All`（包含以上全部，等价于 1+2）。示例值：`["Recognition"]`
    #[builder(into)]
    pub usages: Vec<String>,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 素材描述，长度限制：1024 个字符。示例值：`华语影视男演员、导演、制片人`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub description: Option<String>,
    /// 素材图片 Base64 编码后的字符串，仅支持 jpeg、png 图片格式。数组长度限制：5 张图片。注意：图片必须是单人像五官较清晰的照片，像素不低于 200*200。示例值：`["b64abcdefg"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub face_contents: Option<Vec<String>>,
    /// 素材标签。数组长度限制：20 个标签；单个标签长度限制：128 个字符。示例值：`["star"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tags: Option<Vec<String>>,
}

/// `CreatePersonSampleResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/34800>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreatePersonSampleResponse {
    /// 素材信息。
    pub person: Option<AiSamplePerson>,
    /// 处理失败的五官定位信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub fail_face_info_set: Vec<AiSampleFailFaceInfo>,
}

/// `CreateWordSamplesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/34799>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateWordSamplesRequest {
    /// 关键词应用场景，可选值：`Recognition.Ocr`、`Recognition.Asr`、`Review.Ocr`、`Review.Asr`；可合并简写为 `Recognition`、`Review`、`All`。示例值：`["Recognition", "Review"]`
    #[builder(into)]
    pub usages: Vec<String>,
    /// 关键词，数组长度限制：100。
    #[builder(into)]
    pub words: Vec<AiSampleWordInfo>,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}

/// `DeletePersonSampleRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/34798>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeletePersonSampleRequest {
    /// 素材 ID。示例值：`10562`
    #[builder(into)]
    pub person_id: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}

/// `DeleteWordSamplesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/34797>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteWordSamplesRequest {
    /// 关键词，数组长度限制：100 个词。示例值：`["room","window"]`
    #[builder(into)]
    pub keywords: Vec<String>,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}

/// `DescribePersonSamplesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/34796>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribePersonSamplesRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 拉取的素材类型，可选值：`UserDefine`（用户自定义素材库）、`Default`（系统默认素材库）。默认值：`UserDefine`。说明：如果是拉取系统默认素材库，只能使用素材名字或者素材 ID + 素材名字的方式进行拉取，且五官图片只返回一张。示例值：`UserDefine`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub r#type: Option<String>,
    /// 素材 ID，数组长度限制：100。示例值：`["10558","22653"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub person_ids: Option<Vec<String>>,
    /// 素材名称，数组长度限制：20。示例值：`["light"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub names: Option<Vec<String>>,
    /// 素材标签，数组长度限制：20。示例值：`["good"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tags: Option<Vec<String>>,
    /// 分页偏移量，默认值：0。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 返回记录条数，默认值：100，最大值：100。示例值：`10`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribePersonSamplesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/34796>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribePersonSamplesResponse {
    /// 符合条件的记录总数。示例值：`1`
    pub total_count: u64,
    /// 人物信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub person_set: Vec<AiSamplePerson>,
}

/// `DescribeWordSamplesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/34795>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeWordSamplesRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 关键词应用场景过滤条件，可选值：`Recognition.Ocr`、`Recognition.Asr`、`Review.Ocr`、`Review.Asr`；可合并简写为 `Recognition`、`Review`。可多选，元素间关系为 or。示例值：`["Recognition","Review"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub usages: Option<Vec<String>>,
    /// 关键词过滤条件，数组长度限制：100 个词。示例值：`["keyword"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub keywords: Option<Vec<String>>,
    /// 标签过滤条件，数组长度限制：20 个词。示例值：`["tag"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tags: Option<Vec<String>>,
    /// 分页偏移量，默认值：0。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 返回记录条数，默认值：100，最大值：100。示例值：`10`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeWordSamplesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/34795>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeWordSamplesResponse {
    /// 符合条件的记录总数。示例值：`2`
    pub total_count: u64,
    /// 关键词信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub word_set: Vec<AiSampleWord>,
}

/// `ModifyPersonSampleRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/34794>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyPersonSampleRequest {
    /// 素材 ID。示例值：`10569`
    #[builder(into)]
    pub person_id: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1500000001`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 名称，长度限制：128 个字符。示例值：`张三`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 描述，长度限制：1024 个字符。示例值：`华语影视男演员、导演、制片人`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub description: Option<String>,
    /// 素材应用场景，可选值：`Recognition`（用于内容识别，等价于 Recognition.Face）、`Review`（用于不适宜的内容识别，等价于 Review.Face）、`All`（用于内容识别、不适宜的内容识别，等价于 1+2）。示例值：`["Recognition"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub usages: Option<Vec<String>>,
    /// 五官操作信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub face_operation_info: Option<AiSampleFaceOperation>,
    /// 标签操作信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tag_operation_info: Option<AiSampleTagOperation>,
}

/// `ModifyPersonSampleResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/34794>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ModifyPersonSampleResponse {
    /// 素材信息。
    pub person: Option<AiSamplePerson>,
    /// 处理失败的五官信息。注意：此字段可能返回 null，表示取不到有效值。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub fail_face_info_set: Vec<AiSampleFailFaceInfo>,
}

/// `ModifyWordSampleRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/34793>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyWordSampleRequest {
    /// 关键词，长度限制：128 个字符。示例值：`人工智能`
    #[builder(into)]
    pub keyword: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1500000001`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 关键词应用场景，可选值：`Recognition.Ocr`、`Recognition.Asr`、`Review.Ocr`、`Review.Asr`；可合并简写为 `Recognition`、`Review`、`All`。示例值：`["Review"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub usages: Option<Vec<String>>,
    /// 标签操作信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tag_operation_info: Option<AiSampleTagOperation>,
}
