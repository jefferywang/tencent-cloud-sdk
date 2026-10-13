use anyhow::Result;
use tencent_cloud_common::Credential;
use tencent_cloud_cos::{BaseUrl, CosClient, Region};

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
    let base_url = BaseUrl::from_bucket_info("debug-10000", Region::Chengdu, true);
    let client = CosClient::builder()
        .credential(credential.clone())
        .base_url(base_url)
        .build()?;

    // 判断存储桶是否存在
    let result = client.bucket().is_exist().await?;
    assert!(!result);
    Ok(())
}
