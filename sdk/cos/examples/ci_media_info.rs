//! 同步获取媒体信息（CI `ci-process=videoinfo`）。
//!
//! 运行前设置：
//! - `TENCENT_SECRET_ID`
//! - `TENCENT_SECRET_KEY`
//! - `TENCENT_COS_BUCKET`
//! - `TENCENT_COS_OBJECT`（桶内已有音视频对象键）
//!
//! ```bash
//! cargo run -p tencent-cloud-cos --example ci_media_info
//! ```

use anyhow::{Context, Result};
use tencent_cloud_common::Credential;
use tencent_cloud_cos::{BaseUrl, CosClient, Region};

#[tokio::main]
async fn main() -> Result<()> {
    let credential = Credential::builder()
        .secret_id(std::env::var("TENCENT_SECRET_ID").context("TENCENT_SECRET_ID")?)
        .secret_key(std::env::var("TENCENT_SECRET_KEY").context("TENCENT_SECRET_KEY")?)
        .build();

    let bucket = std::env::var("TENCENT_COS_BUCKET").context("TENCENT_COS_BUCKET")?;
    let object = std::env::var("TENCENT_COS_OBJECT").context("TENCENT_COS_OBJECT")?;

    let client = CosClient::builder()
        .credential(credential)
        .base_url(BaseUrl::from_bucket_info(bucket, Region::Shanghai, true)?)
        .build()?;

    let resp = client.ci().describe_media_info(&object).await?;
    let info = resp
        .data
        .media_info
        .as_ref()
        .context("MediaInfo missing in response")?;

    if let Some(format) = info.format.as_ref() {
        println!(
            "format={} duration={:?} size={:?}",
            format.format_name.as_deref().unwrap_or("-"),
            format.duration,
            format.size
        );
    } else {
        println!("MediaInfo received, Format empty");
    }

    Ok(())
}
