//! 文档转码异步任务 / AIGC 标识
//!
//! 官方文档：
//! - 提交转码：
//!   - COS：<https://cloud.tencent.com/document/product/436/121092>
//!   - CI：<https://cloud.tencent.com/document/product/460/46942>
//! - 查询任务：
//!   - COS：<https://cloud.tencent.com/document/product/436/121093>
//!   - CI：<https://cloud.tencent.com/document/product/460/46943>
//! - 拉取任务：
//!   - COS：<https://cloud.tencent.com/document/product/436/121094>
//!   - CI：<https://cloud.tencent.com/document/product/460/46944>
//! - 添加 AIGC 标识：
//!   - COS：<https://cloud.tencent.com/document/product/436/124904>
//!   - CI：<https://cloud.tencent.com/document/product/460/123076>

use bon::Builder;
use tencent_cloud_cos_derive::CosOptions;

use super::super::shared::CiMediaOutput;
use crate::FromHttpResponse;
use crate::ci::MediaAigcMetadata;

/// 文档转码参数（`DocProcess`）
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct DocProcessParams {
    /// 源文件后缀类型
    #[builder(into)]
    #[serde(rename = "SrcType", default, skip_serializing_if = "Option::is_none")]
    pub src_type: Option<String>,
    /// 目标类型：`jpg` / `png` / `pdf`
    #[builder(into)]
    #[serde(rename = "TgtType", default, skip_serializing_if = "Option::is_none")]
    pub tgt_type: Option<String>,
    /// 起始页
    #[serde(rename = "StartPage", default, skip_serializing_if = "Option::is_none")]
    pub start_page: Option<i32>,
    /// 结束页，`-1` 表示全部
    #[serde(rename = "EndPage", default, skip_serializing_if = "Option::is_none")]
    pub end_page: Option<i32>,
    /// Excel：表 ID，`0` 表示全部
    #[serde(rename = "SheetId", default, skip_serializing_if = "Option::is_none")]
    pub sheet_id: Option<i32>,
    /// Excel：纸张方向，`0` 垂直
    #[serde(
        rename = "PaperDirection",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub paper_direction: Option<i32>,
    /// Excel：纸张大小
    #[serde(rename = "PaperSize", default, skip_serializing_if = "Option::is_none")]
    pub paper_size: Option<i32>,
    /// 图片处理参数
    #[builder(into)]
    #[serde(
        rename = "ImageParams",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub image_params: Option<String>,
    /// 图片质量 [1, 100]
    #[serde(rename = "Quality", default, skip_serializing_if = "Option::is_none")]
    pub quality: Option<i32>,
    /// 缩放 [10, 200]
    #[serde(rename = "Zoom", default, skip_serializing_if = "Option::is_none")]
    pub zoom: Option<i32>,
    /// 渲染 DPI [96, 600]
    #[serde(rename = "ImageDpi", default, skip_serializing_if = "Option::is_none")]
    pub image_dpi: Option<i32>,
}

/// 文档转码任务输入
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct DocProcessJobInput {
    /// 对象键
    #[builder(into)]
    #[serde(rename = "Object")]
    pub object: String,
}

/// 任务详情中的输入
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct DocProcessJobDetailInput {
    /// 地域
    #[serde(rename = "Region", default)]
    pub region: Option<String>,
    /// 存储桶
    #[serde(rename = "BucketId", default)]
    pub bucket_id: Option<String>,
    /// 对象键
    #[serde(rename = "Object", default)]
    pub object: Option<String>,
}

/// 文档转码产物页信息
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct DocProcessPageInfo {
    /// 页码 / SheetId
    #[serde(rename = "PageNo", default)]
    pub page_no: Option<i32>,
    /// 产物 COS 路径
    #[serde(rename = "TgtUri", default)]
    pub tgt_uri: Option<String>,
    /// 当前 Sheet 生成图片总数
    #[serde(rename = "X-SheetPics", default)]
    pub sheet_pics: Option<i32>,
    /// 在整个文件中的序号
    #[serde(rename = "PicIndex", default)]
    pub pic_index: Option<i32>,
    /// 在 Sheet 中的序号
    #[serde(rename = "PicNum", default)]
    pub pic_num: Option<i32>,
}

/// 文档转码任务结果
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct DocProcessResult {
    /// 产物页列表
    #[serde(rename = "PageInfo", default)]
    pub page_info: Vec<DocProcessPageInfo>,
    /// 目标格式
    #[serde(rename = "TgtType", default)]
    pub tgt_type: Option<String>,
    /// 产物总数
    #[serde(rename = "TotalPageCount", default)]
    pub total_page_count: Option<i32>,
    /// 成功数
    #[serde(rename = "SuccPageCount", default)]
    pub succ_page_count: Option<i32>,
    /// 失败数
    #[serde(rename = "FailPageCount", default)]
    pub fail_page_count: Option<i32>,
    /// Sheet 总数（Excel）
    #[serde(rename = "TotalSheetCount", default)]
    pub total_sheet_count: Option<i32>,
}

/// 文档转码任务操作
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct DocProcessOperation {
    /// 转码参数
    #[serde(
        rename = "DocProcess",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub doc_process: Option<DocProcessParams>,
    /// 输出配置
    #[serde(rename = "Output", default, skip_serializing_if = "Option::is_none")]
    pub output: Option<CiMediaOutput>,
    /// 转码结果（响应）
    #[serde(rename = "DocProcessResult", default, skip_serializing)]
    pub doc_process_result: Option<DocProcessResult>,
}

/// 提交文档转码任务
#[derive(Debug, Clone, Builder, serde::Serialize)]
#[serde(rename = "Request")]
pub struct CreateDocProcessJobRequest {
    /// Tag，固定 `DocProcess`
    #[builder(into)]
    #[serde(rename = "Tag")]
    pub tag: String,
    /// 输入
    #[serde(rename = "Input")]
    pub input: DocProcessJobInput,
    /// 操作
    #[serde(rename = "Operation")]
    pub operation: DocProcessOperation,
    /// 队列 ID
    #[builder(into)]
    #[serde(rename = "QueueId", default, skip_serializing_if = "Option::is_none")]
    pub queue_id: Option<String>,
}

impl Default for CreateDocProcessJobRequest {
    fn default() -> Self {
        Self {
            tag: "DocProcess".into(),
            input: DocProcessJobInput::default(),
            operation: DocProcessOperation::default(),
            queue_id: None,
        }
    }
}

/// 文档转码任务详情
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct DocProcessJobDetail {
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
    /// 队列类型
    #[serde(rename = "QueueType", default)]
    pub queue_type: Option<String>,
    /// 输入
    #[serde(rename = "Input", default)]
    pub input: Option<DocProcessJobDetailInput>,
    /// 操作
    #[serde(rename = "Operation", default)]
    pub operation: Option<DocProcessOperation>,
}

/// 提交文档转码任务响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreateDocProcessJobResult {
    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<DocProcessJobDetail>,
}

/// 文档转码任务回调
#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(rename = "Response")]
pub struct DocProcessJobCallback {
    /// 事件名（如 `TaskFinish`）
    #[serde(rename = "EventName", default)]
    pub event_name: Option<String>,
    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<DocProcessJobDetail>,
}

/// 查询指定文档转码任务响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeDocProcessJobResult {
    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<DocProcessJobDetail>,
    /// 不存在的任务 ID
    #[serde(rename = "NonExistJobIds", default)]
    pub non_exist_job_ids: Option<String>,
}

/// 拉取文档转码任务列表选项
#[derive(Debug, Clone, Builder, CosOptions)]
pub struct DescribeDocProcessJobsOptions {
    /// 任务 Tag，固定 `DocProcess`
    #[builder(into)]
    #[cos(query = "tag")]
    pub tag: String,
    /// 队列 ID
    #[builder(into)]
    #[cos(query = "queueId")]
    pub queue_id: Option<String>,
    /// 排序：`asc` / `desc`
    #[builder(into)]
    #[cos(query = "orderByTime")]
    pub order_by_time: Option<String>,
    /// 翻页 Token
    #[builder(into)]
    #[cos(query = "nextToken")]
    pub next_token: Option<String>,
    /// 拉取数量，默认 10，最大 100
    #[cos(query = "size")]
    pub size: Option<i32>,
    /// 状态，逗号分隔
    #[builder(into)]
    #[cos(query = "states")]
    pub states: Option<String>,
    /// 创建时间下限
    #[builder(into)]
    #[cos(query = "startCreationTime")]
    pub start_creation_time: Option<String>,
    /// 创建时间上限
    #[builder(into)]
    #[cos(query = "endCreationTime")]
    pub end_creation_time: Option<String>,
}

impl Default for DescribeDocProcessJobsOptions {
    fn default() -> Self {
        Self {
            tag: "DocProcess".into(),
            queue_id: None,
            order_by_time: None,
            next_token: None,
            size: None,
            states: None,
            start_creation_time: None,
            end_creation_time: None,
        }
    }
}

/// 拉取文档转码任务列表响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeDocProcessJobsResult {
    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<DocProcessJobDetail>,
    /// 翻页 Token
    #[serde(rename = "NextToken", default)]
    pub next_token: Option<String>,
}

/// 文档 AIGC 元数据参数容器
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct DocAigcMetadataParams {
    /// AIGC 标识内容
    #[serde(rename = "AIGCMetadata")]
    pub aigc_metadata: MediaAigcMetadata,
}

/// 文档 AIGC 元数据任务操作
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct DocAigcMetadataOperation {
    /// AIGC 参数
    #[serde(rename = "DocAIGCMetadata")]
    pub doc_aigc_metadata: DocAigcMetadataParams,
    /// 输出配置
    #[serde(rename = "Output")]
    pub output: CiMediaOutput,
}

/// 提交文档 AIGC 元数据任务
#[derive(Debug, Clone, Builder, serde::Serialize)]
#[serde(rename = "Request")]
pub struct CreateDocAigcMetadataJobRequest {
    /// Tag，固定 `DocAIGCMetadata`
    #[builder(into)]
    #[serde(rename = "Tag")]
    pub tag: String,
    /// 输入
    #[serde(rename = "Input")]
    pub input: DocProcessJobInput,
    /// 操作
    #[serde(rename = "Operation")]
    pub operation: DocAigcMetadataOperation,
}

impl Default for CreateDocAigcMetadataJobRequest {
    fn default() -> Self {
        Self {
            tag: "DocAIGCMetadata".into(),
            input: DocProcessJobInput::default(),
            operation: DocAigcMetadataOperation::default(),
        }
    }
}

/// 文档 AIGC 元数据任务详情
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct DocAigcMetadataJobDetail {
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
    /// 队列 ID
    #[serde(rename = "QueueId", default)]
    pub queue_id: Option<String>,
    /// 输入
    #[serde(rename = "Input", default)]
    pub input: Option<DocProcessJobDetailInput>,
    /// 操作
    #[serde(rename = "Operation", default)]
    pub operation: Option<DocAigcMetadataOperation>,
}

/// 提交文档 AIGC 元数据任务响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreateDocAigcMetadataJobResult {
    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<DocAigcMetadataJobDetail>,
}

/// 查询任务响应（类型化 `Operation`）
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeDocAigcMetadataJobResult {
    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<DocAigcMetadataJobDetail>,
    /// 不存在的任务 ID
    #[serde(rename = "NonExistJobIds", default)]
    pub non_exist_job_ids: Option<String>,
}
