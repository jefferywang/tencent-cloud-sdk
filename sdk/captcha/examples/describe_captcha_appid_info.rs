use anyhow::Result;
use tencent_cloud_captcha::{Client, DescribeCaptchaAppIdInfoRequest};
use tencent_cloud_common::Credential;

#[tokio::main]
async fn main() -> Result<()> {
    let credential = Credential::builder()
        .secret_id(std::env::var("TENCENTCLOUD_SECRET_ID")?)
        .secret_key(std::env::var("TENCENTCLOUD_SECRET_KEY")?)
        .build();
    let client = Client::new(credential)?;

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
