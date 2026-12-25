use anyhow::Result;
use tencent_cloud_dnspod::{Credential, DescribeDomainListRequest, DnspodClient};

#[tokio::main]
async fn main() -> Result<()> {
    // 例：RUST_LOG=tencent_cloud_common=debug cargo run -p tencent-cloud-dnspod --example describe_domain_list --features tracing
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

    let client = DnspodClient::new(credential)?;
    let resp = client
        .describe_domain_list(DescribeDomainListRequest::builder().limit(20u64).build())
        .await?;

    println!("RequestId: {}", resp.request_id());
    println!("DomainCount: {}", resp.domain_list.len());
    for domain in &resp.domain_list {
        println!(
            "  {:?} ({:?}) status={:?} grade={:?}",
            domain.name, domain.domain_id, domain.status, domain.grade
        );
    }
    Ok(())
}
