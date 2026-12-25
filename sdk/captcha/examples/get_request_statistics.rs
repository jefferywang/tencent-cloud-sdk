//! 查询单个CaptchaAppID验证数据
//!
//! 运行前设置：
//! - `TENCENTCLOUD_SECRET_ID`
//! - `TENCENTCLOUD_SECRET_KEY`
//!
//! ```bash
//! RUST_LOG=tencent_cloud_common=debug cargo run -p tencent-cloud-captcha --example get_request_statistics --features tracing
//! ```
use anyhow::Result;
use tencent_cloud_captcha::{CaptchaClient, Credential, GetRequestStatisticsRequest};

/// 查询单个 CaptchaAppID 验证统计数据示例。
#[tokio::main]
async fn main() -> Result<()> {
    let _ = tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .with_writer(std::io::stderr)
        .try_init();

    let credential = Credential::builder()
        .secret_id(std::env::var("TENCENTCLOUD_SECRET_ID")?)
        .secret_key(std::env::var("TENCENTCLOUD_SECRET_KEY")?)
        .build();
    let client = CaptchaClient::new(credential)?;

    // 查询粒度："1"=分钟，"2"=小时，"3"=天
    let request = GetRequestStatisticsRequest::builder()
        .captcha_app_id("196783454")
        .start_time_str("2024-01-01 00:00")
        .end_time_str("2024-01-31 23:59")
        .dimension("3")
        .build();

    match client.get_request_statistics(request).await {
        Ok(resp) => {
            let json = serde_json::to_string_pretty(&resp)?;
            println!("res_json: {json}");
        }
        Err(err) => {
            println!("err: {err:?}");
        }
    }

    Ok(())
}
