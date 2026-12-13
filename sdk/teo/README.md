# tencent-cloud-teo

腾讯云 [边缘安全加速平台 EdgeOne（TEO）](https://cloud.tencent.com/document/product/1552) Rust SDK。

接口版本：`2022-09-01`（云 API 3.0 / TC3）。接口概览：<https://cloud.tencent.com/document/product/1552/80731>

## 安装

```toml
[dependencies]
tencent-cloud-teo = { path = "sdk/teo" }
tencent-cloud-common = { path = "sdk/common" }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

### Feature Flags

| Feature | 默认 | 说明 |
|---------|------|------|
| `rustls` | 是 | 使用 `rustls` 作为 TLS 后端 |
| `native-tls` | 否 | 使用系统原生 TLS 后端（需配合 `default-features = false`） |
| `tracing` | 否 | 透传 common：在请求发送链路输出脱敏后的 span / 事件；需自行初始化 subscriber |

## Region 说明

TEO 公共参数 `Region` 多为可选。本 SDK：

- 默认 endpoint：`teo.tencentcloudapi.com`（就近解析），请求不强制带 Region
- 锁定地域节点：使用 `Client::new_with_region`

## 快速开始

```rust,no_run
use tencent_cloud_common::Credential;
use tencent_cloud_teo::{Client, DescribeZonesRequest};

# async fn example() -> tencent_cloud_common::SdkResult<()> {
let credential = Credential::builder()
    .secret_id("AKIDxxxxxxxx")
    .secret_key("xxxxxxxx")
    .build();

let client = Client::new(credential)?;
let resp = client
    .describe_zones(DescribeZonesRequest::builder().limit(20).build())
    .await?;
println!("RequestId: {}, total={:?}", resp.request_id, resp.total_count);
# Ok(())
# }
```

## 能力清单

与 [官方 API 概览](https://cloud.tencent.com/document/product/1552/80731) 分组一致，源码按分组拆分：

- `src/api/`：各分组 Client 方法
- `src/models/`：各分组请求/响应及数据类型（跨组共享类型在 `models/common.rs`）

对外仍通过 `tencent_cloud_teo::*` 统一导出，调用方式不变。

常用示例：

| 类别 | 方法 |
|------|------|
| 站点 | `create_zone` / `describe_zones` / `modify_zone` / `delete_zone` |
| 加速域名 | `create_acceleration_domain` / `describe_acceleration_domains` |
| 内容管理 | `create_purge_task` / `create_prefetch_task` |
| DNS | `create_dns_record` / `describe_dns_records` |

## 错误处理

返回 `tencent_cloud_common::SdkResult`：`ApiError`（带 `RequestId`）、`HttpError`（网络 / 超时 / 反序列化）。

## 相关文档

- [API 概览](https://cloud.tencent.com/document/product/1552/80731)
- [请求结构](https://cloud.tencent.com/document/product/1552/80742)
