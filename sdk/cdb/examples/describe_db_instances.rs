//! 查询云数据库 MySQL 实例列表
//!
//! 运行前设置：
//! - `TENCENTCLOUD_SECRET_ID`
//! - `TENCENTCLOUD_SECRET_KEY`
//!
//! ```bash
//! cargo run -p tencent-cloud-cdb --example describe_db_instances
//! ```
use anyhow::Result;
use tencent_cloud_cdb::{CdbClient, Credential, DescribeDBInstancesRequest, Region};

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

    let client = CdbClient::new(credential, Region::Beijing)?;
    let resp = client
        .describe_db_instances(DescribeDBInstancesRequest::builder().limit(20u64).build())
        .await?;

    println!("RequestId: {}", resp.request_id());
    println!("TotalCount: {:?}", resp.total_count);
    for item in &resp.items {
        println!(
            "  {:?} ({:?}) version={:?} status={:?}",
            item.instance_name, item.instance_id, item.engine_version, item.status
        );
    }
    Ok(())
}
