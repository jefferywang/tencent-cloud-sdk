use anyhow::Result;
use tencent_cloud_ssl::{Credential, DescribeCertificatesRequest, SslClient};

#[tokio::main]
async fn main() -> Result<()> {
    // 例：RUST_LOG=tencent_cloud_common=debug cargo run -p tencent-cloud-ssl --example describe_certificates --features tracing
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

    let client = SslClient::new(credential)?;
    let resp = client
        .describe_certificates(DescribeCertificatesRequest::builder().limit(20u64).build())
        .await?;

    println!("RequestId: {}", resp.request_id());
    println!("TotalCount: {:?}", resp.total_count);
    for cert in &resp.certificates {
        println!(
            "  {:?} domain={:?} status={:?} alias={:?}",
            cert.certificate_id, cert.domain, cert.status, cert.alias
        );
    }
    Ok(())
}
