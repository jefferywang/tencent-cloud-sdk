use anyhow::Result;
use tencent_cloud_common::{Credential, Region};
use tencent_cloud_cvm::{Client, DescribeInstancesRequest};

#[tokio::main]
async fn main() -> Result<()> {
    let secret_id =
        std::env::var("TENCENTCLOUD_SECRET_ID").expect("TENCENTCLOUD_SECRET_ID is required");
    let secret_key =
        std::env::var("TENCENTCLOUD_SECRET_KEY").expect("TENCENTCLOUD_SECRET_KEY is required");

    let credential = Credential::builder()
        .secret_id(secret_id)
        .secret_key(secret_key)
        .build();

    let client = Client::new(credential, Region::Beijing)?;
    let resp = client
        .describe_instances(DescribeInstancesRequest::builder().limit(20u64).build())
        .await?;

    println!("RequestId: {}", resp.request_id);
    println!("TotalCount: {}", resp.total_count);
    for ins in &resp.instance_set {
        println!(
            "  {:?} ({:?}) state={:?}",
            ins.instance_name, ins.instance_id, ins.instance_state
        );
    }
    Ok(())
}
