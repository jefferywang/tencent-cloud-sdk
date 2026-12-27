# tencent-cloud-ssl

腾讯云 [SSL 证书](https://cloud.tencent.com/document/product/400) Rust SDK。

接口版本：`2019-12-05`（云 API 3.0 / TC3）。接口概览：<https://cloud.tencent.com/document/product/400/41681>

## 安装

```toml
[dependencies]
tencent-cloud-ssl = "0.1.1"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

本 crate 重新导出 `Credential`、`HttpClient`、`Region`、`SdkError` 等公共类型，与 `tencent-cloud-common` 中的定义是同一类型。只使用本产品时无需再单独依赖 common。同时使用多个产品时，可依赖 `tencent-cloud` 并启用 `ssl`。推荐使用 `SslClient`；`Client` 是同一类型的原名称。

### Feature Flags

| Feature | 默认 | 说明 |
|---------|------|------|
| `rustls` | 是 | 使用 `rustls` 作为 TLS 后端 |
| `native-tls` | 否 | 使用系统原生 TLS 后端。与 `rustls` 互斥，启用时需配合 `default-features = false` |
| `tracing` | 否 | 透传 common：在请求发送链路输出脱敏后的 span / 事件；需自行初始化 subscriber |
| `reqwest` | 否 | 打开 `HttpClient::from_reqwest`，允许注入已有 `reqwest::Client` |

## Region 说明

SSL 多数接口的公共参数 `Region` 不需要传递。本 SDK：

- 默认 endpoint：`ssl.tencentcloudapi.com`（就近解析），请求不强制带 Region
- 锁定地域节点：使用 `SslClient::new_with_region`
- 自定义域名：使用 `SslClient::new_with_endpoint`
- `DeployCertificateInstance` 在部署 `clb`、`waf`、`apigateway`、`cos`、`lighthouse`、`tke`、`tse`、`tcb`、`mqtt` 时，文档要求传入公共参数 Region

## 快速开始

```rust,no_run
use tencent_cloud_ssl::{SslClient, Credential, DescribeCertificatesRequest};

# async fn example() -> tencent_cloud_ssl::SdkResult<()> {
let credential = Credential::builder()
    .secret_id("AKIDxxxxxxxx")
    .secret_key("xxxxxxxx")
    .build();

let client = SslClient::new(credential)?;
let resp = client
    .describe_certificates(DescribeCertificatesRequest::builder().limit(20u64).build())
    .await?;
println!("RequestId: {}, total={}", resp.request_id(), resp.total_count.unwrap_or(0));
# Ok(())
# }
```

## 能力清单

与 [官方 API 概览](https://cloud.tencent.com/document/product/400/41681) 分组一致，源码按分组拆分：

- `src/api/`：各分组 SslClient 方法
- `src/models/`：各分组请求/响应及数据类型（跨组共享类型在 `models/common.rs`）

对外仍通过 `tencent_cloud_ssl::*` 统一导出，调用方式不变。

常用示例：

| 类别 | 方法 |
|------|------|
| 证书 | `apply_certificate` / `describe_certificates` / `describe_certificate_detail` / `upload_certificate` / `delete_certificate` |
| 部署 | `deploy_certificate_instance` / `update_certificate_instance` / `describe_host_clb_instance_list` |
| 管理人 | `describe_companies` / `describe_managers` / `submit_audit_manager` |
| CSR | `create_csr` / `describe_csr_set` / `modify_csr` / `batch_delete_csr` |

证书私钥、CSR 私钥、私钥密码使用 `secrecy::SecretString`，`Debug` 不会输出明文。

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

- [API 概览](https://cloud.tencent.com/document/product/400/41681)
- [请求结构](https://cloud.tencent.com/document/product/400/41659)
- [数据结构](https://cloud.tencent.com/document/product/400/41679)
