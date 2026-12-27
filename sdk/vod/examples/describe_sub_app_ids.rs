//! 查询应用列表
//!
//! 运行前设置：
//! - `TENCENTCLOUD_SECRET_ID`
//! - `TENCENTCLOUD_SECRET_KEY`
//!
//! ```bash
//! RUST_LOG=tencent_cloud_common=debug cargo run -p tencent-cloud-vod --example describe_sub_app_ids --features tracing
//! ```

use anyhow::Result;
use tencent_cloud_vod::{Credential, DescribeSubAppIdsRequest, VodClient};

#[tokio::main]
async fn main() -> Result<()> {
    // 例：RUST_LOG=tencent_cloud_common=debug cargo run -p tencent-cloud-vod --example describe_media_infos --features tracing
    let _ = tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .with_writer(std::io::stderr)
        .try_init();

    let secret_id =
        std::env::var("TENCENTCLOUD_SECRET_ID").expect("TENCENTCLOUD_SECRET_ID is required");
    let secret_key =
        std::env::var("TENCENTCLOUD_SECRET_KEY").expect("TENCENTCLOUD_SECRET_KEY is required");

    let credential = Credential::builder()
        .secret_id(secret_id)
        .secret_key(secret_key)
        .build();

    let client = VodClient::new(credential)?;
    let resp = client
        .describe_sub_app_ids(DescribeSubAppIdsRequest::builder().build())
        .await?;

    println!("RequestId: {}", resp.request_id());
    println!("AppIdCount: {}", resp.sub_app_id_info_set.len());
    for app in &resp.sub_app_id_info_set {
        println!(
            "  app_id={:?} app_name={:?} name={:?}",
            app.sub_app_id, app.sub_app_id_name, app.name
        );
    }
    Ok(())
}
