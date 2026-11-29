use anyhow::Result;
use tencent_cloud_cam::{Policy, Statement};
use tencent_cloud_common::{Credential, Region};
use tencent_cloud_sts::{Client, GetFederationTokenRequest};

#[tokio::main]
async fn main() -> Result<()> {
    let credential = Credential::builder()
        .secret_id(std::env::var("TENCENTCLOUD_SECRET_ID")?)
        .secret_key(std::env::var("TENCENTCLOUD_SECRET_KEY")?)
        .build();
    let client = Client::new(credential, Region::Beijing)?;

    let statement = Statement::builder()
        .effect(tencent_cloud_cam::Effect::Allow)
        .action(vec!["name/cos:PutObject", "name/cos:DeleteObject"])
        .resource("*")
        .build();
    let policy = Policy::builder().statement(vec![statement]).build();

    let request = GetFederationTokenRequest::builder()
        .name("readOnly")
        .policy(policy)
        .build();
    let res = client.get_federation_token(request).await;
    if let Ok(res) = res {
        let res_json = serde_json::to_string(&res)?;
        println!("res_json: {}", res_json);
    } else {
        println!("err: {:?}", res);
    }

    Ok(())
}
