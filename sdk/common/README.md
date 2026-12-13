# tencent-cloud-common

腾讯云 Rust SDK 公共基础库：凭证、TC3 签名、HTTP 客户端、地域、错误类型等，供各产品 crate（SMS、STS、Captcha 等）复用。

## 安装

本仓库为 workspace 路径依赖时：

```toml
[dependencies]
tencent-cloud-common = { path = "sdk/common" }
```

发布到 crates.io 后改为版本号即可。多数产品 crate 已再导出或直接依赖本库，业务侧通常只需声明对应产品 crate。

### Feature Flags

| Feature | 默认 | 说明 |
|---------|------|------|
| `rustls` | 是 | 使用 `rustls` 作为 TLS 后端 |
| `native-tls` | 否 | 使用系统原生 TLS 后端（需配合 `default-features = false`） |
| `tracing` | 否 | 在 Cloud API 请求发送链路输出脱敏后的 span / 事件；需自行初始化 subscriber |

## 主要类型

| 类型 | 说明 |
|------|------|
| `Credential` | SecretId / SecretKey / 可选临时 Token |
| `SdkClient` | 带 TC3 签名的异步 HTTP 客户端 |
| `ClientProfile` / `HttpProfile` | 超时、endpoint、协议等配置 |
| `Region` | 常用地域枚举 |
| `SdkRequest` | Action / Service / Version / Payload |
| `SdkResult` / `SdkError` | 统一结果与错误（含 `ApiError`、`HttpError` 等） |
| `BaseResponse` / `ApiResponse` | 云 API JSON 响应外壳 |

## 快速开始

```rust,no_run
use tencent_cloud_common::{Credential, Region, SdkClient};

# async fn example() -> tencent_cloud_common::SdkResult<()> {
let credential = Credential::builder()
    .secret_id("AKIDxxxxxxxx")
    .secret_key("xxxxxxxx")
    .build();

// 产品 crate 内部会基于 Credential 构造 SdkClient；
// 业务侧一般直接使用 tencent-cloud-sms / sts / captcha 等客户端。
let _region = Region::Guangzhou;
let _ = credential;
# Ok(())
# }
```

`Credential` 的 `secret_key` / `token` 使用 `secrecy::SecretString` 存放，读取明文请通过 `secret_key()` / `token()`，避免长期持有明文副本。

## 设计要点

- **TC3-HMAC-SHA256**：统一签名与请求发送链路。
- **可配置退避**：支持常量 / 指数退避（见 `backoff`）。
- **统一错误**：产品 crate 的 API 均返回 `SdkResult`，便于统一处理 `RequestId`。
- **可选 tracing**：启用 feature `tracing` 后，在 `SdkClient::execute_raw` 输出脱敏请求头与 JSON body 预览（`Authorization` / `X-TC-Token` 会脱敏）。

## 相关文档

- 云 API 签名：https://cloud.tencent.com/document/api/213/30654
- API 文档：https://docs.rs/tencent-cloud-common
