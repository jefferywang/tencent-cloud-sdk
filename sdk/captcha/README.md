# tencent-cloud-captcha

腾讯云 [验证码 Captcha](https://cloud.tencent.com/document/product/1110) Rust SDK，覆盖控制台 v1.0 / v2.0 接口及服务端票据核查。

## 安装

```toml
[dependencies]
tencent-cloud-captcha = "0.1.1"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

本 crate 重新导出 `Credential`、`HttpClient`、`Region`、`SdkError` 等公共类型，与 `tencent-cloud-common` 中的定义是同一类型。只使用本产品时无需再单独依赖 common。同时使用多个产品时，可依赖 `tencent-cloud` 并启用 `captcha`。推荐使用 `CaptchaClient`；`Client` 是同一类型的原名称。

### Feature Flags

| Feature | 默认 | 说明 |
|---------|------|------|
| `rustls` | 是 | 使用 `rustls` 作为 TLS 后端 |
| `native-tls` | 否 | 使用系统原生 TLS 后端。与 `rustls` 互斥，启用时需配合 `default-features = false` |
| `tracing` | 否 | 透传 common：在请求发送链路输出脱敏后的 span / 事件；需自行初始化 subscriber |
| `reqwest` | 否 | 打开 `HttpClient::from_reqwest`，允许注入已有 `reqwest::Client` |

## 快速开始

```rust,no_run
use tencent_cloud_captcha::{CaptchaClient, Credential, DescribeCaptchaAppIdInfoRequest};

# async fn example() -> tencent_cloud_captcha::SdkResult<()> {
let credential = Credential::builder()
    .secret_id("AKIDxxxxxxxx")
    .secret_key("xxxxxxxx")
    .build();

let client = CaptchaClient::new(credential)?;
let req = DescribeCaptchaAppIdInfoRequest::builder()
    .captcha_app_id(196783454)
    .build();
let resp = client.describe_captcha_appid_info(req).await?;
println!("{resp:?}");
# Ok(())
# }
```

## 能力清单

### 控制台 v1.0（应用 / 数据）

| 能力 | 方法 |
|------|------|
| 应用信息 | `describe_captcha_appid_info` / `update_captcha_app_id_info` / `describe_captcha_user_all_app_id` |
| 数据查询 | `describe_captcha_data` / `describe_captcha_data_sum` |
| 小程序数据 | `describe_captcha_mini_data` / `describe_captcha_mini_data_sum` |
| 操作数据 | `describe_captcha_oper_data` / `describe_captcha_mini_oper_data` |
| 票据数据 | `describe_captcha_ticket_data` |

### 控制台 v2.0（验证统计）

| 能力 | 方法 |
|------|------|
| 请求统计 | `get_request_statistics` / `get_total_request_statistics` |
| 票据统计 | `get_ticket_statistics` / `get_total_ticket_statistics` |

### 服务端票据核查

| 能力 | 方法 |
|------|------|
| Web/APP | `describe_captcha_result` |
| Rce 融合 | `describe_captcha_rce_result` |
| 小程序插件 | `describe_captcha_mini_result` |

## 错误处理

返回 `SdkResult`。常见错误：

| 变体 | 场景 |
|------|------|
| `SdkError::ApiError` | 云 API `Error` 字段，或业务层错误。业务层 `code` 为 `Captcha.<CaptchaCode>`，可用 `parse_captcha_error_code` 还原数字码 |
| `SdkError::HttpStatus` | 非 2xx 且无法解析为云 API 错误 |
| `SdkError::JsonError` | JSON 编解码失败 |
| `SdkError::HttpError` | 网络 / 超时 / 连接错误 |
| `SdkError::Unknown` | 响应缺少业务数据 |
| `SdkError::MissingCredential` | 签名请求缺少凭证 |
| `SdkError::CredentialExpired` | 临时凭证已过期 |

创建客户端时，非法接入域名返回 `SdkError::InvalidEndpoint`。
可用 `SdkError::request_id()` 取出已知 `RequestId`，用于工单排查。

## 相关文档

- 产品文档：https://cloud.tencent.com/document/product/1110
- API 文档：https://docs.rs/tencent-cloud-captcha
