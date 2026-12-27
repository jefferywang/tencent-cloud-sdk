# tencent-cloud-sts

腾讯云 [安全凭证服务 STS](https://cloud.tencent.com/document/product/1312) Rust SDK，覆盖身份查询、API 密钥拉取，以及联合身份 / 扮演角色等临时访问凭证申请。

## 安装

```toml
[dependencies]
tencent-cloud-sts = "0.2.0"
# 构造 CAM Policy 时可选
tencent-cloud-cam = "0.2.0"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

本 crate 重新导出 `Credential`、`HttpClient`、`Region`、`SdkError` 等公共类型，与 `tencent-cloud-common` 中的定义是同一类型。只使用本产品时无需再单独依赖 common。同时使用多个产品时，可依赖 `tencent-cloud` 并启用 `sts`。推荐使用 `StsClient`；`Client` 是同一类型的原名称。

### Feature Flags

| Feature | 默认 | 说明 |
|---------|------|------|
| `rustls` | 是 | 使用 `rustls` 作为 TLS 后端 |
| `native-tls` | 否 | 使用系统原生 TLS 后端。与 `rustls` 互斥，启用时需配合 `default-features = false` |
| `tracing` | 否 | 透传 common：在请求发送链路输出脱敏后的 span / 事件；需自行初始化 subscriber |
| `reqwest` | 否 | 打开 `HttpClient::from_reqwest`，允许注入已有 `reqwest::Client` |

## Region 说明

STS 资源本身不区分地域，但云 API 公共参数 `Region` 仍需提供。创建 `StsClient` 时绑定业务 region，并自动写入每次请求的 `X-TC-Region`：

- 默认 endpoint：`sts.tencentcloudapi.com`（就近解析）
- 锁定地域节点：使用 `StsClient::new_with_region`
- 自定义域名：使用 `StsClient::new_with_endpoint`
- 调用 API 时无需再传 region

## 快速开始

```rust,no_run
use tencent_cloud_sts::{StsClient, Credential, Region};

# async fn example() -> tencent_cloud_sts::SdkResult<()> {
let credential = Credential::builder()
    .secret_id("AKIDxxxxxxxx")
    .secret_key("xxxxxxxx")
    .build();

let client = StsClient::new(credential, Region::Guangzhou)?;
let resp = client.get_caller_identity().await?;
println!("ARN: {}, AccountId: {}", resp.arn, resp.account_id);
# Ok(())
# }
```

## 能力清单

| 类别 | 方法 |
|------|------|
| 身份 | `get_caller_identity` / `query_api_key` |
| 临时凭证 | `get_federation_token` / `get_session_token` |
| 扮演角色 | `assume_role` / `assume_role_with_saml` / `assume_role_with_web_identity` |

### 联合身份接口说明

`assume_role_with_saml` 与 `assume_role_with_web_identity` 通过请求体中的 SAML 断言 / OIDC 令牌鉴权，发送时使用 `Authorization: SKIP`，且不携带 `X-TC-Token`。推荐使用 `StsClient::new_anonymous(region)` 构造匿名客户端调用，无需传入占位 `Credential`。

策略 JSON 建议用 `tencent-cloud-cam` 的 `Policy` 构造后再序列化传入。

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
匿名客户端调用需要签名的接口时，返回 `SdkError::MissingCredential`。

## 相关文档

- 产品文档：https://cloud.tencent.com/document/product/1312
- API 文档：https://docs.rs/tencent-cloud-sts
