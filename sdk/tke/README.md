# tencent-cloud-tke

腾讯云 [容器服务 TKE](https://cloud.tencent.com/document/product/457) Rust SDK。

接口版本：`2018-05-25`（云 API 3.0 / TC3）。接口概览：<https://cloud.tencent.com/document/product/457/31853>

## 安装

```toml
[dependencies]
tencent-cloud-tke = "0.1.1"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

本 crate 重新导出 `Credential`、`HttpClient`、`Region`、`SdkError` 等公共类型，与 `tencent-cloud-common` 中的定义是同一类型。只使用本产品时无需再单独依赖 common。同时使用多个产品时，可依赖 `tencent-cloud` 并启用 `tke`。推荐使用 `TkeClient`；`Client` 是同一类型的原名称。

### Feature Flags

| Feature | 默认 | 说明 |
|---------|------|------|
| `rustls` | 是 | 使用 `rustls` 作为 TLS 后端 |
| `native-tls` | 否 | 使用系统原生 TLS 后端。与 `rustls` 互斥，启用时需配合 `default-features = false` |
| `tracing` | 否 | 透传 common：在请求发送链路输出脱敏后的 span / 事件；需自行初始化 subscriber |
| `reqwest` | 否 | 打开 `HttpClient::from_reqwest`，允许注入已有 `reqwest::Client` |

## Region 说明

TKE 公共参数 `Region` 为必填。本 SDK：

- 创建客户端时必须传入业务 `Region`，并自动写入每次请求的 `X-TC-Region`
- 默认 endpoint：`tke.tencentcloudapi.com`（就近解析）
- 锁定地域节点：使用 `TkeClient::new_with_region`

## 快速开始

```rust,no_run
use tencent_cloud_tke::{TkeClient, Credential, DescribeClustersRequest, Region};

# async fn example() -> tencent_cloud_tke::SdkResult<()> {
let credential = Credential::builder()
    .secret_id("AKIDxxxxxxxx")
    .secret_key("xxxxxxxx")
    .build();

let client = TkeClient::new(credential, Region::Guangzhou)?;
let resp = client
    .describe_clusters(DescribeClustersRequest::builder().limit(20u64).build())
    .await?;
println!("RequestId: {}, total={}", resp.request_id(), resp.total_count);
# Ok(())
# }
```

## 能力清单

与 [官方 API 概览](https://cloud.tencent.com/document/product/457/31853) 分组一致，源码按分组拆分：

- `src/api/`：各分组 TkeClient 方法
- `src/models/`：各分组请求/响应及数据类型（跨组共享类型在 `models/common.rs`）

对外仍通过 `tencent_cloud_tke::*` 统一导出。

常用示例：

| 类别 | 方法 |
|------|------|
| 集群 | `create_cluster` / `describe_clusters` / `delete_cluster` |
| 节点 | `describe_cluster_instances` / `create_cluster_instances` |
| 节点池 | `create_cluster_node_pool` / `describe_cluster_node_pools` |
| Addon | `install_addon` / `describe_addon` / `update_addon` |

`kubeconfig`、`password` 和集群 Token 使用 `SecretString`。`Debug` 不会输出明文；读取时调用响应上的暴露方法，或 `expose_secret()`。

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

- [API 概览](https://cloud.tencent.com/document/product/457/31853)
- [产品简介](https://cloud.tencent.com/document/product/457/31846)
