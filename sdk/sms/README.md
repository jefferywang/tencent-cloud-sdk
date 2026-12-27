# tencent-cloud-sms

腾讯云 [短信 SMS](https://cloud.tencent.com/document/product/382) Rust SDK，覆盖发送、模板 / 签名管理、回执拉取、统计、号码信息查询与转化率上报。

## 安装

```toml
[dependencies]
tencent-cloud-sms = "0.2.0"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

本 crate 重新导出 `Credential`、`HttpClient`、`Region`、`SdkError` 等公共类型，与 `tencent-cloud-common` 中的定义是同一类型。只使用本产品时无需再单独依赖 common。同时使用多个产品时，可依赖 `tencent-cloud` 并启用 `sms`。推荐使用 `SmsClient`；`Client` 是同一类型的原名称。

### Feature Flags

| Feature | 默认 | 说明 |
|---------|------|------|
| `rustls` | 是 | 使用 `rustls` 作为 TLS 后端 |
| `native-tls` | 否 | 使用系统原生 TLS 后端。与 `rustls` 互斥，启用时需配合 `default-features = false` |
| `tracing` | 否 | 透传 common：在请求发送链路输出脱敏后的 span / 事件；需自行初始化 subscriber |
| `reqwest` | 否 | 打开 `HttpClient::from_reqwest`，允许注入已有 `reqwest::Client` |

## Region 说明

短信资源本身不区分地域，但云 API 公共参数 `Region` 仍需提供。本 SDK 在创建 `SmsClient` 时绑定业务 region，并自动写入每次请求的 `X-TC-Region`：

- 默认 endpoint：`sms.tencentcloudapi.com`（就近解析）
- 锁定地域节点：使用 `SmsClient::new_with_region`
- 自定义域名：使用 `SmsClient::new_with_endpoint`
- 调用 API 时无需再传 region

## 快速开始

```rust,no_run
use tencent_cloud_sms::{SmsClient, Credential, Region, SendSmsRequest};

# async fn example() -> tencent_cloud_sms::SdkResult<()> {
let credential = Credential::builder()
    .secret_id("AKIDxxxxxxxx")
    .secret_key("xxxxxxxx")
    .build();

let client = SmsClient::new(credential, Region::Guangzhou)?;

let req = SendSmsRequest::builder()
    .phone_number_set(vec!["+8618501234444".to_string()])
    .sms_sdk_app_id("1400006666")
    .template_id("1110")
    .sign_name("腾讯云")
    .template_param_set(vec!["4370".to_string()])
    .build();

let resp = client.send_sms(req).await?;
for status in &resp.send_status_set {
    println!("{}: {} ({})", status.phone_number, status.code, status.message);
}
# Ok(())
# }
```

HTTP 成功不代表每个号码都发送成功：请遍历 `send_status_set`，确认 `code == "Ok"`。

## 能力清单

| 类别 | 能力 |
|------|------|
| 发送 | `send_sms` / `send_multi_global_sms` |
| 模板 | `add_sms_template` / `modify_sms_template` / `delete_sms_template` / `describe_sms_template_list` |
| 签名 | `add_sms_sign` / `modify_sms_sign` / `delete_sms_sign` / `describe_sms_sign_list` |
| 状态拉取 | `pull_sms_send_status`（及按号码）/ `pull_sms_reply_status`（及按号码） |
| 统计 | `send_status_statistics` / `callback_status_statistics` / `sms_packages_statistics` |
| 号码 | `describe_phone_number_info` |
| 转化率 | `report_conversion`（白名单） |

部分拉取类接口需联系短信侧开通。

## 错误处理

返回 `SdkResult`。常见错误：

| 变体 | 场景 |
|------|------|
| `SdkError::ApiError` | 云 API `Error` 字段，带 `RequestId` |
| `SdkError::HttpStatus` | 非 2xx 且无法解析为云 API 错误 |
| `SdkError::JsonError` | JSON 编解码失败 |
| `SdkError::HttpError` | 网络 / 超时 / 连接错误 |
| `SdkError::Unknown` | 响应缺少业务数据 |
| `SdkError::MissingCredential` | 签名请求缺少凭证 |
| `SdkError::CredentialExpired` | 临时凭证已过期 |

创建客户端时，非法接入域名返回 `SdkError::InvalidEndpoint`。
可用 `SdkError::request_id()` 取出已知 `RequestId`，用于工单排查。

## 相关文档

- 产品文档：https://cloud.tencent.com/document/product/382
- API 文档：https://docs.rs/tencent-cloud-sms
