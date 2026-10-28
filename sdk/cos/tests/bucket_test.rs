use anyhow::Result;
use tencent_cloud_cos::{Region, service::ServiceGetOptions};

mod common;

/// 测试存储桶是否存在
#[tokio::test]
async fn bucket_exist() -> Result<()> {
    common::init_tracing();
    let mut client = common::get_client()?;
    client.set_bucket_url("not-exist-10000", Region::Chengdu, true);

    let result = client.bucket().is_exist().await?;
    assert!(!result);

    Ok(())
}

/// 列举所有存储桶
#[tokio::test]
async fn list_buckets() -> Result<()> {
    common::init_tracing();
    let client = common::get_client()?;

    let bucket_name = std::env::var("TENCENT_COS_BUCKET").expect("TENCENT_COS_BUCKET not set");

    // 列出所有存储桶
    let page_count = 2;
    let mut marker: Option<String> = None;
    let mut buckets = vec![];
    loop {
        let opts = ServiceGetOptions::builder()
            .max_keys(page_count)
            .maybe_marker(marker.clone())
            .build();
        let result = client.service().get(Some(opts)).await?;
        for bucket in result.data.buckets.bucket {
            buckets.push(bucket.name);
        }
        if result.data.is_truncated {
            marker = Some(result.data.next_marker);
        } else {
            break;
        }
    }

    assert!(buckets.contains(&bucket_name));

    Ok(())
}
