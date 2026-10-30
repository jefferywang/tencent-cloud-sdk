//! 批量处理（Batch）服务
//!
//! Host 为 `{uin}.cos-control.{region}.myqcloud.com`，请求需携带 `x-cos-appid`。
//! 通过 [`BaseUrl::with_batch`](crate::BaseUrl::with_batch) 或
//! [`CosClient::set_batch_url`](crate::CosClient::set_batch_url) 配置域名后，
//! 使用 [`CosClient::batch`](crate::CosClient::batch) 调用。

mod types;

pub use types::*;

use http::Method;

use crate::{CosError, CosRequest, CosResponse, CosResult, RequestParts, helper::md5_base64};

use super::CosClient;

/// 批量处理服务
///
/// 通过 `client.batch()` 获取。
pub struct BatchService<'a> {
    pub(crate) client: &'a CosClient,
}

impl<'a> BatchService<'a> {
    fn with_appid(&self, mut parts: RequestParts, appid: &str) -> CosResult<RequestParts> {
        parts.insert_header("x-cos-appid", &appid)?;
        Ok(parts)
    }

    /// 创建批量处理任务
    ///
    /// 对应 COS API: CreateJob
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/38608>
    ///
    /// SDK 会自动计算并设置 `Content-MD5`。`appid` 写入 `x-cos-appid` 请求头。
    pub async fn create_job(
        &self,
        appid: impl Into<String>,
        req: CreateJobRequest,
    ) -> CosResult<CosResponse<CreateJobResult>> {
        if !(0..=i32::MAX).contains(&req.priority) {
            return Err(CosError::InvalidParameter(
                "priority must be in range 0..=2147483647".into(),
            ));
        }
        let token = req.client_request_token.as_str();
        if token.is_empty() || token.len() > 64 {
            return Err(CosError::InvalidParameter(
                "client_request_token length must be 1..=64".into(),
            ));
        }

        let url = self.client.make_batch_url("jobs")?;
        let mut parts = RequestParts::default();
        parts.set_xml_body(&req)?;
        let content_md5 = md5_base64(parts.body.as_deref().unwrap_or_default());
        parts.insert_header("content-md5", &content_md5)?;
        let parts = self.with_appid(parts, &appid.into())?;

        let request = CosRequest::builder()
            .url(url)
            .method(Method::POST)
            .headers(parts.headers)
            .query(parts.query)
            .maybe_body(parts.body)
            .build();

        self.client.execute(request).await
    }

    /// 查询批量处理任务详情
    ///
    /// 对应 COS API: DescribeJob
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/38609>
    pub async fn describe_job(
        &self,
        appid: impl Into<String>,
        job_id: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeJobResult>> {
        let job_id = job_id.into();
        if job_id.is_empty() {
            return Err(CosError::InvalidParameter(
                "job_id must not be empty".into(),
            ));
        }
        let url = self.client.make_batch_url(&format!("jobs/{job_id}"))?;
        let parts = self.with_appid(RequestParts::default(), &appid.into())?;
        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(parts.headers)
            .build();
        self.client.execute(request).await
    }

    /// 列出批量处理任务
    ///
    /// 对应 COS API: ListJobs
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/38611>
    pub async fn list_jobs(
        &self,
        appid: impl Into<String>,
        opt: Option<ListJobsOptions>,
    ) -> CosResult<CosResponse<ListJobsResult>> {
        if let Some(max) = opt.as_ref().and_then(|o| o.max_results)
            && !(1..=1000).contains(&max)
        {
            return Err(CosError::InvalidParameter(
                "max_results must be in range 1..=1000".into(),
            ));
        }

        let url = self.client.make_batch_url("jobs")?;
        let mut parts = RequestParts::from_options(opt.as_ref())?;
        parts = self.with_appid(parts, &appid.into())?;
        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(parts.headers)
            .query(parts.query)
            .build();
        self.client.execute(request).await
    }

    /// 更新任务优先级
    ///
    /// 对应 COS API: UpdateJobPriority
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/38612>
    pub async fn update_job_priority(
        &self,
        appid: impl Into<String>,
        job_id: impl Into<String>,
        priority: i32,
    ) -> CosResult<CosResponse<UpdateJobPriorityResult>> {
        let job_id = job_id.into();
        if job_id.is_empty() {
            return Err(CosError::InvalidParameter(
                "job_id must not be empty".into(),
            ));
        }
        if priority < 0 {
            return Err(CosError::InvalidParameter(
                "priority must be in range 0..=2147483647".into(),
            ));
        }

        let mut url = self
            .client
            .make_batch_url(&format!("jobs/{job_id}/priority"))?;
        url.query_pairs_mut()
            .append_pair("priority", &priority.to_string());

        let parts = self.with_appid(RequestParts::default(), &appid.into())?;
        let request = CosRequest::builder()
            .url(url)
            .method(Method::POST)
            .headers(parts.headers)
            .build();
        self.client.execute(request).await
    }

    /// 更新任务状态（确认执行或取消）
    ///
    /// 对应 COS API: UpdateJobStatus
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/38613>
    ///
    /// `requested_job_status` 仅支持 `Ready`（确认并执行）或 `Cancelled`（取消）。
    pub async fn update_job_status(
        &self,
        appid: impl Into<String>,
        job_id: impl Into<String>,
        requested_job_status: impl Into<String>,
        status_update_reason: Option<String>,
    ) -> CosResult<CosResponse<UpdateJobStatusResult>> {
        let job_id = job_id.into();
        if job_id.is_empty() {
            return Err(CosError::InvalidParameter(
                "job_id must not be empty".into(),
            ));
        }
        let status = requested_job_status.into();
        if status != "Ready" && status != "Cancelled" {
            return Err(CosError::InvalidParameter(
                "requested_job_status must be Ready or Cancelled".into(),
            ));
        }
        if let Some(reason) = status_update_reason.as_ref()
            && reason.len() > 256
        {
            return Err(CosError::InvalidParameter(
                "status_update_reason length must be <= 256".into(),
            ));
        }

        let mut url = self
            .client
            .make_batch_url(&format!("jobs/{job_id}/status"))?;
        {
            let mut pairs = url.query_pairs_mut();
            pairs.append_pair("requestedJobStatus", &status);
            if let Some(reason) = status_update_reason.as_ref() {
                pairs.append_pair("statusUpdateReason", reason);
            }
        }

        let parts = self.with_appid(RequestParts::default(), &appid.into())?;
        let request = CosRequest::builder()
            .url(url)
            .method(Method::POST)
            .headers(parts.headers)
            .build();
        self.client.execute(request).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CosResult, RequestParts};

    #[test]
    fn test_create_job_request_xml() -> CosResult<()> {
        let req = CreateJobRequest::builder()
            .client_request_token("184ce261-18af-5e3d-3e30-253723cfd937")
            .confirmation_required(false)
            .description("example-job")
            .manifest(
                Manifest::builder()
                    .location(
                        ManifestLocation::builder()
                            .etag("15150651828fa9cdcb8356b6d1c7638b")
                            .object_arn(
                                "qcs::cos:ap-guangzhou:uid/1250000000:examplebucket-1250000000/manifest.csv",
                            )
                            .build(),
                    )
                    .spec(
                        ManifestSpec::builder()
                            .format("COSBatchOperations_CSV_V1")
                            .fields(ManifestFields::from_members(["Bucket", "Key"]))
                            .build(),
                    )
                    .build(),
            )
            .operation(Operation::put_object_copy(
                CosPutObjectCopy::builder()
                    .target_resource(
                        "qcs::cos:ap-guangzhou:uid/1250000000:destbucket-1250000000",
                    )
                    .build(),
            ))
            .priority(10)
            .report(
                Report::builder()
                    .bucket("qcs::cos:ap-guangzhou:uid/1250000000:examplebucket-1250000000")
                    .enabled(true)
                    .format("Report_CSV_V1")
                    .prefix("job-result")
                    .report_scope("AllTasks")
                    .build(),
            )
            .role_arn("qcs::cam::uin/100000000001:roleName/COS_Batch_QcsRole")
            .build();

        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.starts_with("<CreateJobRequest>"));
        assert!(xml.contains(
            "<ClientRequestToken>184ce261-18af-5e3d-3e30-253723cfd937</ClientRequestToken>"
        ));
        assert!(xml.contains("<ConfirmationRequired>false</ConfirmationRequired>"));
        assert!(xml.contains("<Format>COSBatchOperations_CSV_V1</Format>"));
        assert!(xml.contains("<member>Bucket</member>"));
        assert!(xml.contains("<member>Key</member>"));
        assert!(xml.contains("<COSPutObjectCopy>"));
        assert!(xml.contains("<TargetResource>"));
        assert!(xml.contains("<Enabled>true</Enabled>"));
        assert!(xml.contains("<ReportScope>AllTasks</ReportScope>"));
        assert!(!xml.contains("COSDeleteObject"));
        Ok(())
    }

    #[test]
    fn test_operation_delete_xml() -> CosResult<()> {
        let op = Operation::delete_object();
        let xml = quick_xml::se::to_string(&op)?;
        assert!(xml.contains("<COSDeleteObject") || xml.contains("<COSDeleteObject/>"));
        Ok(())
    }

    #[test]
    fn test_create_job_result_xml() -> CosResult<()> {
        let xml = "<CreateJobResult><JobId>53dc6228-c50b-46f7-8ad7-65e7159f1aae</JobId></CreateJobResult>";
        let result: CreateJobResult = quick_xml::de::from_str(xml)?;
        assert_eq!(result.job_id, "53dc6228-c50b-46f7-8ad7-65e7159f1aae");
        Ok(())
    }

    #[test]
    fn test_list_jobs_result_xml() -> CosResult<()> {
        let xml = concat!(
            "<ListJobsResult>",
            "<Jobs>",
            "<member>",
            "<JobId>066d919e-49b9-429e-b844-e17ea7b16421</JobId>",
            "<Operation>COSPutObjectCopy</Operation>",
            "<Priority>10</Priority>",
            "<Status>Complete</Status>",
            "<ProgressSummary>",
            "<NumberOfTasksFailed>0</NumberOfTasksFailed>",
            "<NumberOfTasksSucceeded>2</NumberOfTasksSucceeded>",
            "<TotalNumberOfTasks>2</TotalNumberOfTasks>",
            "</ProgressSummary>",
            "</member>",
            "</Jobs>",
            "<NextToken>066d919e-49b9-429e-b844-e17ea7b16421</NextToken>",
            "</ListJobsResult>",
        );
        let result: ListJobsResult = quick_xml::de::from_str(xml)?;
        assert_eq!(
            result.next_token.as_deref(),
            Some("066d919e-49b9-429e-b844-e17ea7b16421")
        );
        let members = &result.jobs.as_ref().unwrap().members;
        assert_eq!(members.len(), 1);
        assert_eq!(members[0].job_id, "066d919e-49b9-429e-b844-e17ea7b16421");
        assert_eq!(members[0].operation.as_deref(), Some("COSPutObjectCopy"));
        assert_eq!(
            members[0]
                .progress_summary
                .as_ref()
                .unwrap()
                .total_number_of_tasks,
            2
        );
        Ok(())
    }

    #[test]
    fn test_describe_job_result_xml() -> CosResult<()> {
        let xml = concat!(
            "<DescribeJobResult><Job>",
            "<JobId>53dc6228-c50b-46f7-8ad7-65e7159f1aae</JobId>",
            "<Priority>10</Priority>",
            "<Status>Complete</Status>",
            "<RoleArn>qcs::cam::uin/100000000001:roleName/COS_Batch_QcsRole</RoleArn>",
            "<ProgressSummary>",
            "<NumberOfTasksFailed>0</NumberOfTasksFailed>",
            "<NumberOfTasksSucceeded>1</NumberOfTasksSucceeded>",
            "<TotalNumberOfTasks>1</TotalNumberOfTasks>",
            "</ProgressSummary>",
            "</Job></DescribeJobResult>",
        );
        let result: DescribeJobResult = quick_xml::de::from_str(xml)?;
        let job = result.job.unwrap();
        assert_eq!(job.job_id, "53dc6228-c50b-46f7-8ad7-65e7159f1aae");
        assert_eq!(job.status.as_deref(), Some("Complete"));
        assert_eq!(job.priority, 10);
        Ok(())
    }

    #[test]
    fn test_update_results_xml() -> CosResult<()> {
        let p: UpdateJobPriorityResult = quick_xml::de::from_str(
            "<UpdateJobPriorityResult><JobId>j1</JobId><Priority>1</Priority></UpdateJobPriorityResult>",
        )?;
        assert_eq!(p.job_id, "j1");
        assert_eq!(p.priority, 1);

        let s: UpdateJobStatusResult = quick_xml::de::from_str(concat!(
            "<UpdateJobStatusResult>",
            "<JobId>j1</JobId>",
            "<Status>Cancelled</Status>",
            "<StatusUpdateReason>Reason</StatusUpdateReason>",
            "</UpdateJobStatusResult>",
        ))?;
        assert_eq!(s.job_id, "j1");
        assert_eq!(s.status.as_deref(), Some("Cancelled"));
        assert_eq!(s.status_update_reason.as_deref(), Some("Reason"));
        Ok(())
    }

    #[test]
    fn test_list_jobs_options_query() -> CosResult<()> {
        let opt = ListJobsOptions::builder()
            .job_statuses("Active")
            .max_results(100)
            .next_token("token-1")
            .build();
        let parts = RequestParts::from_options(Some(&opt))?;
        assert_eq!(
            parts.query.get("jobStatuses").map(String::as_str),
            Some("Active")
        );
        assert_eq!(
            parts.query.get("maxResults").map(String::as_str),
            Some("100")
        );
        assert_eq!(
            parts.query.get("nextToken").map(String::as_str),
            Some("token-1")
        );
        Ok(())
    }

    #[test]
    fn test_restore_and_tagging_operation_xml() -> CosResult<()> {
        let restore = Operation::initiate_restore_object(
            CosInitiateRestoreObject::builder()
                .expiration_in_days(7)
                .job_tier("Standard")
                .build(),
        );
        let xml = quick_xml::se::to_string(&restore)?;
        assert!(xml.contains("<COSInitiateRestoreObject>"));
        assert!(xml.contains("<ExpirationInDays>7</ExpirationInDays>"));
        assert!(xml.contains("<JobTier>Standard</JobTier>"));

        let tagging = Operation::put_object_tagging(
            CosPutObjectTagging::builder()
                .tagging_directive("Replaced")
                .tag_set(NewObjectTagging::from_tags([CosTag::new("env", "prod")]))
                .build(),
        );
        let xml = quick_xml::se::to_string(&tagging)?;
        assert!(xml.contains("<COSPutObjectTagging>"));
        assert!(xml.contains("<COSTag>"));
        assert!(xml.contains("<Key>env</Key>"));
        Ok(())
    }
}
