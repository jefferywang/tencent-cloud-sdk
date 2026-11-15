//! 图片审核 API 类型
//!
//! 官方文档：
//! - 单次审核：<https://cloud.tencent.com/document/product/436/119478>
//! - 批量审核：<https://cloud.tencent.com/document/product/436/119479>
//! - 查询任务：<https://cloud.tencent.com/document/product/436/119480>
//! - 回调内容：<https://cloud.tencent.com/document/product/436/116575>
//! - 结果反馈：<https://cloud.tencent.com/document/product/436/119481>
//!
//! # 回调结构
//!
//! 通过请求中的 `Conf.CallbackVersion` 选择回调形态（请求头
//! `X-Ci-Content-Version` 对应 `Simple` / `Detail`）：
//!
//! | 形态 | 类型 | 说明 |
//! |------|------|------|
//! | Simple | [`ImageAuditingSimpleCallback`] → [`ImageAuditingSimpleCallbackData`] | 简洁 JSON |
//! | Detail | [`ImageAuditingDetailCallback`] → [`ImageAuditingDetailCallbackJob`] | 详细 JSON，内含 [`ImageAuditingJobDetail`] |
//!
//! ```ignore
//! let cb: ImageAuditingSimpleCallback = serde_json::from_slice(body)?;
//! ```

use std::collections::BTreeMap;
use bon::Builder;
use serde::{Deserialize, Serialize};
use tencent_cloud_cos_derive::CosOptions;
use crate::{
    FromHttpResponse,
    CosRequest,
    CosResponse,
    CosResult,
    RequestParts,
    Validate,
    ensure_non_empty_str,
};
use http::Method;
use super::CiService;

/// 图片单次审核参数
///
/// `object_key` 与 `detect_url` 至少填一个。填写 `detect_url` 时审核该链接，对象键可省略。
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct AuditImageOptions {
    /// COS 对象键。使用 `detect_url` 时可省略
    #[builder(into)]
    #[cos(skip)]
    pub object_key: Option<String>,

    /// 审核策略 BizType
    #[builder(into)]
    #[cos(query = "biz-type")]
    pub biz_type: Option<String>,

    /// 公网可访问的图片链接
    #[builder(into)]
    #[cos(query = "detect-url")]
    pub detect_url: Option<String>,

    /// GIF 截帧间隔，默认 5
    #[cos(query = "interval")]
    pub interval: Option<i32>,

    /// GIF 最大截帧数，须大于 0，默认 5
    #[cos(query = "max-frames")]
    pub max_frames: Option<i32>,

    /// 大于 5MB 的图片：`0` 不处理，`1` 压缩。默认 0
    ///
    /// > 注意：最大可支持的图片大小为32MB，使用该参数且会收取 [图片基础处理费用](https://cloud.tencent.com/document/product/460/58117#3c009736-907d-4767-8fc8-a6d100c891bb)。
    /// > 对于 GIF 等动态图过大时，压缩时间较长，可能会导致审核超时失败。
    #[cos(query = "large-image-detect")]
    pub large_image_detect: Option<i32>,

    /// 图片标识，最长 512 字节，原样返回
    #[builder(into)]
    #[cos(query = "dataid")]
    pub data_id: Option<String>,

    /// `0` 同步，`1` 异步，默认 0
    #[cos(query = "async")]
    pub async_mode: Option<i32>,

    /// 异步审核回调地址（`http://` 或 `https://`）
    #[builder(into)]
    #[cos(query = "callback")]
    pub callback: Option<String>,
}

/// 图片单次审核响应（根节点 `RecognitionResult`）
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "RecognitionResult")]
pub struct AuditImageResult {
    /// 图片标识，审核结果会返回原始内容，长度限制为512字节。
    #[serde(rename = "DataId", default)]
    pub data_id: Option<String>,

    /// 图片审核任务的 ID。
    #[serde(rename = "JobId", default)]
    pub job_id: Option<String>,

    /// 审核任务的状态。
    #[serde(rename = "State", default)]
    pub state: Option<String>,

    /// 存储在 COS 桶中的图片名称，创建任务使用 ObjectKey 时返回。
    #[serde(rename = "Object", default)]
    pub object: Option<String>,

    /// 图片文件的链接地址，创建任务使用 detect-url 时返回。
    #[serde(rename = "Url", default)]
    pub url: Option<String>,

    /// 图片是否被压缩处理，值为 0（未压缩），1（正常压缩）。
    #[serde(rename = "CompressionResult", default)]
    pub compression_result: Option<i32>,

    /// 该字段表示本次判定的审核结果，您可以根据该结果，进行后续的操作；建议您按照业务所需，对不同的审核结果进行相应处理。
    /// 有效值：
    /// * `0`: 审核正常
    /// * `1`: 判定为违规敏感文件
    /// * `2`: 疑似敏感，建议人工复核
    #[serde(rename = "Result", default)]
    pub result: Option<i32>,

    /// 该字段用于返回检测结果中所对应的优先级最高的恶意标签，表示模型推荐的审核结果，建议您按照业务所需，对不同违规类型与建议值进行处理。
    /// 返回值：
    /// * `Normal`: 正常
    /// * `Porn`: 色情
    /// * `Ads`: 广告
    /// * `Quality`: 低质量
    /// * 其他不安全或不适宜的类型
    #[serde(rename = "Label", default)]
    pub label: Option<String>,

    /// 该字段为 `Label` 的子集，表示审核命中的具体审核类别。例如 Sexy，表示色情标签中的性感类别。
    #[serde(rename = "Category", default)]
    pub category: Option<String>,

    /// 该图命中的二级标签结果。
    #[serde(rename = "SubLabel", default)]
    pub sub_label: Option<String>,

    /// 该字段表示审核结果命中审核信息的置信度，取值范围：0（置信度最低）-100（置信度最高 ），
    /// 越高代表该内容越有可能属于当前返回审核信息例如：色情99，则表明该内容非常有可能属于色情内容。
    #[serde(rename = "Score", default)]
    pub score: Option<i32>,

    /// 该图里的文字内容（OCR），当审核策略开启文本内容检测时返回。
    #[serde(rename = "Text", default)]
    pub text: Option<String>,

    /// 审核场景为色情性感的审核结果信息
    #[serde(rename = "PornInfo", default)]
    pub porn_info: Option<ImageAuditingSceneInfo>,

    /// 审核场景为广告引导的审核结果信息
    #[serde(rename = "AdsInfo", default)]
    pub ads_info: Option<ImageAuditingSceneInfo>,

    /// 审核场景为图片质量差不清晰的审核结果信息
    #[serde(rename = "QualityInfo", default)]
    pub quality_info: Option<ImageAuditingSceneInfo>,
}

/// 审核场景的审核结果信息
#[derive(Debug, Clone, Default, Deserialize)]
pub struct ImageAuditingSceneInfo {
    /// 错误码，0为正确，其他数字对应相应错误。详情请参见 [错误码](https://cloud.tencent.com/document/product/460/8523#.E5.86.85.E5.AE.B9.E5.AE.A1.E6.A0.B8.E9.94.99.E8.AF.AF.E7.A0.81)。
    #[serde(rename = "Code", default)]
    pub code: Option<i32>,

    /// 具体错误信息，如正常则为 OK。
    #[serde(rename = "Msg", default)]
    pub msg: Option<String>,

    /// 用于返回该审核场景的审核结果，返回值：0：正常。1：确认为当前场景的违规内容。2：疑似为当前场景的违规内容。
    #[serde(rename = "HitFlag", default)]
    pub hit_flag: Option<i32>,

    /// 该字段表示审核结果命中审核信息的置信度，取值范围：0（置信度最低）-100（置信度最高），越高代表该内容越有可能属于当前返回审核信息。
    /// 其中0 - 60分表示图片正常，61 - 90分表示图片疑似敏感，91 - 100分表示图片确定敏感。
    /// 例如：色情99，表明该内容非常有可能属于色情内容。
    #[serde(rename = "Score", default)]
    pub score: Option<i32>,

    /// 该字段表示该截图的综合结果标签（可能为 SubLabel，可能为人物名字等）。
    #[serde(rename = "Label", default)]
    pub label: Option<String>,

    /// 该字段为 `Label` 的子集，表示审核命中的具体审核类别。例如 Sexy，表示色情标签中的性感类别。
    #[serde(rename = "Category", default)]
    pub category: Option<String>,

    /// 该字段表示审核命中的具体子标签，例如：Porn 下的 SexBehavior 子标签。
    /// 注意：该字段可能返回空，表示未命中具体的子标签。
    #[serde(rename = "SubLabel", default)]
    pub sub_label: Option<String>,

    /// 该字段表示 OCR 文本识别的详细检测结果，包括文本识别结果、命中的关键词等信息，有相关违规内容时返回。
    #[serde(rename = "OcrResults", default)]
    pub ocr_results: Option<Vec<ImageAuditingOcrResult>>,

    /// 基于风险库识别的结果。注意：未命中风险库中样本时，此字段不返回。
    #[serde(rename = "LibResults", default)]
    pub lib_results: Option<Vec<ImageAuditingLibResult>>,
}

/// OCR 文本识别结果
#[derive(Debug, Clone, Default, Deserialize)]
pub struct ImageAuditingOcrResult {
    /// 图片 OCR 文本识别出的具体文本内容
    #[serde(rename = "Text", default)]
    pub text: Option<String>,

    /// 在当前审核场景下命中的关键词
    #[serde(rename = "Keywords", default)]
    pub keywords: Option<Vec<String>>,

    /// 该参数用于返回 OCR 检测框在图片中的位置（左上角 x y 坐标、长宽、旋转角度），以方便快速定位识别文字的相关信息。
    #[serde(rename = "Location", default)]
    pub location: Option<CiAuditingLocation>,
}

/// CI 内容审核共用的检测框位置
///
/// OCR、物体检测等结果中的 `Location` 均使用本结构。
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct CiAuditingLocation {
    /// 该参数用于返回检测框左上角位置的横坐标（x）所在的像素位置，结合剩余参数可唯一确定检测框的大小和位置。
    #[serde(rename = "X", default)]
    pub x: Option<f64>,

    /// 该参数用于返回检测框左上角位置的纵坐标（y）所在的像素位置，结合剩余参数可唯一确定检测框的大小和位置。
    #[serde(rename = "Y", default)]
    pub y: Option<f64>,

    /// 该参数用于返回检测框的宽度（由左上角出发在 x 轴向右延伸的长度），结合剩余参数可唯一确定检测框的大小和位置。
    #[serde(rename = "Width", default)]
    pub width: Option<f64>,

    /// 该参数用于返回检测框的高度（由左上角出发在 y 轴向下延伸的长度），结合剩余参数可唯一确定检测框的大小和位置。
    #[serde(rename = "Height", default)]
    pub height: Option<f64>,

    /// 该参数用于返回检测框的旋转角度，该参数结合 X 和 Y 两个坐标参数可唯一确定检测框的具体位置；取值：0-360（角度制），方向为逆时针旋转。
    #[serde(rename = "Rotate", default)]
    pub rotate: Option<f64>,
}

/// 风险库的识别结果信息
#[derive(Debug, Clone, Default, Deserialize)]
pub struct ImageAuditingLibResult {
    /// 该字段表示命中的风险库中的图片样本 ID
    #[serde(rename = "ImageId", default)]
    pub image_id: Option<String>,

    /// 该字段用于返回当前标签下的置信度，取值范围：0（置信度最低）-100（置信度最高 ），越高代表当前的图片越有可能命中库中的样本。
    /// 例如：色情99，表明该数据非常有可能命中库中的色情样本。
    #[serde(rename = "Score", default)]
    pub score: Option<i32>,
}

/// 图片批量审核请求
#[derive(Debug, Clone, Default, Builder, Serialize)]
#[serde(rename = "Request")]
pub struct AuditImagesRequest {
    /// 待审核图片，可传多个
    #[serde(rename = "Input")]
    pub input: Vec<ImageAuditingInput>,

    /// 审核规则；不填则使用默认策略
    #[serde(rename = "Conf", default, skip_serializing_if = "Option::is_none")]
    pub conf: Option<ImageAuditingConf>,
}

/// 单张待审核图片
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct ImageAuditingInput {
    /// COS 对象键（与 `url`、`content` 择一；同时传入时服务端按 Content、Object、Url 取第一个）
    #[builder(into)]
    #[serde(rename = "Object", default, skip_serializing_if = "Option::is_none")]
    pub object: Option<String>,

    /// 图片 URL
    #[builder(into)]
    #[serde(rename = "Url", default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,

    /// 图片内容的 Base64（不要带 Data URI 前缀）
    #[builder(into)]
    #[serde(rename = "Content", default, skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,

    /// GIF 截帧间隔，默认 5
    #[serde(rename = "Interval", default, skip_serializing_if = "Option::is_none")]
    pub interval: Option<i32>,

    /// GIF 最大截帧数，须大于 0，默认 5
    #[serde(rename = "MaxFrames", default, skip_serializing_if = "Option::is_none")]
    pub max_frames: Option<i32>,

    /// 图片标识，最长 512 字节
    #[builder(into)]
    #[serde(rename = "DataId", default, skip_serializing_if = "Option::is_none")]
    pub data_id: Option<String>,

    /// 大于 5MB：`0` 不处理，`1` 压缩
    #[serde(
        rename = "LargeImageDetect",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 是否开启大图检测
    pub large_image_detect: Option<i32>,

    /// 业务用户信息
    #[serde(rename = "UserInfo", default, skip_serializing_if = "Option::is_none")]
    pub user_info: Option<CiAuditingUserInfo>,
}

/// CI 内容审核共用的用户业务字段（各项最长 128 字节）
///
/// 图片审核、视频审核等接口的 `UserInfo` 均使用本结构。
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct CiAuditingUserInfo {
    /// 用户业务 TokenId，最长 128 字节
    #[builder(into)]
    #[serde(rename = "TokenId", default, skip_serializing_if = "Option::is_none")]
    pub token_id: Option<String>,

    /// 用户昵称，最长 128 字节
    #[builder(into)]
    #[serde(rename = "Nickname", default, skip_serializing_if = "Option::is_none")]
    pub nickname: Option<String>,

    /// 设备 ID，最长 128 字节
    #[builder(into)]
    #[serde(rename = "DeviceId", default, skip_serializing_if = "Option::is_none")]
    pub device_id: Option<String>,

    /// App 唯一标识，最长 128 字节
    #[builder(into)]
    #[serde(rename = "AppId", default, skip_serializing_if = "Option::is_none")]
    pub app_id: Option<String>,

    /// 房间号，最长 128 字节
    #[builder(into)]
    #[serde(rename = "Room", default, skip_serializing_if = "Option::is_none")]
    pub room: Option<String>,

    /// IP 地址，最长 128 字节
    #[builder(into)]
    #[serde(rename = "IP", default, skip_serializing_if = "Option::is_none")]
    pub ip: Option<String>,

    /// 类型
    #[builder(into)]
    #[serde(rename = "Type", default, skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,

    #[builder(into)]
    #[serde(
        rename = "ReceiveTokenId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 接收方用户账号，最长 128 字节
    pub receive_token_id: Option<String>,

    /// 性别，最长 128 字节
    #[builder(into)]
    #[serde(rename = "Gender", default, skip_serializing_if = "Option::is_none")]
    pub gender: Option<String>,

    /// 等级，最长 128 字节
    #[builder(into)]
    #[serde(rename = "Level", default, skip_serializing_if = "Option::is_none")]
    pub level: Option<String>,

    /// 角色，最长 128 字节
    #[builder(into)]
    #[serde(rename = "Role", default, skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
}

/// 批量审核规则
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct ImageAuditingConf {
    /// 审核策略
    #[builder(into)]
    #[serde(rename = "BizType", default, skip_serializing_if = "Option::is_none")]
    pub biz_type: Option<String>,

    /// `0` 同步，`1` 异步，默认 0
    #[serde(rename = "Async", default, skip_serializing_if = "Option::is_none")]
    pub async_mode: Option<i32>,

    /// 异步回调地址
    #[builder(into)]
    #[serde(rename = "Callback", default, skip_serializing_if = "Option::is_none")]
    pub callback: Option<String>,

    /// 按分数自动冻结（仅 `Input.Object` 有效）
    #[serde(rename = "Freeze", default, skip_serializing_if = "Option::is_none")]
    pub freeze: Option<ImageAuditingFreeze>,
}

/// 自动冻结阈值，取值 `[0, 100]`
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct ImageAuditingFreeze {
    /// 色情分数阈值 `[0, 100]`，达到则自动冻结
    #[serde(rename = "PornScore", default, skip_serializing_if = "Option::is_none")]
    pub porn_score: Option<i32>,

    /// 广告分数阈值 `[0, 100]`，达到则自动冻结
    #[serde(rename = "AdsScore", default, skip_serializing_if = "Option::is_none")]
    pub ads_score: Option<i32>,
}

/// 图片批量审核响应
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct AuditImagesResult {
    /// 每次请求的服务端 RequestId，排障时使用
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,

    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<ImageAuditingJobDetail>,
}

/// 图片审核任务详情（批量/查询结果）
#[derive(Debug, Clone, Default, Deserialize)]
pub struct ImageAuditingJobDetail {
    /// 错误码，只有失败时返回。详情请查看 [错误码列表](https://cloud.tencent.com/document/product/460/42867#.E9.94.99.E8.AF.AF.E7.A0.81.E5.88.97.E8.A1.A8)。
    #[serde(rename = "Code", default)]
    pub code: Option<String>,

    /// 错误描述，只有失败时返回。
    #[serde(rename = "Message", default)]
    pub message: Option<String>,

    /// 图片标识，审核结果会返回原始内容，长度限制为512字节。
    #[serde(rename = "DataId", default)]
    pub data_id: Option<String>,

    /// 本次审核任务的 ID
    #[serde(rename = "JobId", default)]
    pub job_id: Option<String>,

    /// 审核任务的状态，值为 Submitted（已提交审核）、Failed（审核失败）其中一个
    #[serde(rename = "State", default)]
    pub state: Option<String>,

    /// 审核任务的创建时间
    #[serde(rename = "CreationTime", default)]
    pub creation_time: Option<String>,

    /// 存储在 COS 存储桶中的图片文件名称，创建任务使用 Object 时返回
    #[serde(rename = "Object", default)]
    pub object: Option<String>,

    /// 图片文件的链接地址，创建任务使用Url时返回
    #[serde(rename = "Url", default)]
    pub url: Option<String>,

    /// 图片是否被压缩处理，值为 0（未压缩），1（正常压缩）。
    #[serde(rename = "CompressionResult", default)]
    pub compression_result: Option<i32>,

    /// 该字段用于返回检测结果中所对应的优先级最高的恶意标签，表示模型推荐的审核结果，建议您按照业务所需，对不同违规类型与建议值进行处理。
    /// 返回值：
    /// * `Normal`: 正常
    /// * `Porn`: 色情
    /// * `Ads`: 广告
    /// * `Quality`: 低质量
    /// * 其他不安全或不适宜的类型
    #[serde(rename = "Label", default)]
    pub label: Option<String>,

    /// 该字段表示本次判定的审核结果，您可以根据该结果，进行后续的操作；建议您按照业务所需，对不同的审核结果进行相应处理。
    /// 有效值：
    /// * `0`: 审核正常
    /// * `1`: 判定为违规敏感文件
    /// * `2`: 疑似敏感，建议人工复核
    #[serde(rename = "Result", default)]
    pub result: Option<i32>,

    /// 该字段表示审核结果命中审核信息的置信度，取值范围：0（置信度最低）-100（置信度最高 ），
    /// 越高代表该内容越有可能属于当前返回审核信息例如：色情99，则表明该内容非常有可能属于色情内容。
    #[serde(rename = "Score", default)]
    pub score: Option<i32>,

    /// 该字段为 `Label` 的子集，表示审核命中的具体审核类别。例如 Sexy，表示色情标签中的性感类别。
    #[serde(rename = "Category", default)]
    pub category: Option<String>,

    /// 该图命中的二级标签结果。
    #[serde(rename = "SubLabel", default)]
    pub sub_label: Option<String>,

    /// 该图里的文字内容（OCR），当审核策略开启文本内容检测时返回。
    #[serde(rename = "Text", default)]
    pub text: Option<String>,

    /// 审核场景为色情性感的审核结果信息
    #[serde(rename = "PornInfo", default)]
    pub porn_info: Option<ImageAuditingSceneInfo>,

    /// 审核场景为广告引导的审核结果信息
    #[serde(rename = "AdsInfo", default)]
    pub ads_info: Option<ImageAuditingSceneInfo>,

    /// 审核场景为图片质量差不清晰的审核结果信息
    #[serde(rename = "QualityInfo", default)]
    pub quality_info: Option<ImageAuditingSceneInfo>,

    /// 审核场景为政治敏感的审核结果信息
    #[serde(rename = "PoliticsInfo", default)]
    pub politics_info: Option<ImageAuditingSceneInfo>,

    /// 审核场景为暴恐涉政的审核结果信息
    #[serde(rename = "TerrorismInfo", default)]
    pub terrorism_info: Option<ImageAuditingSceneInfo>,

    /// 请求中设置的 UserInfo 原样返回
    #[serde(rename = "UserInfo", default)]
    pub user_info: Option<CiAuditingUserInfo>,

    /// 账号黑白名单结果
    #[serde(rename = "ListInfo", default)]
    pub list_info: Option<CiAuditingListInfo>,

    /// 若您在请求时设置了自动冻结，该字段表示图片的冻结状态。0：未冻结，1：已被冻结。
    #[serde(rename = "ForbidState", default)]
    pub forbid_state: Option<i32>,
}

/// CI 内容审核共用的账号黑白名单结果
///
/// 图片审核、视频审核等接口的 `ListInfo` 均使用本结构。
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct CiAuditingListInfo {
    /// 命中的名单结果列表
    #[serde(rename = "ListResults", default)]
    pub list_results: Vec<CiAuditingListResult>,
}

/// CI 内容审核共用的单条名单命中
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct CiAuditingListResult {
    /// `0` 白名单，`1` 黑名单
    #[serde(rename = "ListType", default)]
    pub list_type: Option<i32>,

    /// 命中的名单名称
    #[serde(rename = "ListName", default)]
    pub list_name: Option<String>,

    /// 命中了名单中的哪条内容
    #[serde(rename = "Entity", default)]
    pub entity: Option<String>,
}

/// 查询图片审核任务响应
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeImageAuditingJobResult {
    /// 每次请求的服务端 RequestId，排障时使用
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,

    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: ImageAuditingJobDetail,
}

/// CI 内容审核共用的物体检测命中
///
/// 详细回调等结果中的 `ObjectResults` 使用本结构。
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct CiAuditingObjectResult {
    /// 识别出的实体名称
    #[serde(rename = "Name", default)]
    pub name: Option<String>,

    /// 命中的子标签
    #[serde(rename = "SubLabel", default)]
    pub sub_label: Option<String>,

    /// 检测框位置
    #[serde(rename = "Location", default)]
    pub location: Option<CiAuditingLocation>,
}

/// 图片审核简洁回调（`X-Ci-Content-Version: Simple`，JSON）
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/116575>
#[derive(Debug, Clone, Default, Deserialize)]
pub struct ImageAuditingSimpleCallback {
    /// 错误码；仅失败时返回
    pub code: i32,

    /// 错误描述；仅失败时返回
    #[serde(default)]
    pub message: Option<String>,

    /// 回调数据
    #[serde(default)]
    pub data: Option<ImageAuditingSimpleCallbackData>,
}

/// 简洁回调中的 `data`
#[derive(Debug, Clone, Default, Deserialize)]
pub struct ImageAuditingSimpleCallbackData {
    /// 请求追踪 ID（异步任务多为 JobId）
    #[serde(default)]
    pub trace_id: Option<String>,

    /// 资源 URL
    #[serde(default)]
    pub url: Option<String>,

    /// 触发的事件名
    #[serde(default)]
    pub event: Option<String>,

    /// `0` 正常，`1` 违规，`2` 疑似
    #[serde(default)]
    pub result: Option<i32>,

    /// 冻结状态；未设置自动冻结时多为 `0`
    #[serde(default)]
    pub forbidden_status: Option<i32>,

    /// 业务标识，提交时传入则原样返回
    #[serde(default)]
    pub data_id: Option<String>,

    /// 上传时设置的自定义 Header
    #[serde(default)]
    pub cos_headers: Option<BTreeMap<String, String>>,

    /// 涉黄场景审核结果
    #[serde(default)]
    pub porn_info: Option<ImageAuditingSimpleSceneInfo>,

    /// 广告场景审核结果
    #[serde(default)]
    pub ads_info: Option<ImageAuditingSimpleSceneInfo>,

    /// 低质量场景审核结果
    #[serde(default)]
    pub quality_info: Option<ImageAuditingSimpleSceneInfo>,
}

/// 简洁回调中的单个场景
#[derive(Debug, Clone, Default, Deserialize)]
pub struct ImageAuditingSimpleSceneInfo {
    /// `0` 正常，`1` 确认违规，`2` 疑似
    #[serde(default)]
    pub hit_flag: Option<i32>,

    /// 命中审核信息的置信度最高值，范围 `[0, 100]`
    #[serde(default)]
    pub score: Option<i32>,

    /// 优先级最高的恶意标签，如 `Normal` / `Porn` / `Ads`
    #[serde(default)]
    pub label: Option<String>,
}

/// 图片审核详细回调（`X-Ci-Content-Version: Detail`，JSON）
#[derive(Debug, Clone, Default, Deserialize)]
pub struct ImageAuditingDetailCallback {
    /// 回调事件名
    #[serde(rename = "EventName", default)]
    pub event_name: String,

    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: ImageAuditingDetailCallbackJob,
}

/// 详细回调中的任务详情
///
/// 在 \[`ImageAuditingJobResult`\] 基础上增加存储桶与自定义 Header 字段。
#[derive(Debug, Clone, Default, Deserialize)]
pub struct ImageAuditingDetailCallbackJob {
    /// 任务详情主体
    #[serde(flatten)]
    pub job: ImageAuditingJobDetail,

    /// 存储桶名称
    #[serde(rename = "BucketId", default)]
    pub bucket_id: Option<String>,

    /// 地域
    #[serde(rename = "Region", default)]
    pub region: Option<String>,

    /// 上传时的自定义 Header；未设置则不返回
    #[serde(rename = "CosHeaders", default)]
    pub cos_headers: Option<BTreeMap<String, String>>,
}

/// 图片审核结果反馈请求（`ContentType` 固定为 `2`）
#[derive(Debug, Clone, Default, Builder, Serialize)]
#[serde(rename = "Request")]
pub struct ReportImageAuditingBadCaseRequest {
    /// 数据类型。图片样本为 `2`
    #[serde(rename = "ContentType")]
    pub content_type: i32,

    /// 图片 URL。`ContentType = 2` 时必填
    #[builder(into)]
    #[serde(rename = "Url", default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,

    /// 数据万象给出的标签，如 `Porn`
    #[builder(into)]
    #[serde(rename = "Label")]
    pub label: String,

    /// 期望的正确标签，如 `Normal`
    #[builder(into)]
    #[serde(rename = "SuggestedLabel")]
    pub suggested_label: String,

    /// 对应审核任务 ID
    #[builder(into)]
    #[serde(rename = "JobId", default, skip_serializing_if = "Option::is_none")]
    pub job_id: Option<String>,

    /// 先前审核时间，如 `2021-08-07T12:12:12+08:00`
    #[builder(into)]
    #[serde(
        rename = "ModerationTime",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub moderation_time: Option<String>,
}

/// 图片审核结果反馈响应
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct ReportImageAuditingBadCaseResult {
    /// 每次请求的服务端 RequestId，排障时使用
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,
}

impl<'a> CiService<'a> {

    // -----------------------------------------------------------------------
    // 图片审核
    // -----------------------------------------------------------------------

    /// 图片单次审核
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/119478>
    ///
    /// 请求发往 COS Host：`GET /{ObjectKey}?ci-process=sensitive-content-recognition`。
    /// 仅使用 `detect_url` 时对象键可省略。
    pub async fn audit_image(
        &self,
        opt: AuditImageOptions,
    ) -> CosResult<CosResponse<AuditImageResult>> {
        opt.validate()?;

        let object_key = opt.object_key.as_deref().unwrap_or("").trim();
        let url = if object_key.is_empty() {
            self.client.bucket_url()?.clone()
        } else {
            self.client.make_bucket_url(object_key)?
        };
        let mut parts = RequestParts::from_options(Some(&opt))?;
        parts.insert_query("ci-process", "sensitive-content-recognition");

        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(parts.headers)
            .query(parts.query)
            .build();
        self.client.execute(request).await
    }


    /// 图片批量审核
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/119479>
    pub async fn audit_images(
        &self,
        req: AuditImagesRequest,
    ) -> CosResult<CosResponse<AuditImagesResult>> {
        req.validate()?;

        let url = self.client.make_ci_url("image/auditing")?;
        let mut parts = RequestParts::default();
        parts.set_xml_body(&req)?;

        let request = CosRequest::builder()
            .url(url)
            .method(Method::POST)
            .headers(parts.headers)
            .query(parts.query)
            .maybe_body(parts.body)
            .build();
        self.client.execute(request).await
    }


    /// 查询图片审核任务结果
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/119480>
    pub async fn describe_image_auditing_job(
        &self,
        job_id: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeImageAuditingJobResult>> {
        let job_id = job_id.into();
        ensure_non_empty_str(&job_id, "job_id")?;

        let url = self
            .client
            .make_ci_url(&format!("image/auditing/{job_id}"))?;
        let request = self.client.simple_request(url, Method::GET);
        self.client.execute(request).await
    }


    /// 反馈与预期不符的图片审核结果
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/119481>
    ///
    /// 本接口不会直接改写审核结果。
    pub async fn report_image_auditing_bad_case(
        &self,
        req: ReportImageAuditingBadCaseRequest,
    ) -> CosResult<CosResponse<ReportImageAuditingBadCaseResult>> {
        req.validate()?;

        let url = self.client.make_ci_url("report/badcase")?;
        let mut parts = RequestParts::default();
        parts.set_xml_body(&req)?;

        let request = CosRequest::builder()
            .url(url)
            .method(Method::POST)
            .headers(parts.headers)
            .query(parts.query)
            .maybe_body(parts.body)
            .build();
        self.client.execute(request).await
    }

}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{FromHttpResponse, RequestParts};
    use anyhow::Result;

    #[test]
    fn test_audit_image_options_query() -> Result<()> {
        // 单图审核走 query（非 XML body），补齐与批量 XML 对称的请求序列化覆盖。
        let opt = AuditImageOptions::builder()
            .object_key("test/image.jpg")
            .biz_type("biz")
            .detect_url("https://example.com/a.jpg")
            .interval(5)
            .max_frames(10)
            .large_image_detect(1)
            .data_id("id-1")
            .async_mode(1)
            .callback("https://callback.example.com/")
            .build();
        let parts = RequestParts::from_options(Some(&opt))?;
        assert_eq!(parts.query.get("biz-type").map(String::as_str), Some("biz"));
        assert_eq!(
            parts.query.get("detect-url").map(String::as_str),
            Some("https://example.com/a.jpg")
        );
        assert_eq!(parts.query.get("interval").map(String::as_str), Some("5"));
        assert_eq!(parts.query.get("max-frames").map(String::as_str), Some("10"));
        assert_eq!(
            parts.query.get("large-image-detect").map(String::as_str),
            Some("1")
        );
        assert_eq!(parts.query.get("dataid").map(String::as_str), Some("id-1"));
        assert_eq!(parts.query.get("async").map(String::as_str), Some("1"));
        assert_eq!(
            parts.query.get("callback").map(String::as_str),
            Some("https://callback.example.com/")
        );
        // object_key 仅用于拼 URL，不进入 query
        assert!(!parts.query.contains_key("object_key"));
        assert!(!parts.query.contains_key("object"));
        Ok(())
    }

    #[test]
    fn test_audit_images_request_xml() -> Result<()> {
        let req = AuditImagesRequest::builder()
            .input(vec![
                ImageAuditingInput::builder()
                    .object("test/image.jpg")
                    .data_id("id-1")
                    .interval(5)
                    .max_frames(5)
                    .user_info(CiAuditingUserInfo::builder().token_id("user-1").build())
                    .build(),
            ])
            .conf(
                ImageAuditingConf::builder()
                    .biz_type("biz")
                    .async_mode(0)
                    .freeze(ImageAuditingFreeze::builder().porn_score(90).build())
                    .build(),
            )
            .build();
        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.starts_with("<Request>"));
        assert!(xml.contains("<Object>test/image.jpg</Object>"));
        assert!(xml.contains("<DataId>id-1</DataId>"));
        assert!(xml.contains("<BizType>biz</BizType>"));
        assert!(xml.contains("<PornScore>90</PornScore>"));
        assert!(xml.contains("<TokenId>user-1</TokenId>"));
        Ok(())
    }

    #[test]
    fn test_audit_image_result_xml() -> Result<()> {
        let xml = concat!(
            "<RecognitionResult>",
            "<JobId>job-1</JobId>",
            "<State>Success</State>",
            "<Object>picture.jpg</Object>",
            "<Result>1</Result>",
            "<Label>Porn</Label>",
            "<Category>SexBehavior</Category>",
            "<Score>95</Score>",
            "<PornInfo><Code>0</Code><Msg>OK</Msg><HitFlag>1</HitFlag>",
            "<Score>95</Score><SubLabel>SexBehavior</SubLabel>",
            "<OcrResults><Text>abc</Text><Keywords>foo</Keywords><Keywords>bar</Keywords>",
            "<Location><X>1</X><Y>2</Y><Width>3</Width><Height>4</Height><Rotate>0</Rotate></Location>",
            "</OcrResults></PornInfo>",
            "</RecognitionResult>",
        );
        let resp = AuditImageResult::from_http(200, &http::HeaderMap::new(), xml.into())?;
        assert_eq!(resp.job_id.as_deref(), Some("job-1"));
        assert_eq!(resp.result, Some(1));
        assert_eq!(resp.label.as_deref(), Some("Porn"));
        let porn = resp.porn_info.as_ref().unwrap();
        assert_eq!(porn.hit_flag, Some(1));
        let ocr = &porn.ocr_results.as_ref().unwrap()[0];
        assert_eq!(
            ocr.keywords.as_ref().unwrap(),
            &vec!["foo".to_string(), "bar".to_string()]
        );
        assert_eq!(ocr.location.as_ref().unwrap().x, Some(1.0));
        Ok(())
    }

    #[test]
    fn test_audit_image_accepted_xml() -> Result<()> {
        let xml = concat!(
            "<RecognitionResult>",
            "<JobId>job-async</JobId>",
            "<State>Submitted</State>",
            "<Object>picture.jpg</Object>",
            "</RecognitionResult>",
        );
        let resp = AuditImageResult::from_http(200, &http::HeaderMap::new(), xml.into())?;
        assert_eq!(resp.job_id.as_deref(), Some("job-async"));
        assert_eq!(resp.state.as_deref(), Some("Submitted"));
        assert_eq!(resp.object.as_deref(), Some("picture.jpg"));
        assert!(resp.result.is_none());
        assert!(resp.porn_info.is_none());
        Ok(())
    }

    #[test]
    fn test_audit_images_mixed_jobs_xml() -> Result<()> {
        let xml = concat!(
            "<Response><RequestId>req</RequestId>",
            "<JobsDetail>",
            "<JobId>ok</JobId><State>Success</State><Result>0</Result><Label>Normal</Label>",
            "</JobsDetail>",
            "<JobsDetail>",
            "<Code>400</Code><Message>bad</Message>",
            "<JobId>bad</JobId><State>Failed</State>",
            "</JobsDetail>",
            "</Response>",
        );
        let resp: AuditImagesResult = quick_xml::de::from_str(xml)?;
        assert_eq!(resp.jobs_detail.len(), 2);
        assert_eq!(resp.jobs_detail[0].job_id.as_deref(), Some("ok"));
        assert_eq!(resp.jobs_detail[0].result, Some(0));
        assert_eq!(resp.jobs_detail[0].label.as_deref(), Some("Normal"));
        assert_eq!(resp.jobs_detail[1].code.as_deref(), Some("400"));
        assert_eq!(resp.jobs_detail[1].message.as_deref(), Some("bad"));
        assert_eq!(resp.jobs_detail[1].state.as_deref(), Some("Failed"));
        Ok(())
    }

    #[test]
    fn test_describe_image_auditing_job_xml() -> Result<()> {
        let xml = concat!(
            "<Response><RequestId>req</RequestId><JobsDetail>",
            "<JobId>job-2</JobId><State>Success</State><Label>Ads</Label><Result>1</Result>",
            "<ForbidState>0</ForbidState>",
            "<ListInfo><ListResults><ListType>1</ListType><ListName>block</ListName><Entity>u1</Entity></ListResults></ListInfo>",
            "</JobsDetail></Response>",
        );
        let resp: DescribeImageAuditingJobResult = quick_xml::de::from_str(xml)?;
        let job = &resp.jobs_detail;
        assert_eq!(job.job_id.as_deref(), Some("job-2"));
        assert_eq!(job.forbid_state, Some(0));
        assert_eq!(
            job.list_info.as_ref().unwrap().list_results[0].list_type,
            Some(1)
        );
        Ok(())
    }

    #[test]
    fn test_describe_image_auditing_pending_xml() -> Result<()> {
        let xml = concat!(
            "<Response><RequestId>req</RequestId><JobsDetail>",
            "<JobId>job-3</JobId><State>Auditing</State>",
            "<CreationTime>2021-08-10T21:01:10+08:00</CreationTime>",
            "<Object>example.jpg</Object>",
            "</JobsDetail></Response>",
        );
        let resp: DescribeImageAuditingJobResult = quick_xml::de::from_str(xml)?;
        let job = &resp.jobs_detail;
        assert_eq!(job.state.as_deref(), Some("Auditing"));
        assert_eq!(
            job.creation_time.as_deref(),
            Some("2021-08-10T21:01:10+08:00")
        );
        assert!(job.result.is_none());
        Ok(())
    }

    #[test]
    fn test_callbacks_json() -> Result<()> {
        let simple = r#"{
            "code": 0,
            "message": "success",
            "data": {
                "event": "ReviewImage",
                "result": 0,
                "trace_id": "trace",
                "url": "https://example.com/a.jpg",
                "forbidden_status": 0,
                "porn_info": {"hit_flag": 0, "score": 9, "label": ""}
            }
        }"#;
        let parsed: ImageAuditingSimpleCallback = serde_json::from_str(simple)?;
        assert_eq!(parsed.code, 0);
        assert_eq!(
            parsed.data.as_ref().unwrap().event.as_deref(),
            Some("ReviewImage")
        );
        assert_eq!(
            parsed
                .data
                .as_ref()
                .unwrap()
                .porn_info
                .as_ref()
                .unwrap()
                .score,
            Some(9)
        );

        let detail = r#"{
            "EventName": "ReviewImage",
            "JobsDetail": {
                "JobId": "job",
                "State": "Success",
                "Label": "Normal",
                "Result": 0,
                "ForbidState": 0,
                "BucketId": "examplebucket-1250000000",
                "Region": "ap-chongqing",
                "CosHeaders": {"x-cos-meta-id": "xxxx"},
                "PornInfo": {
                    "HitFlag": 0,
                    "Score": 0
                }
            }
        }"#;
        let parsed: ImageAuditingDetailCallback = serde_json::from_str(detail)?;
        assert_eq!(parsed.event_name, "ReviewImage");
        assert_eq!(parsed.jobs_detail.job.job_id.as_deref(), Some("job"));
        assert_eq!(parsed.jobs_detail.job.label.as_deref(), Some("Normal"));
        assert_eq!(
            parsed.jobs_detail.bucket_id.as_deref(),
            Some("examplebucket-1250000000")
        );
        assert_eq!(
            parsed
                .jobs_detail
                .cos_headers
                .as_ref()
                .unwrap()
                .get("x-cos-meta-id")
                .map(String::as_str),
            Some("xxxx")
        );
        assert_eq!(
            parsed.jobs_detail.job.porn_info.as_ref().unwrap().hit_flag,
            Some(0)
        );
        Ok(())
    }

    #[test]
    fn test_report_bad_case_xml() -> Result<()> {
        let req = ReportImageAuditingBadCaseRequest::builder()
            .content_type(2)
            .url("https://example.com/a.jpg")
            .label("Porn")
            .suggested_label("Normal")
            .job_id("job-1")
            .build();
        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.contains("<ContentType>2</ContentType>"));
        assert!(xml.contains("<SuggestedLabel>Normal</SuggestedLabel>"));
        assert!(xml.contains("<JobId>job-1</JobId>"));
        Ok(())
    }
}
