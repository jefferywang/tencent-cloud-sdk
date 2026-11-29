use anyhow::Result;
use tencent_cloud_common::{Credential, Region};
use tencent_cloud_sms::{Client, SendSmsRequest};

/// 发送短信示例。
///
/// 运行前需要在环境变量中配置：
/// - `TENCENTCLOUD_SECRET_ID`
/// - `TENCENTCLOUD_SECRET_KEY`
///
/// 同时把示例中的 SmsSdkAppId / 模板 ID / 签名 / 手机号 替换为你自己的值。
///
/// 启动：
/// ```bash
/// TENCENTCLOUD_SECRET_ID=AKIDxxx \
/// TENCENTCLOUD_SECRET_KEY=xxx \
///   cargo run -p tencent-cloud-sms --example send_sms
/// ```
#[tokio::main]
async fn main() -> Result<()> {
    let credential = Credential::builder()
        .secret_id(std::env::var("TENCENTCLOUD_SECRET_ID")?)
        .secret_key(std::env::var("TENCENTCLOUD_SECRET_KEY")?)
        .build();

    // SMS 资源不区分地域，Region 在创建客户端时一并传入，
    // 既决定连接哪个服务节点（endpoint 域名），也作为每次 API 请求的 Region 参数自动注入。
    let client = Client::new(credential, Region::Guangzhou)?;

    // 构造请求：发送验证码短信
    let request = SendSmsRequest::builder()
        // 一次最多 200 个号码，且要求全部为境内或全部为境外
        .phone_number_set(vec!["+86xxxxxxxxxxx".to_string()])
        // 短信控制台「应用管理」中的 SdkAppId
        .sms_sdk_app_id("1400006666")
        // 模板 ID，须为已审核通过的模板
        .template_id("1110")
        // 签名内容（不是签名 ID），须为已审核通过的签名；
        // 国内短信必填，国际短信非必填
        .sign_name("腾讯云")
        // 模板变量，个数与模板占位符一致
        .template_param_set(vec!["4370".to_string()])
        // 业务侧自定义 session，server 会原样返回
        .session_context("user_id_12345")
        .build();

    match client.send_sms(request).await {
        Ok(resp) => {
            // 注意：HTTP 200 不代表每个号码都发送成功，需逐个检查 SendStatus.code
            for status in &resp.send_status_set {
                if status.code == "Ok" {
                    println!(
                        "✅ 发送成功: {} fee={} serial_no={}",
                        status.phone_number, status.fee, status.serial_no
                    );
                } else {
                    eprintln!(
                        "❌ 发送失败: {} code={} message={}",
                        status.phone_number, status.code, status.message
                    );
                }
            }

            // 也可以把整个响应打成 JSON 看完整内容
            let json = serde_json::to_string_pretty(&resp)?;
            println!("\n完整响应:\n{json}");
        }
        Err(err) => {
            // 网络错误、签名错误、参数错误等顶层错误
            eprintln!("调用失败: {err:?}");
        }
    }

    Ok(())
}
