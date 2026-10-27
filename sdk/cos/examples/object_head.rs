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
    let bucket_name = std::env::var("TENCENT_COS_BUCKET").expect("TENCENT_COS_BUCKET not set");
    let base_url = BaseUrl::from_bucket_info(bucket_name, Region::Shanghai, true);
    let client = CosClient::builder()
        .credential(credential.clone())
        .base_url(base_url)
        .build()?;

    // 判断文件是否存在
    let file = "not_exist.jpeg";
    let result = client.object().is_exist(file, None).await?;
    println!("{file}: {:?}", result);
    assert!(!result);

    let file = "example/ferris.png";
    let result = client.object().is_exist(file, None).await?;
    println!("{file}: {:?}", result);
    assert!(result);

    let result = client.object().head(file, None).await?;
    println!("{file}: {:?}", result);
    Ok(())
}
