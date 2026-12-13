use anyhow::Result;
use tencent_cloud_common::{Credential, Region};
use tencent_cloud_lighthouse::{Client, DescribeInstancesRequest};

#[tokio::main]
async fn main() -> Result<()> {
    // 例：RUST_LOG=tencent_cloud_common=debug cargo run --example describe_instances --features tracing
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

    let client = Client::new(credential, Region::HongKong)?;
    let resp = client
        .describe_instances(DescribeInstancesRequest::builder().limit(20).build())
        .await?;

    println!("RequestId: {}", resp.request_id);
    println!("TotalCount: {:?}", resp.total_count);
    if let Some(instances) = &resp.instance_set {
        for ins in instances {
            println!(
                "  {:?} ({:?}) state={:?}",
                ins.instance_name, ins.instance_id, ins.instance_state
            );
        }
    }
    Ok(())
}
