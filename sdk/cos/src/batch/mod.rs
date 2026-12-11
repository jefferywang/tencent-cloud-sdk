//! 批量处理（Batch）服务
//!
//! Host 为 `{uin}.cos-control.{region}.myqcloud.com`，请求需携带 `x-cos-appid`。
//! 通过 [`BaseUrl::with_batch`](crate::BaseUrl::with_batch) 或
//! [`CosClient::set_batch_url`](crate::CosClient::set_batch_url) 配置域名后，
//! 使用 [`CosClient::batch`](crate::CosClient::batch)（传入 `appid`）调用。
//!
//! # 能力清单
//!
//! | 方法 | 说明 |
//! |------|------|
//! | [`BatchService::create_job`] | 创建批量处理任务 |
//! | [`BatchService::describe_job`] | 查询任务详情 |
//! | [`BatchService::list_jobs`] | 列出任务 |
//! | [`BatchService::update_job_priority`] | 更新任务优先级 |
//! | [`BatchService::update_job_status`] | 更新任务状态（如取消） |
//!
//! # 简单用法
//!
//! ```no_run
//! use tencent_cloud_cos::batch::ListJobsOptions;
//! use tencent_cloud_common::Credential;
//! use tencent_cloud_cos::{BaseUrl, CosClient, Region};
//!
//! # async fn example() -> tencent_cloud_cos::CosResult<()> {
//! let base_url = BaseUrl::from_bucket_info(
//!     "examplebucket-1250000000",
//!     Region::Shanghai,
//!     true,
//! )?
//! .with_batch("100000000001", Region::Shanghai, true)?;
//!
//! let client = CosClient::builder()
//!     .credential(
//!         Credential::builder()
//!             .secret_id("AKIDxxxxxxxx")
//!             .secret_key("xxxxxxxx")
//!             .build(),
//!     )
//!     .base_url(base_url)
//!     .build()?;
//!
//! // appid 会写入该服务下全部请求的 `x-cos-appid`
//! let jobs = client
//!     .batch("1250000000")
//!     .list_jobs(Some(ListJobsOptions::builder().max_results(10).build()))
//!     .await?;
//! let count = jobs
//!     .data
//!     .jobs
//!     .as_ref()
//!     .map(|j| j.members.len())
//!     .unwrap_or(0);
//! println!("jobs: {count}");
//! # Ok(())
//! # }
//! ```
//!
//! 官方文档：<https://cloud.tencent.com/document/product/436/38604>

mod types;
mod validate;

pub use types::*;

use http::Method;

use crate::{
    CosRequest, CosResponse, CosResult, RequestParts, Validate, ensure_in_range,
    ensure_max_str_len, ensure_non_empty_str, ensure_one_of, helper::md5_base64,
};

use super::CosClient;

/// 批量处理服务
///
/// 通过 `client.batch(appid)` 获取；`appid` 会写入该服务下全部请求的 `x-cos-appid`。
pub struct BatchService<'a> {
    pub(crate) client: &'a CosClient,
    pub(crate) appid: String,
}

impl<'a> BatchService<'a> {
    fn with_appid(&self, mut parts: RequestParts) -> CosResult<RequestParts> {
        parts.insert_header("x-cos-appid", &self.appid)?;
        Ok(parts)
    }

    /// 创建批量处理任务
    ///
    /// 对应 COS API: CreateJob
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/38608>
    ///
    /// SDK 会自动计算并设置 `Content-MD5`。
    pub async fn create_job(
        &self,
        req: CreateJobRequest,
    ) -> CosResult<CosResponse<CreateJobResult>> {
        req.validate()?;

        let url = self.client.make_batch_url("jobs")?;
        let mut parts = RequestParts::default();
        parts.set_xml_body(&req)?;
        let content_md5 = md5_base64(parts.body.as_deref().unwrap_or_default());
        parts.insert_header("content-md5", &content_md5)?;
        let parts = self.with_appid(parts)?;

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
        job_id: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeJobResult>> {
        let job_id = job_id.into();
        ensure_non_empty_str(&job_id, "job_id")?;
        let url = self.client.make_batch_url(&format!("jobs/{job_id}"))?;
        let parts = self.with_appid(RequestParts::default())?;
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
        opt: Option<ListJobsOptions>,
    ) -> CosResult<CosResponse<ListJobsResult>> {
        if let Some(opt) = opt.as_ref() {
            opt.validate()?;
        }

        let url = self.client.make_batch_url("jobs")?;
        let mut parts = RequestParts::from_options(opt.as_ref())?;
        parts = self.with_appid(parts)?;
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
        job_id: impl Into<String>,
        priority: i32,
    ) -> CosResult<CosResponse<UpdateJobPriorityResult>> {
        let job_id = job_id.into();
        ensure_non_empty_str(&job_id, "job_id")?;
        ensure_in_range(&priority, 0..=i32::MAX, "priority")?;

        let mut url = self
            .client
            .make_batch_url(&format!("jobs/{job_id}/priority"))?;
        url.query_pairs_mut()
            .append_pair("priority", &priority.to_string());

        let parts = self.with_appid(RequestParts::default())?;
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
        job_id: impl Into<String>,
        requested_job_status: impl Into<String>,
        status_update_reason: Option<String>,
    ) -> CosResult<CosResponse<UpdateJobStatusResult>> {
        let job_id = job_id.into();
        ensure_non_empty_str(&job_id, "job_id")?;
        let status = requested_job_status.into();
        ensure_one_of(&status, &["Ready", "Cancelled"], "requested_job_status")?;
        if let Some(reason) = status_update_reason.as_ref() {
            ensure_max_str_len(reason, 256, "status_update_reason")?;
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

        let parts = self.with_appid(RequestParts::default())?;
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

    /// CreateJob：覆盖 PutObjectCopy 的 ACL / 前缀替换 / 元数据 / 存储类型等扩展字段。
    #[test]
    fn test_create_job_put_object_copy_extended_xml() -> CosResult<()> {
        let req = CreateJobRequest::builder()
            .client_request_token("token-extended-copy")
            .manifest(
                Manifest::builder()
                    .location(
                        ManifestLocation::builder()
                            .etag("etag-1")
                            .object_arn(
                                "qcs::cos:ap-guangzhou:uid/1250000000:src-1250000000/manifest.csv",
                            )
                            .object_version_id("ver-1")
                            .build(),
                    )
                    .spec(
                        ManifestSpec::builder()
                            .format("COSBatchOperations_CSV_V1")
                            .fields(ManifestFields::from_members(["Bucket", "Key", "VersionId"]))
                            .build(),
                    )
                    .build(),
            )
            .operation(Operation::put_object_copy(
                CosPutObjectCopy::builder()
                    .target_resource("qcs::cos:ap-guangzhou:uid/1250000000:dest-1250000000")
                    .access_control_directive("Replaced")
                    .canned_access_control_list("private")
                    .access_control_grants(AccessControlGrants {
                        grants: vec![
                            CosGrant::builder()
                                .grantee(
                                    BatchGrantee::builder()
                                        .identifier("qcs::cam::uin/100000000001:uin/100000000001")
                                        .type_identifier("ID")
                                        .display_name("owner")
                                        .build(),
                                )
                                .permission("FULL_CONTROL")
                                .build(),
                        ],
                    })
                    .prefix_replace(true)
                    .resources_prefix("pic/")
                    .target_key_prefix("archive/")
                    .metadata_directive("Replaced")
                    .new_object_metadata(
                        NewObjectMetadata::builder()
                            .content_type("image/jpeg")
                            .cache_control("max-age=3600")
                            .sse_algorithm("AES256")
                            .user_metadata(UserMetadataList {
                                member: vec![
                                    MetadataEntry::builder()
                                        .key("x-cos-meta-source")
                                        .value("batch")
                                        .build(),
                                ],
                            })
                            .build(),
                    )
                    .tagging_directive("Replaced")
                    .new_object_tagging(NewObjectTagging::from_tags([CosTag::new("env", "prod")]))
                    .storage_class("STANDARD_IA")
                    .build(),
            ))
            .priority(5)
            .report(
                Report::builder()
                    .bucket("qcs::cos:ap-guangzhou:uid/1250000000:src-1250000000")
                    .enabled(true)
                    .format("Report_CSV_V1")
                    .prefix("job-result")
                    .report_scope("FailedTasksOnly")
                    .build(),
            )
            .role_arn("qcs::cam::uin/100000000001:roleName/COS_Batch_QcsRole")
            .build();

        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.contains("<ObjectVersionId>ver-1</ObjectVersionId>"));
        assert!(xml.contains("<member>VersionId</member>"));
        assert!(xml.contains("<AccessControlDirective>Replaced</AccessControlDirective>"));
        assert!(xml.contains("<CannedAccessControlList>private</CannedAccessControlList>"));
        assert!(xml.contains("<COSGrant>"));
        assert!(xml.contains("<Permission>FULL_CONTROL</Permission>"));
        assert!(xml.contains("<PrefixReplace>true</PrefixReplace>"));
        assert!(xml.contains("<ResourcesPrefix>pic/</ResourcesPrefix>"));
        assert!(xml.contains("<TargetKeyPrefix>archive/</TargetKeyPrefix>"));
        assert!(xml.contains("<MetadataDirective>Replaced</MetadataDirective>"));
        assert!(xml.contains("<ContentType>image/jpeg</ContentType>"));
        assert!(xml.contains("<SSEAlgorithm>AES256</SSEAlgorithm>"));
        assert!(xml.contains("<Key>x-cos-meta-source</Key>"));
        assert!(xml.contains("<Value>batch</Value>"));
        assert!(xml.contains("<TaggingDirective>Replaced</TaggingDirective>"));
        assert!(xml.contains("<StorageClass>STANDARD_IA</StorageClass>"));
        assert!(xml.contains("<ReportScope>FailedTasksOnly</ReportScope>"));
        Ok(())
    }

    /// DescribeJob：解析嵌套 Manifest / Operation / FailureReasons（创建任务后查询详情的主路径）。
    #[test]
    fn test_describe_job_nested_manifest_operation_xml() -> CosResult<()> {
        let xml = concat!(
            "<DescribeJobResult><Job>",
            "<ConfirmationRequired>true</ConfirmationRequired>",
            "<CreationTime>2024-01-02T03:04:05Z</CreationTime>",
            "<Description>nested-job</Description>",
            "<JobId>job-nested-1</JobId>",
            "<Priority>8</Priority>",
            "<Status>Failed</Status>",
            "<StatusUpdateReason>ManifestInvalid</StatusUpdateReason>",
            "<RoleArn>qcs::cam::uin/100000000001:roleName/COS_Batch_QcsRole</RoleArn>",
            "<Manifest>",
            "<Location>",
            "<ETag>etag-nested</ETag>",
            "<ObjectArn>qcs::cos:ap-guangzhou:uid/1250000000:src-1250000000/m.csv</ObjectArn>",
            "<ObjectVersionId>v2</ObjectVersionId>",
            "</Location>",
            "<Spec>",
            "<Format>COSBatchOperations_CSV_V1</Format>",
            "<Fields><member>Bucket</member><member>Key</member></Fields>",
            "</Spec>",
            "</Manifest>",
            "<Operation>",
            "<COSPutObjectCopy>",
            "<TargetResource>qcs::cos:ap-guangzhou:uid/1250000000:dest-1250000000</TargetResource>",
            "<StorageClass>STANDARD</StorageClass>",
            "<AccessControlDirective>Copy</AccessControlDirective>",
            "</COSPutObjectCopy>",
            "</Operation>",
            "<Report>",
            "<Bucket>qcs::cos:ap-guangzhou:uid/1250000000:src-1250000000</Bucket>",
            "<Enabled>true</Enabled>",
            "<Format>Report_CSV_V1</Format>",
            "<Prefix>out</Prefix>",
            "<ReportScope>AllTasks</ReportScope>",
            "</Report>",
            "<ProgressSummary>",
            "<NumberOfTasksFailed>1</NumberOfTasksFailed>",
            "<NumberOfTasksSucceeded>0</NumberOfTasksSucceeded>",
            "<TotalNumberOfTasks>1</TotalNumberOfTasks>",
            "</ProgressSummary>",
            "<FailureReasons>",
            "<JobFailure>",
            "<FailureCode>PermanentFailure</FailureCode>",
            "<FailureReason>AccessDenied</FailureReason>",
            "</JobFailure>",
            "</FailureReasons>",
            "</Job></DescribeJobResult>",
        );

        let result: DescribeJobResult = quick_xml::de::from_str(xml)?;
        let job = result.job.expect("job");
        assert_eq!(job.job_id, "job-nested-1");
        assert_eq!(job.confirmation_required, Some(true));
        assert_eq!(job.description.as_deref(), Some("nested-job"));
        assert_eq!(job.status.as_deref(), Some("Failed"));

        let manifest = job.manifest.expect("manifest");
        assert_eq!(manifest.location.etag, "etag-nested");
        assert_eq!(manifest.location.object_version_id.as_deref(), Some("v2"));
        assert_eq!(manifest.spec.format, "COSBatchOperations_CSV_V1");
        assert_eq!(
            manifest.spec.fields.as_ref().unwrap().member,
            vec!["Bucket".to_string(), "Key".to_string()]
        );

        let op = job.operation.expect("operation");
        let copy = op.put_object_copy.expect("put_object_copy");
        assert!(copy.target_resource.contains("dest-1250000000"));
        assert_eq!(copy.storage_class.as_deref(), Some("STANDARD"));
        assert_eq!(copy.access_control_directive.as_deref(), Some("Copy"));
        assert!(op.delete_object.is_none());

        let report = job.report.expect("report");
        assert!(report.enabled);
        assert_eq!(report.prefix.as_deref(), Some("out"));

        let failures = job.failure_reasons.expect("failure_reasons");
        assert_eq!(failures.job_failures.len(), 1);
        assert_eq!(failures.job_failures[0].failure_code, "PermanentFailure");
        assert_eq!(failures.job_failures[0].failure_reason, "AccessDenied");
        Ok(())
    }
}
