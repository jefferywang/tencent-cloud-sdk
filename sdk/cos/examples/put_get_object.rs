//! 上传并下载对象。
//!
//! 运行前设置：
//! - `TENCENT_SECRET_ID`
//! - `TENCENT_SECRET_KEY`
//! - `TENCENT_COS_BUCKET`（如 `examplebucket-1250000000`）
//!
//! ```bash
//! cargo run -p tencent-cloud-cos --example put_get_object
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
    let client = CosClient::builder()
        .credential(credential)
        .base_url(BaseUrl::from_bucket_info(bucket, Region::Shanghai, true)?)
        .build()?;

    let key = "examples/hello.txt";
    let body = b"hello cos";

    client.object().put(key, body.as_slice(), None).await?;
    println!("put ok: {key}");

    let resp = client.object().get(key, None).await?;
    let bytes = resp.bytes().await?;
    println!(
        "get ok: {} bytes, body={:?}",
        bytes.len(),
        String::from_utf8_lossy(&bytes)
    );

    Ok(())
}
