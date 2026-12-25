//! 查询安全验证码应用APPID信息
//!
//! 运行前设置：
//! - `TENCENTCLOUD_SECRET_ID`
//! - `TENCENTCLOUD_SECRET_KEY`
//!
//! ```bash
//! RUST_LOG=tencent_cloud_common=debug cargo run -p tencent-cloud-captcha --example describe_captcha_appid_info --features tracing
//! ```
use anyhow::Result;
use tencent_cloud_captcha::{CaptchaClient, Credential, DescribeCaptchaAppIdInfoRequest};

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

    let request = DescribeCaptchaAppIdInfoRequest::builder()
        .captcha_app_id(196783454)
        .build();
    let res = client.describe_captcha_appid_info(request).await;
    if let Ok(res) = res {
        let res_json = serde_json::to_string(&res)?;
        println!("res_json: {}", res_json);
    } else {
        println!("err: {:?}", res);
    }

    Ok(())
}
