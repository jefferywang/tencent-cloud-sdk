//! 存量触发（Inventory Trigger）API

use http::Method;

use super::super::CiService;
use super::*;
use crate::{CosRequest, CosResponse, CosResult, RequestParts, Validate, ensure_non_empty_str};

impl<'a> CiService<'a> {
    // -----------------------------------------------------------------------
    // 存量触发任务
    // -----------------------------------------------------------------------

    /// 创建存量触发任务（独立节点 `Type=Job` 或工作流 `Type=Workflow`）
    ///
    /// 官方文档：
    /// - 独立节点：
    ///   - COS：<https://cloud.tencent.com/document/product/436/113271>
    ///   - CI：<https://cloud.tencent.com/document/product/460/80155>
    /// - 工作流：
    ///   - COS：<https://cloud.tencent.com/document/product/436/113272>
    ///   - CI：<https://cloud.tencent.com/document/product/460/76887>
    pub async fn create_inventory_trigger_job(
        &self,
        req: CreateInventoryTriggerJobRequest,
    ) -> CosResult<CosResponse<CreateInventoryTriggerJobResult>> {
        req.validate()?;

        let url = self.client.make_ci_url("inventorytriggerjob")?;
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

    /// 取消存量触发任务
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/113273>
    /// - CI：<https://cloud.tencent.com/document/product/460/76892>
    pub async fn cancel_inventory_trigger_job(
        &self,
        job_id: impl Into<String>,
    ) -> CosResult<CosResponse<()>> {
        let job_id = job_id.into();
        ensure_non_empty_str(&job_id, "job_id")?;

        let url = self
            .client
            .make_ci_url(&format!("inventorytriggerjob/{job_id}"))?;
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

    /// 查询存量触发任务
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/113274>
    /// - CI：<https://cloud.tencent.com/document/product/460/76893>
    pub async fn describe_inventory_trigger_job(
        &self,
        job_id: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeInventoryTriggerJobResult>> {
        let job_id = job_id.into();
        ensure_non_empty_str(&job_id, "job_id")?;

        let url = self
            .client
            .make_ci_url(&format!("inventorytriggerjob/{job_id}"))?;
        let request = self.client.simple_request(url, Method::GET);
        self.client.execute(request).await
    }

    /// 批量拉取存量触发任务
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/113275>
    /// - CI：<https://cloud.tencent.com/document/product/460/76894>
    pub async fn describe_inventory_trigger_jobs(
        &self,
        opt: Option<DescribeInventoryTriggerJobsOptions>,
    ) -> CosResult<CosResponse<DescribeInventoryTriggerJobsResult>> {
        if let Some(opt) = opt.as_ref() {
            opt.validate()?;
        }

        let url = self.client.make_ci_url("inventorytriggerjob")?;
        let parts = RequestParts::from_options(opt.as_ref())?;
        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(parts.headers)
            .query(parts.query)
            .build();
        self.client.execute(request).await
    }
}
