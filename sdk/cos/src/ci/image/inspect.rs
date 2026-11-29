//! 异常图片检测（同步 / 异步）
//!
//! 官方文档：
//! - 同步：COS <https://cloud.tencent.com/document/product/436/115602> · CI <https://cloud.tencent.com/document/product/460/75997>
//! - 提交任务：COS <https://cloud.tencent.com/document/product/436/119432> · CI <https://cloud.tencent.com/document/product/460/95980>
//! - 任务回调：COS <https://cloud.tencent.com/document/product/436/119433> · CI <https://cloud.tencent.com/document/product/460/95990>

use bon::Builder;

use super::super::shared::CallBackMqConfig;
use crate::FromHttpResponse;

/// 同步异常图片检测响应（JSON）
///
/// 官方文档：
/// - COS：<https://cloud.tencent.com/document/product/436/115602>
/// - CI：<https://cloud.tencent.com/document/product/460/75997>
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "json")]
pub struct ImageInspectResult {
    /// 原图大小（字节）
    #[serde(rename = "picSize", default, alias = "PicSize")]
    pub pic_size: Option<serde_json::Value>,

    /// 原图类型
    #[serde(rename = "picType", default, alias = "PicType")]
    pub pic_type: Option<String>,

    /// 是否含可疑文件
    #[serde(rename = "suspicious", default, alias = "Suspicious")]
    pub suspicious: Option<serde_json::Value>,

    /// 可疑文件起始字节
    #[serde(rename = "suspiciousBeginByte", default, alias = "SuspiciousBeginByte")]
    pub suspicious_begin_byte: Option<serde_json::Value>,

    /// 可疑文件结束字节
    #[serde(rename = "suspiciousEndByte", default, alias = "SuspiciousEndByte")]
    pub suspicious_end_byte: Option<serde_json::Value>,

    /// 可疑文件大小
    #[serde(rename = "suspiciousSize", default, alias = "SuspiciousSize")]
    pub suspicious_size: Option<serde_json::Value>,

    /// 可疑文件类型
    #[serde(rename = "suspiciousType", default, alias = "SuspiciousType")]
    pub suspicious_type: Option<String>,
}

/// 提交异常图片检测任务请求
#[derive(Debug, Clone, Builder, serde::Serialize)]
#[serde(rename = "Request")]
pub struct CreateImageInspectJobRequest {
    /// 固定 `ImageInspect`
    #[builder(into)]
    #[serde(rename = "Tag")]
    pub tag: String,

    /// 输入对象
    #[serde(rename = "Input")]
    pub input: ImageInspectJobInput,

    /// 操作配置
    #[serde(rename = "Operation", default, skip_serializing_if = "Option::is_none")]
    pub operation: Option<ImageInspectJobOperation>,

    /// 回调格式：`JSON` / `XML`
    #[builder(into)]
    #[serde(
        rename = "CallBackFormat",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub call_back_format: Option<String>,

    /// 回调类型：`Url` / `TDMQ`
    #[builder(into)]
    #[serde(
        rename = "CallBackType",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub call_back_type: Option<String>,

    /// 回调地址
    #[builder(into)]
    #[serde(rename = "CallBack", default, skip_serializing_if = "Option::is_none")]
    pub call_back: Option<String>,

    /// TDMQ 回调配置
    #[serde(
        rename = "CallBackMqConfig",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub call_back_mq_config: Option<CallBackMqConfig>,
}

impl Default for CreateImageInspectJobRequest {
    fn default() -> Self {
        Self {
            tag: "ImageInspect".into(),
            input: ImageInspectJobInput::default(),
            operation: None,
            call_back_format: None,
            call_back_type: None,
            call_back: None,
            call_back_mq_config: None,
        }
    }
}

impl CreateImageInspectJobRequest {
    /// 按对象键创建任务（Tag 固定为 `ImageInspect`）
    pub fn for_object(object: impl Into<String>) -> Self {
        Self {
            tag: "ImageInspect".into(),
            input: ImageInspectJobInput {
                object: object.into(),
            },
            ..Default::default()
        }
    }
}

/// 检测任务输入
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct ImageInspectJobInput {
    /// 对象键
    #[builder(into)]
    #[serde(rename = "Object")]
    pub object: String,
}

/// 检测任务操作
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct ImageInspectJobOperation {
    /// 透传用户数据
    #[builder(into)]
    #[serde(rename = "UserData", default, skip_serializing_if = "Option::is_none")]
    pub user_data: Option<String>,

    /// 优先级 `0` / `1` / `2`
    #[builder(into)]
    #[serde(rename = "JobLevel", default, skip_serializing_if = "Option::is_none")]
    pub job_level: Option<String>,

    /// 检测参数
    #[serde(
        rename = "ImageInspect",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub image_inspect: Option<ImageInspectParams>,

    /// 检测结果（仅响应）
    #[serde(
        rename = "ImageInspectResult",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub image_inspect_result: Option<ImageInspectJobResultDetail>,
}

/// 异步检测参数
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct ImageInspectParams {
    /// 异常后是否自动处理：`true` / `false`
    #[builder(into)]
    #[serde(
        rename = "AutoProcess",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub auto_process: Option<String>,

    /// `BackupObject` / `SwitchObjectToPrivate` / `DeleteObject`
    #[builder(into)]
    #[serde(
        rename = "ProcessType",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub process_type: Option<String>,
}

/// 异步检测结果详情
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct ImageInspectJobResultDetail {
    /// 节点状态
    #[serde(rename = "State", default)]
    pub state: Option<String>,
    /// 错误码
    #[serde(rename = "Code", default)]
    pub code: Option<String>,
    /// 错误描述
    #[serde(rename = "Message", default)]
    pub message: Option<String>,
    /// 输入对象名
    #[serde(rename = "InputObjectName", default)]
    pub input_object_name: Option<String>,
    /// 输入对象 URL
    #[serde(rename = "InputObjectUrl", default)]
    pub input_object_url: Option<String>,
    /// 处理结果
    #[serde(rename = "ProcessResult", default)]
    pub process_result: Option<ImageInspectProcessResult>,
}

/// 异步检测 ProcessResult
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct ImageInspectProcessResult {
    /// 原图大小
    #[serde(rename = "PicSize", default)]
    pub pic_size: Option<i64>,
    /// 原图类型
    #[serde(rename = "PicType", default)]
    pub pic_type: Option<String>,
    /// 是否可疑
    #[serde(rename = "Suspicious", default)]
    pub suspicious: Option<String>,
    /// 起始字节
    #[serde(rename = "SuspiciousBeginByte", default)]
    pub suspicious_begin_byte: Option<i64>,
    /// 结束字节
    #[serde(rename = "SuspiciousEndByte", default)]
    pub suspicious_end_byte: Option<i64>,
    /// 可疑大小
    #[serde(rename = "SuspiciousSize", default)]
    pub suspicious_size: Option<i64>,
    /// 可疑类型
    #[serde(rename = "SuspiciousType", default)]
    pub suspicious_type: Option<String>,
    /// 自动处理结果
    #[serde(rename = "AutoProcessResult", default)]
    pub auto_process_result: Option<ImageInspectAutoProcessResult>,
}

/// 自动处理结果
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct ImageInspectAutoProcessResult {
    /// `Success` / `Failed`
    #[serde(rename = "Code", default)]
    pub code: Option<String>,
    /// 错误信息
    #[serde(rename = "Message", default)]
    pub message: Option<String>,
}

/// 提交 / 查询异常图片检测任务响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreateImageInspectJobResult {
    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<ImageInspectJobDetail>,
}

/// 查询任务响应（类型化 `Operation`）
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeImageInspectJobResult {
    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<ImageInspectJobDetail>,
    /// 不存在的任务 ID
    #[serde(rename = "NonExistJobIds", default)]
    pub non_exist_job_ids: Option<String>,
}

/// 异常图片检测任务详情
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct ImageInspectJobDetail {
    /// 错误码
    #[serde(rename = "Code", default)]
    pub code: Option<String>,
    /// 错误描述
    #[serde(rename = "Message", default)]
    pub message: Option<String>,
    /// 任务 ID
    #[serde(rename = "JobId", default)]
    pub job_id: Option<String>,
    /// Tag
    #[serde(rename = "Tag", default)]
    pub tag: Option<String>,
    /// 状态
    #[serde(rename = "State", default)]
    pub state: Option<String>,
    /// 创建时间
    #[serde(rename = "CreationTime", default)]
    pub creation_time: Option<String>,
    /// 开始时间
    #[serde(rename = "StartTime", default)]
    pub start_time: Option<String>,
    /// 结束时间
    #[serde(rename = "EndTime", default)]
    pub end_time: Option<String>,
    /// 队列 ID
    #[serde(rename = "QueueId", default)]
    pub queue_id: Option<String>,
    /// 输入
    #[serde(rename = "Input", default)]
    pub input: Option<ImageInspectJobDetailInput>,
    /// 操作
    #[serde(rename = "Operation", default)]
    pub operation: Option<ImageInspectJobOperation>,
}

/// 任务详情中的输入
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct ImageInspectJobDetailInput {
    /// 地域
    #[serde(rename = "Region", default)]
    pub region: Option<String>,
    /// 桶 ID
    #[serde(rename = "BucketId", default)]
    pub bucket_id: Option<String>,
    /// 对象键
    #[serde(rename = "Object", default)]
    pub object: Option<String>,
}

/// 异常图片检测任务回调
///
/// 官方文档：
/// - COS：<https://cloud.tencent.com/document/product/436/119433>
/// - CI：<https://cloud.tencent.com/document/product/460/95990>
#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(rename = "Response")]
pub struct ImageInspectJobCallback {
    /// 固定 `TaskFinish`
    #[serde(rename = "EventName", default)]
    pub event_name: Option<String>,
    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<ImageInspectJobDetail>,
}
