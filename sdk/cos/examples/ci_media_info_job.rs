//! 提交 MediaInfo 异步任务并类型化查询进度。
//!
//! 运行前设置：
//! - `TENCENTCLOUD_SECRET_ID`
//! - `TENCENTCLOUD_SECRET_KEY`
//! - `TENCENTCLOUD_COS_BUCKET`
//! - `TENCENTCLOUD_COS_OBJECT`（桶内已有音视频对象键）
//!
//! ```bash
//! cargo run -p tencent-cloud-cos --example ci_media_info_job
//! ```

use anyhow::{Context, Result, bail};
use std::time::Duration;
use tencent_cloud_cos::ci::CreateMediaInfoJobRequest;
use tencent_cloud_cos::{BaseUrl, CosClient, Credential, Region};

#[tokio::main]
async fn main() -> Result<()> {
    let credential = Credential::builder()
        .secret_id(std::env::var("TENCENTCLOUD_SECRET_ID").context("TENCENTCLOUD_SECRET_ID")?)
        .secret_key(std::env::var("TENCENTCLOUD_SECRET_KEY").context("TENCENTCLOUD_SECRET_KEY")?)
        .build();

    let bucket = std::env::var("TENCENTCLOUD_COS_BUCKET").context("TENCENTCLOUD_COS_BUCKET")?;
    let object = std::env::var("TENCENTCLOUD_COS_OBJECT").context("TENCENTCLOUD_COS_OBJECT")?;

    let client = CosClient::builder()
        .credential(credential)
        .base_url(BaseUrl::from_bucket_info(bucket, Region::Shanghai, true)?)
        .build()?;

    let ci = client.ci();
    let created = ci
        .create_media_info_job(CreateMediaInfoJobRequest::for_object(&object))
        .await?;
    let job_id = created
        .data
        .jobs_detail
        .first()
        .and_then(|j| j.job_id.clone())
        .context("JobsDetail.JobId missing")?;
    println!("created MediaInfo job: {job_id}");

    for _ in 0..30 {
        let resp = ci.describe_media_info_job(&job_id).await?;
        let detail = resp
            .data
            .jobs_detail
            .first()
            .context("JobsDetail missing in describe response")?;
        let state = detail.state.as_deref().unwrap_or("-");
        println!("state={state}");

        match state {
            "Success" => {
                if let Some(format) = detail
                    .operation
                    .as_ref()
                    .and_then(|op| op.media_info.as_ref())
                    .and_then(|info| info.format.as_ref())
                {
                    println!(
                        "format={} duration={:?} size={:?}",
                        format.format_name.as_deref().unwrap_or("-"),
                        format.duration,
                        format.size
                    );
                }
                return Ok(());
            }
            "Failed" | "Cancel" => {
                bail!(
                    "job ended: state={state} code={:?} message={:?}",
                    detail.code,
                    detail.message
                );
            }
            _ => {
                tokio::time::sleep(Duration::from_secs(2)).await;
            }
        }
    }

    bail!("job {job_id} still running after polling")
}
