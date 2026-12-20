# tencent-cloud-common

腾讯云 Rust SDK 公共基础库：凭证、TC3 签名、HTTP 客户端、地域、错误类型等，供各产品 crate（SMS、STS、Captcha 等）复用。

## 安装

本仓库为 workspace 路径依赖时：

```toml
[dependencies]
tencent-cloud-common = { path = "sdk/common" }
```

发布到 crates.io 后改为版本号即可。JSON 产品 crate 使用本库的 `Credential`、`CredentialHandle`、`Region`、`SdkError`、`SdkResponse`、`SdkResult`，业务侧需同时声明对应产品 crate 与 `tencent-cloud-common`。

### Feature Flags

| Feature      | 默认 | 说明                                                                       |
| ------------ | ---- | -------------------------------------------------------------------------- |
| `rustls`     | 是   | 使用 `rustls` 作为 TLS 后端                                                |
| `native-tls` | 否   | 使用系统原生 TLS 后端（需配合 `default-features = false`）                 |
| `tracing`    | 否   | 在 Cloud API 请求发送链路输出脱敏后的 span / 事件；需自行初始化 subscriber |

## 主要类型

| 类型                            | 说明                                                               |
| ------------------------------- | ------------------------------------------------------------------ |
| `Credential`                    | SecretId / SecretKey / 可选临时 Token；可用 `Credential::from_env` |
| `CredentialHandle`              | 可跨客户端共享并热更新的凭证句柄                                   |
| `load_default_credentials`      | 默认凭证链：环境变量 → 配置文件 → CVM 角色 → TKE OIDC              |
| `SdkClient`                     | 带 TC3 签名的异步 HTTP 客户端                                      |
| `ClientProfile` / `HttpProfile` | 超时、endpoint、协议等配置                                         |
| `Region`                        | 常用地域枚举                                                       |
| `SdkRequest`                    | Action / Service / Version / Payload                               |
| `SdkResult` / `SdkError`        | 统一结果与错误（含 `ApiError`、`HttpError` 等）                    |
| `BaseResponse` / `ApiResponse`  | 云 API JSON 响应外壳                                               |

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

## 默认凭证链

```rust,no_run
use tencent_cloud_common::{load_default_credentials, Credential};

# async fn example() -> tencent_cloud_common::SdkResult<()> {
// 显式读取 TENCENTCLOUD_SECRET_ID / TENCENTCLOUD_SECRET_KEY
let from_env = Credential::from_env()?;

// 或按默认链查找：环境变量、~/.tencentcloud/credentials、CVM 角色、TKE OIDC
let loaded = load_default_credentials().await?;
let _ = (from_env, loaded.handle);
# Ok(())
# }
```

CVM 角色与 TKE OIDC 返回的临时密钥会在到期前自动刷新到 `loaded.handle`。

## 凭证热更新

只创建一个客户端、密钥长期不变时，直接把 `Credential` 交给客户端即可。需要刷新临时密钥，或让多个客户端共用一套密钥时：

1. 用 `Credential` 创建第一个客户端。
2. 调用 `credential_handle()` 取出 `CredentialHandle`。
3. 其他客户端通过 builder 的 `credential_handle(...)` 或 `credential(...)` 注入同一句柄。
4. 任意一方 `set_credential` 后，共享方的后续请求都会使用新凭证。

`Clone` 客户端也会共享同一句柄。两次独立的 `Client::new(credential.clone(), ...)` 会各自创建新句柄，彼此不会同步。签名时只读取一次快照，因此热更新不会让进行中的请求混用新旧密钥。

```rust
use tencent_cloud_common::{Credential, SdkClient};

fn share_and_refresh() -> tencent_cloud_common::SdkResult<()> {
    let cvm = SdkClient::builder()
        .credential(Credential::new("AKIDold", "old-key"))
        .endpoint("cvm.tencentcloudapi.com")
        .client_name("SDK_RUST_DOC")
        .build()?;

    let handle = cvm.credential_handle().expect("signed client has a handle");
    let sms = SdkClient::builder()
        .credential_handle(handle)
        .endpoint("sms.tencentcloudapi.com")
        .client_name("SDK_RUST_DOC")
        .build()?;

    cvm.set_credential(
        Credential::builder()
            .secret_id("AKIDtmp")
            .secret_key("tmp-key")
            .token("tmp-token")
            .build(),
    )?;
    // `sms` 共享同一 handle，后续请求也会使用新凭证
    let _ = sms;
    Ok(())
}
```

## 设计要点

- **TC3-HMAC-SHA256**：统一签名与请求发送链路。
- **可配置退避**：支持常量 / 指数退避（见 `backoff`）。限流与 5xx 重试会优先采用响应头 `Retry-After`。
- **幂等重试**：`network_failure_max_retries` 只重试 payload 含非空 `ClientToken` 的请求，避免非幂等 POST 被重复提交。
- **ClientProfile 请求开关**：`unsigned_payload`、`unsafe_retry_on_connection_failure`、`disable_region_breaker`（默认关闭熔断）会进入签名与发送路径；`apigw_endpoint` 在签名后改写实际连接地址。
- **凭证热更新**：见上方「凭证热更新」。
- **统一错误**：产品 crate 的 API 均返回 `SdkResult`。`SdkError::request_id()` 可取出已知 `RequestId`，`SdkError::is_retryable()` 标识传输失败、429 / 5xx 与 `RequestLimitExceeded*`。
- **可选 tracing**：启用 feature `tracing` 后，在 `SdkClient::execute_raw` 输出脱敏请求头与 JSON body 预览（`Authorization` / `X-TC-Token` 会脱敏）。

## 相关文档

- 云 API 签名：https://cloud.tencent.com/document/api/213/30654
- API 文档：https://docs.rs/tencent-cloud-common
