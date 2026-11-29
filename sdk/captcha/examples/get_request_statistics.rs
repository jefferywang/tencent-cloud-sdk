use anyhow::Result;
use tencent_cloud_captcha::{Client, GetRequestStatisticsRequest};
use tencent_cloud_common::Credential;

/// 查询单个 CaptchaAppID 验证统计数据示例。
#[tokio::main]
async fn main() -> Result<()> {
    let credential = Credential::builder()
        .secret_id(std::env::var("TENCENTCLOUD_SECRET_ID")?)
        .secret_key(std::env::var("TENCENTCLOUD_SECRET_KEY")?)
        .build();
    let client = Client::new(credential)?;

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
