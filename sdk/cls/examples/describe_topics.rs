//! 查询日志主题列表
//!
//! 运行前设置：
//! - `TENCENTCLOUD_SECRET_ID`
//! - `TENCENTCLOUD_SECRET_KEY`
//!
//! ```bash
//! cargo run -p tencent-cloud-cls --example describe_topics
//! ```
use anyhow::Result;
use tencent_cloud_cls::{ClsClient, Credential, DescribeTopicsRequest, Region};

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

    let client = ClsClient::new(credential, Region::Guangzhou)?;
    let resp = client
        .describe_topics(DescribeTopicsRequest::builder().limit(20u64).build())
        .await?;

    println!("RequestId: {}", resp.request_id());
    println!("TotalCount: {:?}", resp.total_count);
    for topic in &resp.topics {
        println!(
            "  {:?} ({:?}) logset={:?} status={:?}",
            topic.topic_name, topic.topic_id, topic.logset_id, topic.status
        );
    }
    Ok(())
}
