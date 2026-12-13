use anyhow::Result;
use tencent_cloud_common::Credential;
use tencent_cloud_teo::{Client, DescribeZonesRequest};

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

    let client = Client::new(credential)?;
    let resp = client
        .describe_zones(DescribeZonesRequest::builder().limit(20).build())
        .await?;

    println!("RequestId: {}", resp.request_id);
    println!("TotalCount: {:?}", resp.total_count);
    if let Some(zones) = &resp.zones {
        for zone in zones {
            println!(
                "  {:?} ({:?}) status={:?}",
                zone.zone_name, zone.zone_id, zone.status
            );
        }
    }
    Ok(())
}
