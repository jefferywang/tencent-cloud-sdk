# tencent-cloud-teo

腾讯云 [边缘安全加速平台 EdgeOne（TEO）](https://cloud.tencent.com/document/product/1552) Rust SDK。

接口版本：`2022-09-01`（云 API 3.0 / TC3）。接口概览：<https://cloud.tencent.com/document/product/1552/80731>

## 安装

```toml
[dependencies]
tencent-cloud-teo = "0.1.1"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

本 crate 重新导出 `Credential`、`HttpClient`、`Region`、`SdkError` 等公共类型，与 `tencent-cloud-common` 中的定义是同一类型。只使用本产品时无需再单独依赖 common。同时使用多个产品时，可依赖 `tencent-cloud` 并启用 `teo`。推荐使用 `TeoClient`；`Client` 是同一类型的原名称。

### Feature Flags

| Feature | 默认 | 说明 |
|---------|------|------|
| `rustls` | 是 | 使用 `rustls` 作为 TLS 后端 |
| `native-tls` | 否 | 使用系统原生 TLS 后端。与 `rustls` 互斥，启用时需配合 `default-features = false` |
| `tracing` | 否 | 透传 common：在请求发送链路输出脱敏后的 span / 事件；需自行初始化 subscriber |
| `reqwest` | 否 | 打开 `HttpClient::from_reqwest`，允许注入已有 `reqwest::Client` |

## Region 说明

TEO 公共参数 `Region` 多为可选。本 SDK：

- 默认 endpoint：`teo.tencentcloudapi.com`（就近解析），请求不强制带 Region
- 锁定地域节点：使用 `TeoClient::new_with_region`
- 自定义域名：使用 `TeoClient::new_with_endpoint`

## 快速开始

```rust,no_run
use tencent_cloud_teo::{TeoClient, Credential, DescribeZonesRequest};

# async fn example() -> tencent_cloud_teo::SdkResult<()> {
let credential = Credential::builder()
    .secret_id("AKIDxxxxxxxx")
    .secret_key("xxxxxxxx")
    .build();

let client = TeoClient::new(credential)?;
let resp = client
    .describe_zones(DescribeZonesRequest::builder().limit(20u64).build())
    .await?;
println!("RequestId: {}, total={}", resp.request_id(), resp.total_count);
# Ok(())
# }
```

## 能力清单

与 [官方 API 概览](https://cloud.tencent.com/document/product/1552/80731) 分组一致，源码按分组拆分：

- `src/api/`：各分组 TeoClient 方法
- `src/models/`：各分组请求/响应及数据类型（跨组共享类型在 `models/common.rs`）

对外仍通过 `tencent_cloud_teo::*` 统一导出，调用方式不变。

常用示例：

| 类别 | 方法 |
|------|------|
| 站点 | `create_zone` / `describe_zones` / `modify_zone` / `delete_zone` |
| 加速域名 | `create_acceleration_domain` / `describe_acceleration_domains` |
| 内容管理 | `create_purge_task` / `create_prefetch_task` |
| DNS | `create_dns_record` / `describe_dns_records` |

鉴权密钥、网关接入密钥和对象存储 `SecretAccessKey` 使用 `SecretString`。`Debug` 不会输出明文；读取时调用对应暴露方法，或 `expose_secret()`。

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

- [API 概览](https://cloud.tencent.com/document/product/1552/80731)
- [请求结构](https://cloud.tencent.com/document/product/1552/80742)
