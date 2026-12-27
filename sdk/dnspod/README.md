# tencent-cloud-dnspod

腾讯云 [DNSPod](https://cloud.tencent.com/document/product/1427) Rust SDK。

接口版本：`2021-03-23`（云 API 3.0 / TC3）。接口概览：<https://cloud.tencent.com/document/product/1427/56194>

## 安装

```toml
[dependencies]
tencent-cloud-dnspod = "0.2.0"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

本 crate 重新导出 `Credential`、`HttpClient`、`Region`、`SdkError` 等公共类型，与 `tencent-cloud-common` 中的定义是同一类型。只使用本产品时无需再单独依赖 common。同时使用多个产品时，可依赖 `tencent-cloud` 并启用 `dnspod`。推荐使用 `DnspodClient`；`Client` 是同一类型的原名称。

### Feature Flags

| Feature | 默认 | 说明 |
|---------|------|------|
| `rustls` | 是 | 使用 `rustls` 作为 TLS 后端 |
| `native-tls` | 否 | 使用系统原生 TLS 后端。与 `rustls` 互斥，启用时需配合 `default-features = false` |
| `tracing` | 否 | 透传 common：在请求发送链路输出脱敏后的 span / 事件；需自行初始化 subscriber |
| `reqwest` | 否 | 打开 `HttpClient::from_reqwest`，允许注入已有 `reqwest::Client` |

## Region 说明

DNSPod 公共参数 `Region` 不需要传递。本 SDK：

- 默认 endpoint：`dnspod.tencentcloudapi.com`（就近解析），请求不强制带 Region
- 锁定地域节点：使用 `DnspodClient::new_with_region`
- 自定义域名：使用 `DnspodClient::new_with_endpoint`

## 快速开始

```rust,no_run
use tencent_cloud_dnspod::{DnspodClient, Credential, DescribeDomainListRequest};

# async fn example() -> tencent_cloud_dnspod::SdkResult<()> {
let credential = Credential::builder()
    .secret_id("AKIDxxxxxxxx")
    .secret_key("xxxxxxxx")
    .build();

let client = DnspodClient::new(credential)?;
let resp = client
    .describe_domain_list(DescribeDomainListRequest::builder().limit(20u64).build())
    .await?;
println!("RequestId: {}, domains={}", resp.request_id(), resp.domain_list.len());
# Ok(())
# }
```

## 能力清单

与 [官方 API 概览](https://cloud.tencent.com/document/product/1427/56194) 分组一致，源码按分组拆分：

- `src/api/`：各分组 DnspodClient 方法
- `src/models/`：各分组请求/响应及数据类型（跨组共享类型在 `models/common.rs`）

对外仍通过 `tencent_cloud_dnspod::*` 统一导出，调用方式不变。

常用示例：

| 类别 | 方法 |
|------|------|
| 域名 | `create_domain` / `describe_domain_list` / `describe_domain` / `delete_domain` |
| 解析记录 | `create_record` / `describe_record_list` / `modify_record` / `delete_record` |
| 线路 | `describe_record_line_list` / `create_domain_custom_line` |
| 批量操作 | `create_record_batch` / `describe_batch_task` |
| 套餐 | `create_deal` / `create_and_pay_deal` / `pay_order_with_balance` |
| 快照 | `create_snapshot` / `describe_snapshot_list` / `rollback_snapshot` |

`CreateAndPayDeal` 支持 `ClientToken`。传入非空 token 后，请求会按公共内核约定打开网络失败与 5xx 重试。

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

- [API 概览](https://cloud.tencent.com/document/product/1427/56194)
- [请求结构](https://cloud.tencent.com/document/product/1427/56188)
- [数据结构](https://cloud.tencent.com/document/product/1427/56185)
