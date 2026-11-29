//! 媒体任务查询 / 取消 API 类型
//!
//! 官方文档：
//! - 取消：
//!   - COS：<https://cloud.tencent.com/document/product/436/120620>
//!   - CI：<https://cloud.tencent.com/document/product/460/84803>
//! - 查询指定任务：
//!   - COS：<https://cloud.tencent.com/document/product/436/120621>
//!   - CI：<https://cloud.tencent.com/document/product/460/84765>
//! - 任务列表：
//!   - COS：<https://cloud.tencent.com/document/product/436/120622>
//!   - CI：<https://cloud.tencent.com/document/product/460/84766>

use super::CiService;
use super::shared::{CallBackMqConfig, CiMediaOutput};
use crate::{
    CosRequest, CosResponse, CosResult, FromHttpResponse, RequestParts, Validate,
    ensure_non_empty_str,
};
use bon::Builder;
use http::Method;
use tencent_cloud_cos_derive::CosOptions;

/// 拉取媒体任务列表选项
///
/// `tag` 必填。
#[derive(Debug, Clone, Builder, CosOptions)]
pub struct DescribeMediaJobsOptions {
    /// 任务 Tag（如 `Transcode`）
    #[builder(into)]
    #[cos(query = "tag")]
    pub tag: String,
    /// 队列 ID

    #[builder(into)]
    #[cos(query = "queueId")]
    pub queue_id: Option<String>,
    /// 队列类型

    #[builder(into)]
    #[cos(query = "queueType")]
    pub queue_type: Option<String>,
    /// 工作流 ID

    #[builder(into)]
    #[cos(query = "workflowId")]
    pub workflow_id: Option<String>,
    /// 清单触发任务 ID

    #[builder(into)]
    #[cos(query = "inventoryTriggerJobId")]
    pub inventory_trigger_job_id: Option<String>,
    /// 输入对象键

    #[builder(into)]
    #[cos(query = "inputObject")]
    pub input_object: Option<String>,
    /// 按时间排序：`Desc` / `Asc`

    #[builder(into)]
    #[cos(query = "orderByTime")]
    pub order_by_time: Option<String>,
    /// 分页标记

    #[builder(into)]
    #[cos(query = "nextToken")]
    pub next_token: Option<String>,
    /// 大小

    #[cos(query = "size")]
    pub size: Option<i32>,
    /// 状态过滤

    #[builder(into)]
    #[cos(query = "states")]
    pub states: Option<String>,
    /// 创建时间起点

    #[builder(into)]
    #[cos(query = "startCreationTime")]
    pub start_creation_time: Option<String>,
    /// 创建时间终点

    #[builder(into)]
    #[cos(query = "endCreationTime")]
    pub end_creation_time: Option<String>,
}

/// 媒体任务公共详情（各 Tag 的 Operation 细项按需扩展）
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct MediaJobDetail {
    /// 错误码；仅失败时返回
    #[serde(rename = "Code", default)]
    pub code: Option<String>,

    /// 错误描述；仅失败时返回
    #[serde(rename = "Message", default)]
    pub message: Option<String>,

    /// 任务 ID
    #[serde(rename = "JobId", default)]
    pub job_id: Option<String>,
    /// 标签

    #[serde(rename = "Tag", default)]
    pub tag: Option<String>,

    /// 任务状态
    #[serde(rename = "State", default)]
    pub state: Option<String>,
    /// 进度

    #[serde(rename = "Progress", default)]
    pub progress: Option<String>,

    /// 任务创建时间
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

    /// 待处理输入
    #[serde(rename = "Input", default)]
    pub input: Option<MediaJobInput>,
    /// 操作

    #[serde(rename = "Operation", default)]
    pub operation: Option<MediaJobOperation>,
}

/// 媒体任务输入
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct MediaJobInput {
    /// 存储桶名称
    #[serde(rename = "BucketId", default)]
    pub bucket_id: Option<String>,

    /// COS 对象键
    #[serde(rename = "Object", default)]
    pub object: Option<String>,

    /// 地域
    #[serde(rename = "Region", default)]
    pub region: Option<String>,

    /// 资源 URL
    #[serde(rename = "Url", default)]
    pub url: Option<String>,
}

/// 媒体任务操作（公共字段；Tag 专属子节点可后续扩展）
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct MediaJobOperation {
    /// 模板 ID
    #[serde(rename = "TemplateId", default)]
    pub template_id: Option<String>,
    /// 模板名

    #[serde(rename = "TemplateName", default)]
    pub template_name: Option<String>,
    /// 用户数据

    #[serde(rename = "UserData", default)]
    pub user_data: Option<String>,
    /// 任务级别

    #[serde(rename = "JobLevel", default)]
    pub job_level: Option<String>,
    /// 输出

    #[serde(rename = "Output", default)]
    pub output: Option<CiMediaOutput>,
    /// 回调地址

    #[serde(rename = "CallBack", default)]
    pub call_back: Option<String>,
    /// 回调格式

    #[serde(rename = "CallBackFormat", default)]
    pub call_back_format: Option<String>,
    /// 回调类型

    #[serde(rename = "CallBackType", default)]
    pub call_back_type: Option<String>,
    /// 回调消息队列配置

    #[serde(rename = "CallBackMqConfig", default)]
    pub call_back_mq_config: Option<CallBackMqConfig>,
}

/// 查询指定媒体任务响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeMediaJobResult {
    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<MediaJobDetail>,
    /// 不存在的任务 ID

    #[serde(rename = "NonExistJobIds", default)]
    pub non_exist_job_ids: Option<String>,
}

/// 媒体任务列表响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeMediaJobsResult {
    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<MediaJobDetail>,
    /// 分页标记

    #[serde(rename = "NextToken", default)]
    pub next_token: Option<String>,
}

impl<'a> CiService<'a> {
    // -----------------------------------------------------------------------
    // 媒体任务
    // -----------------------------------------------------------------------

    /// 取消媒体任务（仅未执行任务可取消；最多 10 个 ID，逗号分隔）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/120620>
    /// - CI：<https://cloud.tencent.com/document/product/460/84803>
    pub async fn cancel_media_job(&self, job_ids: impl Into<String>) -> CosResult<CosResponse<()>> {
        let job_ids = job_ids.into();
        ensure_non_empty_str(&job_ids, "job_ids")?;

        let url = self.client.make_ci_url(&format!("jobs/{job_ids}"))?;
        let mut parts = RequestParts::default();
        parts.insert_query("cancel", "");
        let request = CosRequest::builder()
            .url(url)
            .method(Method::PUT)
            .headers(parts.headers)
            .query(parts.query)
            .build();
        self.client.execute(request).await
    }

    /// 查询指定媒体任务（最多 10 个同类型 JobId，逗号分隔）
    ///
    /// 返回公共字段视图 [`DescribeMediaJobResult`]。若需要某 Tag 的完整
    /// `Operation`（如转码、人声分离），请使用类型化方法，例如
    /// [`describe_media_transcode_job`](Self::describe_media_transcode_job) /
    /// [`describe_voice_separate_job`](Self::describe_voice_separate_job)。
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/120621>
    /// - CI：<https://cloud.tencent.com/document/product/460/84765>
    pub async fn describe_media_job(
        &self,
        job_ids: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeMediaJobResult>> {
        self.describe_media_job_as(job_ids).await
    }

    /// 以指定响应类型查询媒体任务（`GET /jobs/{jobId}`）
    ///
    /// 供各域类型化 `describe_*_job` 复用；`R` 为对应 `Describe*JobResult`。
    pub(crate) async fn describe_media_job_as<R: FromHttpResponse>(
        &self,
        job_ids: impl Into<String>,
    ) -> CosResult<CosResponse<R>> {
        let job_ids = job_ids.into();
        ensure_non_empty_str(&job_ids, "job_ids")?;

        let url = self.client.make_ci_url(&format!("jobs/{job_ids}"))?;
        let request = self.client.simple_request(url, Method::GET);
        self.client.execute(request).await
    }

    /// 获取符合条件的媒体任务列表
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/120622>
    /// - CI：<https://cloud.tencent.com/document/product/460/84766>
    pub async fn describe_media_jobs(
        &self,
        opt: DescribeMediaJobsOptions,
    ) -> CosResult<CosResponse<DescribeMediaJobsResult>> {
        opt.validate()?;

        let url = self.client.make_ci_url("jobs")?;
        let parts = RequestParts::from_options(Some(&opt))?;
        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(parts.headers)
            .query(parts.query)
            .build();
        self.client.execute(request).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::Result;

    #[test]
    fn test_describe_media_job_result_xml() -> Result<()> {
        let xml = concat!(
            "<Response>",
            "<JobsDetail>",
            "<Code>Success</Code>",
            "<JobId>j1</JobId>",
            "<State>Running</State>",
            "<Progress>30</Progress>",
            "<Tag>Transcode</Tag>",
            "<QueueId>p1</QueueId>",
            "<Input><BucketId>b</BucketId><Object>in.mp4</Object><Region>ap-chongqing</Region></Input>",
            "<Operation><TemplateId>t1</TemplateId>",
            "<Output><Region>ap-chongqing</Region><Bucket>b</Bucket><Object>out.mp4</Object></Output>",
            "</Operation>",
            "</JobsDetail>",
            "<NonExistJobIds>x,y</NonExistJobIds>",
            "</Response>",
        );
        let resp: DescribeMediaJobResult = quick_xml::de::from_str(xml)?;
        assert_eq!(resp.jobs_detail.len(), 1);
        assert_eq!(resp.jobs_detail[0].job_id.as_deref(), Some("j1"));
        assert_eq!(resp.jobs_detail[0].tag.as_deref(), Some("Transcode"));
        assert_eq!(resp.non_exist_job_ids.as_deref(), Some("x,y"));
        assert_eq!(
            resp.jobs_detail[0]
                .operation
                .as_ref()
                .and_then(|o| o.template_id.as_deref()),
            Some("t1")
        );
        Ok(())
    }

    #[test]
    fn test_describe_media_jobs_options_query() -> Result<()> {
        use crate::RequestParts;
        let opt = DescribeMediaJobsOptions::builder()
            .tag("Transcode")
            .queue_id("p1")
            .size(20)
            .build();
        let parts = RequestParts::from_options(Some(&opt))?;
        assert_eq!(
            parts.query.get("tag").map(String::as_str),
            Some("Transcode")
        );
        assert_eq!(parts.query.get("queueId").map(String::as_str), Some("p1"));
        assert_eq!(parts.query.get("size").map(String::as_str), Some("20"));
        Ok(())
    }

    #[test]
    fn test_describe_media_transcode_job_result_xml() -> Result<()> {
        use crate::ci::DescribeMediaTranscodeJobResult;
        let xml = concat!(
            "<Response>",
            "<JobsDetail>",
            "<JobId>j1</JobId>",
            "<Tag>Transcode</Tag>",
            "<State>Success</State>",
            "<Operation><TemplateId>t1</TemplateId>",
            "<Output><Region>ap-chongqing</Region><Bucket>b</Bucket><Object>out.mp4</Object></Output>",
            "</Operation>",
            "</JobsDetail>",
            "<NonExistJobIds>x</NonExistJobIds>",
            "</Response>",
        );
        let resp: DescribeMediaTranscodeJobResult = quick_xml::de::from_str(xml)?;
        assert_eq!(resp.jobs_detail[0].job_id.as_deref(), Some("j1"));
        assert_eq!(
            resp.jobs_detail[0]
                .operation
                .as_ref()
                .and_then(|o| o.template_id.as_deref()),
            Some("t1")
        );
        assert_eq!(resp.non_exist_job_ids.as_deref(), Some("x"));
        Ok(())
    }
}
