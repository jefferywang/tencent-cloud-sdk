//! 流式调用 AI 对话接口，智能生成检索分析语句
//!
//! 运行前设置：
//! - `TENCENTCLOUD_SECRET_ID`
//! - `TENCENTCLOUD_SECRET_KEY`
//! - `CLS_TOPIC_ID`：广州地域的日志主题 ID
//!
//! ```bash
//! cargo run -p tencent-cloud-cls --example chat_completions_stream
//! ```
use std::io::Write;

use anyhow::Result;
use tencent_cloud_cls::{
    ChatCompletionsRequest, ClsClient, Credential, Message, MetadataItem, Region,
};

#[tokio::main]
async fn main() -> Result<()> {
    let secret_id =
        std::env::var("TENCENTCLOUD_SECRET_ID").expect("TENCENTCLOUD_SECRET_ID is required");
    let secret_key =
        std::env::var("TENCENTCLOUD_SECRET_KEY").expect("TENCENTCLOUD_SECRET_KEY is required");
    let topic_id = std::env::var("CLS_TOPIC_ID").expect("CLS_TOPIC_ID is required");

    let credential = Credential::builder()
        .secret_id(secret_id)
        .secret_key(secret_key)
        .build();
    // VPC 内网环境请改用 `ClsClient::builder()`，并设置 `.ai_endpoint(AI_INTERNAL_ENDPOINT)`。
    let client = ClsClient::new(credential, Region::Guangzhou)?;

    let request = ChatCompletionsRequest::builder()
        .model("text2sql")
        .messages(vec![
            Message::builder()
                .role("user")
                .content("状态码200, 统计日志条数")
                .build(),
        ])
        .metadata(vec![
            MetadataItem::builder()
                .key("topic_id")
                .value(topic_id)
                .build(),
            MetadataItem::builder()
                .key("topic_region")
                .value("ap-guangzhou")
                .build(),
        ])
        .build();

    let mut stream = client.chat_completions_stream(request).await?;
    println!("RequestId: {:?}", stream.request_id());
    while let Some(chunk) = stream.next_event().await? {
        for choice in &chunk.choices {
            if let Some(text) = choice
                .delta
                .as_ref()
                .and_then(|delta| delta.content.as_deref())
            {
                print!("{text}");
                std::io::stdout().flush()?;
            }
            if let Some(reason) = &choice.finish_reason {
                println!("\nFinishReason: {reason}, usage={:?}", chunk.usage);
            }
        }
    }
    Ok(())
}
