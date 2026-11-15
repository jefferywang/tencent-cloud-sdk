//! 列出账号下的存储桶。
//!
//! 运行前设置：
//! - `TENCENT_SECRET_ID`
//! - `TENCENT_SECRET_KEY`
//!
//! ```bash
//! cargo run -p tencent-cloud-cos --example list_buckets
//! ```

use anyhow::{Context, Result};
use tencent_cloud_common::Credential;
use tencent_cloud_cos::service::ServiceGetOptions;
use tencent_cloud_cos::{BaseUrl, CosClient};

#[tokio::main]
async fn main() -> Result<()> {
    let credential = Credential::builder()
        .secret_id(std::env::var("TENCENT_SECRET_ID").context("TENCENT_SECRET_ID")?)
        .secret_key(std::env::var("TENCENT_SECRET_KEY").context("TENCENT_SECRET_KEY")?)
        .build();

    let client = CosClient::builder()
        .credential(credential)
        .base_url(BaseUrl::service_only(true))
        .build()?;

    let resp = client
        .service()
        .get(Some(
            ServiceGetOptions::builder().region("ap-shanghai").build(),
        ))
        .await?;

    for bucket in &resp.data.buckets.bucket {
        println!(
            "{}  region={}  create_time={}",
            bucket.name, bucket.location, bucket.creation_date
        );
    }

    Ok(())
}
