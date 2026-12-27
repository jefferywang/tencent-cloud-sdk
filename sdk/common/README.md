# tencent-cloud-common

腾讯云 Rust SDK 公共基础库：凭证、TC3 签名、HTTP 客户端、地域、错误类型等，供各产品 crate（SMS、STS、Captcha 等）复用。

## 安装

```toml
[dependencies]
tencent-cloud-common = "0.1.1"
```

JSON 产品 crate 与门面 `tencent-cloud` 使用并重新导出本库的 `Credential`、`CredentialHandle`、`HttpClient`、`Region`、`SdkError`、`SdkResponse`、`SdkResult`。只使用单个产品时，依赖对应产品 crate 即可；同时使用多个产品时，依赖门面并按 feature 打开产品。需要自行调用云 API 时，再直接依赖本库。

### Feature Flags

| Feature      | 默认 | 说明                                                                       |
| ------------ | ---- | -------------------------------------------------------------------------- |
| `rustls`     | 是   | 使用 `rustls` 作为 TLS 后端                                                |
| `native-tls` | 否   | 使用系统原生 TLS 后端。与 `rustls` 互斥，启用时需配合 `default-features = false` |
| `tracing`    | 否   | 在 Cloud API 请求发送链路输出脱敏后的 span / 事件；需自行初始化 subscriber |
| `reqwest`    | 否   | 打开 `HttpClient::from_reqwest`，允许注入已有 `reqwest::Client`。默认关闭 |

## 主要类型

| 类型                            | 说明                                                               |
| ------------------------------- | ------------------------------------------------------------------ |
| `Credential`                    | SecretId / SecretKey / 可选临时 Token；可用 `Credential::from_env` |
| `CredentialHandle`              | 可跨客户端共享并热更新的凭证句柄                                   |
| `load_default_credentials`      | 默认凭证链：环境变量 → 配置文件 → CVM 角色 → TKE OIDC              |
| `SdkClient` / `SdkClientBuilder` | 带 TC3 签名的异步 HTTP 客户端及其构建器                            |
| `CloudApiClient`                | 云 API 产品 Client 的公共包装：接入域名、凭证转发与 Region 注入。业务侧请继续使用各产品自己的 Client |
| `ClientProfile` / `HttpProfile` | 超时、协议、代理、熔断备用地址与 API 网关等配置。`ClientProfile::backup_endpoint` 仅在地域熔断打开后生效；`HttpProfile::apigw_endpoint` 在签名后改写实际连接地址。`HttpProfile::proxy` 仅在 SDK 自建 HTTP 客户端时生效；注入自定义 `http_client` 时请把代理配在该客户端上，二者同时设置会在 `build()` 报错 |
| `HttpClient` / `HttpClientOptions` / `build_http_client` / `shared_http_client` | JSON 与 COS 共用的 HTTP 客户端包装与构建入口。产品客户端默认按选项复用进程内共享连接池；`build_http_client` 每次新建独立客户端。超时、代理和 User-Agent 通过 `HttpClientOptions` 配置 |
| `TransportError` / `TransportErrorKind` | SDK 公开的传输层错误。`SdkError::HttpError` 携带该类型，可用 `kind()` / `is_timeout()` 判断失败原因 |
| `Region`                        | 常用地域枚举                                                       |
| `SdkRequest`                    | Action / Service / Version / Payload。字段通过 builder 写入，构造后用 getter 读取；`skip_sign` 只在 builder 上设置 |
| `SdkResponse`                   | 成功响应包装。`request_id()` 读取 `RequestId`，`data()` / `Deref` 访问业务数据 |
| `SdkResult` / `SdkError`        | 统一结果与错误（含 `ApiError`、`HttpError` 等）                    |
| `BaseResponse` / `ApiResponse`  | 云 API JSON 响应外壳。常规调用走 `execute`；`execute_raw` 是返回该外壳的高级接口 |

## 快速开始

业务侧一般直接使用 `tencent-cloud-sms` / `sts` / `cvm` 等产品客户端。下面示例展示如何用本库直接调用云 API：

```rust,no_run
use serde::Deserialize;
use tencent_cloud_common::{Credential, Region, SdkClient, SdkRequest};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct DescribeRegionsResponse {
    region_set: Vec<RegionInfo>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct RegionInfo {
    region: String,
}

# async fn example() -> tencent_cloud_common::SdkResult<()> {
let credential = Credential::builder()
    .secret_id("AKIDxxxxxxxx")
    .secret_key("xxxxxxxx")
    .build();

let client = SdkClient::builder()
    .credential(credential)
    .endpoint("cvm.tencentcloudapi.com")
    .client_name("tencent-cloud-rust-sdk/common/0.1.1")
    .region(Region::Guangzhou)
    .build()?;

let request = SdkRequest::<()>::builder()
    .service("cvm")
    .action("DescribeRegions")
    .version("2017-03-12")
    .build();

let resp = client.execute::<(), DescribeRegionsResponse>(request).await?;
println!(
    "RequestId: {}, regions={}",
    resp.request_id(),
    resp.region_set.len()
);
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

CVM 角色与 TKE OIDC 返回的临时密钥会在到期前自动刷新到 `loaded.handle`。刷新失败会记到 `handle.last_refresh_error()`；到期后签名返回 `SdkError::CredentialExpired`。自动刷新需要当前线程处于 Tokio runtime 中。

环境变量里的临时密钥没有过期时间，SDK 不会自动刷新，token 轮换后需要重新加载或调用 `set_credential`。配置文件会在后台轮询重载；若 `[default]` 写了 `expired_time`，到期后同样会拒绝签名。

## 凭证热更新

只创建一个客户端、密钥长期不变时，直接把 `Credential` 交给客户端即可。需要刷新临时密钥，或让多个客户端共用一套密钥时：

1. 用 `Credential` 创建第一个客户端。
2. 调用 `credential_handle()` 取出 `CredentialHandle`。
3. 其他客户端通过 builder 的 `credential_handle(...)` 或 `credential(...)` 注入同一句柄。
4. 任意一方 `set_credential` 后，共享方的后续请求都会使用新凭证。

`CredentialHandle` 不暴露内部锁。读取当前凭证用 `handle.snapshot()`，直接改共享槽用 `handle.replace(...)`。带过期时间的临时密钥用 `handle.replace_expiring(...)` 写入；到期后 `handle.valid_snapshot()` 和客户端签名会返回 `SdkError::CredentialExpired`。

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

- **TC3-HMAC-SHA256**：统一签名与请求发送链路。派生过程中的 `TC3` 前缀密钥、`secret_date`、`secret_service`、`secret_signing` 使用 `Zeroizing` 包裹，离开作用域后清零。
- **可配置退避**：支持常量 / 指数退避（见 `backoff`）。限流与 5xx 重试会优先采用响应头 `Retry-After`。
- **整次调用重试预算**：`ClientProfile::max_elapsed` 默认不限制。设置后，重试等待受剩余时间限制，预算耗尽后返回最后一次错误。当前正在进行的请求仍按 `HttpProfile::req_timeout` 执行。
- **幂等重试**：`network_failure_max_retries` 只重试 [`SdkRequest::retryable`] 为 `true` 的请求，避免非幂等 POST 被重复提交。产品 API 会在 payload 含非空 `ClientToken` 时打开该标记。直接构造 `SdkRequest` 时需要自行设置 `retryable`，或在 payload 实现 `GetClientToken` 后调用 `with_client_token_retry`。
- **连接失败重放**：`unsafe_retry_on_connection_failure` 默认关闭。开启后请求会带上 `X-Idempotency-Key: x`，并在 keep-alive 连接被对端关闭后的 reset / EOF 上立即重放一次。该请求头只表示允许连接失败重放，云 API 幂等仍由 `ClientToken` 保证。请确认接口本身可以安全重试。
- **地域熔断**：`disable_region_breaker = false` 后，连续地域故障会打开熔断，后续请求改写到 `ClientProfile::backup_endpoint`。单次请求失败不会立刻切换备用地址。熔断进入 HalfOpen 后，同时只放行 1 个主地域探测请求，其余继续走备用地域。
- **ClientProfile 请求开关**：`unsigned_payload`、`unsafe_retry_on_connection_failure`、`disable_region_breaker`（默认关闭熔断）会进入签名与发送路径。开启连接失败重放后，请求会带上 `X-Idempotency-Key: x`。`HttpProfile::apigw_endpoint` 在签名后改写实际连接地址。
- **凭证热更新**：见上方「凭证热更新」。
- **共享 HTTP 连接池**：未注入 `http_client` 时，JSON 产品客户端按 `HttpProfile::proxy` 复用进程内共享 [`HttpClient`]。COS 使用另一套默认超时与重定向策略，因此持有另一份共享客户端。需要完全自定义连接池时，向各产品 builder 注入同一个 `HttpClient`。超时、代理和 User-Agent 通过 `HttpClientOptions` 与 `build_http_client` 配置。若必须注入已有 `reqwest::Client`，启用 feature `reqwest` 后调用 `HttpClient::from_reqwest`。
- **云 API 公共 Client**：各云 API 产品 Client 通过 `CloudApiClient` 构造 `SdkClient`、转发凭证，并按产品策略注入 Region。CVM 等产品每次覆盖请求 Region；TEO 仅在请求未指定时补上；Captcha 把 Region 留给 `SdkClient` 默认值。
- **统一响应**：成功时返回 `SdkResponse<T>`。`RequestId` 通过 `request_id()` 读取；整个业务对象用 `data()` 或 `into_inner()`，业务字段也可通过 `Deref` 直接访问。
- **统一错误**：产品 crate 的 API 均返回 `SdkResult`。`SdkError::request_id()` 可取出已知 `RequestId`，`SdkError::is_retryable()` 标识传输失败、429 / 5xx 与 `RequestLimitExceeded*`。
- **可选 tracing**：启用 feature `tracing` 后，在 `SdkClient::execute_raw` 输出脱敏请求头与 JSON body 预览（`Authorization` / `X-TC-Token` 会脱敏）。

## 相关文档

- 云 API 签名：https://cloud.tencent.com/document/api/213/30654
- API 文档：https://docs.rs/tencent-cloud-common
