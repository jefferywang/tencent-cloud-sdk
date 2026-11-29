use anyhow::Result;
use tencent_cloud_common::{Credential, Region};
use tencent_cloud_kms::{Client, GenerateRandomRequest};

/// 生成随机数示例。
///
/// 运行前需要在环境变量中配置：
/// - `TENCENTCLOUD_SECRET_ID`
/// - `TENCENTCLOUD_SECRET_KEY`
///
/// 启动：
/// ```bash
/// TENCENTCLOUD_SECRET_ID=AKIDxxx \
/// TENCENTCLOUD_SECRET_KEY=xxx \
///   cargo run -p tencent-cloud-kms --example generate_random
/// ```
#[tokio::main]
async fn main() -> Result<()> {
    let credential = Credential::builder()
        .secret_id(std::env::var("TENCENTCLOUD_SECRET_ID")?)
        .secret_key(std::env::var("TENCENTCLOUD_SECRET_KEY")?)
        .build();
    let client = Client::new(credential, Region::Guangzhou)?;

    let request = GenerateRandomRequest::builder().number_of_bytes(16).build();
    let res = client.generate_random(request).await;
    if let Ok(res) = res {
        let res_json = serde_json::to_string(&res)?;
        println!("res_json: {res_json}");
    } else {
        println!("err: {res:?}");
    }

    Ok(())
}
