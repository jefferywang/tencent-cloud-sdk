use anyhow::Result;
use tencent_cloud_common::Credential;
use tencent_cloud_cos::{BaseUrl, CosClient, Region, object::ObjectCopyOptions};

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

    let source = client
        .object()
        .get_object_url("example/ferris.png")
        .await?
        .to_string();
    let source = source.strip_prefix("https://").unwrap();

    // 简单复制
    let resp = client
        .object()
        .copy("example/ferris1.png", source, None)
        .await?;
    println!("Etag: {}", resp.data.etag);

    // 复制并修改元数据 + 存储类型
    let resp = client
        .object()
        .copy(
            "/example/ferris2.png",
            source,
            Some(
                ObjectCopyOptions::builder()
                    .metadata_directive("Replaced")
                    .content_type("image/png")
                    .storage_class("STANDARD_IA")
                    .build(),
            ),
        )
        .await?;
    println!("Etag: {}", resp.data.etag);

    Ok(())
}
