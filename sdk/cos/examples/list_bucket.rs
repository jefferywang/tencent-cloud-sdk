use anyhow::Result;
use tencent_cloud_common::Credential;
use tencent_cloud_cos::{BaseUrl, CosClient, service::ServiceGetOptions};

/// 获取账号下的存储桶列表
#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let secret_id = std::env::var("TENCENT_SECRET_ID").expect("TENCENT_SECRET_ID not set");
    let secret_key = std::env::var("TENCENT_SECRET_KEY").expect("TENCENT_SECRET_KEY not set");

    let credential = Credential::builder()
        .secret_id(secret_id)
        .secret_key(secret_key)
        .build();
    let base_url = BaseUrl::service_only(true);
    let client = CosClient::builder()
        .credential(credential)
        .base_url(base_url)
        .build()?;

    // 列出所有存储桶
    let page_count = 2;
    let mut marker: Option<String> = None;
    loop {
        let opts = ServiceGetOptions::builder()
            .max_keys(page_count)
            .maybe_marker(marker.clone())
            .build();
        let result = client.service().get(Some(opts)).await?;
        for bucket in result.data.buckets.bucket {
            println!("Bucket: {:?}", bucket.name);
        }
        if result.data.is_truncated {
            marker = Some(result.data.next_marker);
        } else {
            break;
        }
    }

    Ok(())
}
