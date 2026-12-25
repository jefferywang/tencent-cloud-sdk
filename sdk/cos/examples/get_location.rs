//! 获取存储桶所在的地域。
//!
//! 运行前设置：
//! - `TENCENTCLOUD_SECRET_ID`
//! - `TENCENTCLOUD_SECRET_KEY`
//! - `TENCENTCLOUD_COS_BUCKET`
//!
//! ```bash
//! cargo run -p tencent-cloud-cos --example get_location
//! ```

use anyhow::{Context, Result};
use tencent_cloud_cos::{BaseUrl, CosClient, Credential, Region};

#[tokio::main]
async fn main() -> Result<()> {
    let credential = Credential::builder()
        .secret_id(std::env::var("TENCENTCLOUD_SECRET_ID").context("TENCENTCLOUD_SECRET_ID")?)
        .secret_key(std::env::var("TENCENTCLOUD_SECRET_KEY").context("TENCENTCLOUD_SECRET_KEY")?)
        .build();

    let bucket = std::env::var("TENCENTCLOUD_COS_BUCKET").context("TENCENTCLOUD_COS_BUCKET")?;
    let client = CosClient::builder()
        .credential(credential)
        .base_url(BaseUrl::from_bucket_info(bucket, Region::Shanghai, true)?)
        .build()?;

    let resp = client.bucket().get_location().await?;
    println!("location: {}", resp.data.location);
    Ok(())
}
