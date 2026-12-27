# tencent-cloud-vod

腾讯云 [云点播 VOD](https://cloud.tencent.com/document/product/266) Rust SDK。

接口版本：`2018-07-17`（云 API 3.0 / TC3）。接口概览：<https://cloud.tencent.com/document/product/266/31753>

## 安装

```toml
[dependencies]
tencent-cloud-vod = "0.2.0"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

本 crate 重新导出 `Credential`、`HttpClient`、`Region`、`SdkError` 等公共类型，与 `tencent-cloud-common` 中的定义是同一类型。只使用本产品时无需再单独依赖 common。同时使用多个产品时，可依赖 `tencent-cloud` 并启用 `vod`。推荐使用 `VodClient`；`Client` 是同一类型的原名称。

申请上传返回的临时凭证 `SecretId`、`SecretKey`、`Token` 使用 `secrecy::SecretString` 保存，`Debug` 不会输出明文。读取明文时调用对应结构体上的暴露方法，或 `secrecy::ExposeSecret::expose_secret`。

### Feature Flags

| Feature | 默认 | 说明 |
|---------|------|------|
| `rustls` | 是 | 使用 `rustls` 作为 TLS 后端 |
| `native-tls` | 否 | 使用系统原生 TLS 后端。与 `rustls` 互斥，启用时需配合 `default-features = false` |
| `tracing` | 否 | 透传 common：在请求发送链路输出脱敏后的 span / 事件；需自行初始化 subscriber |
| `reqwest` | 否 | 打开 `HttpClient::from_reqwest`，允许注入已有 `reqwest::Client` |

## Region 说明

云点播多数接口的公共参数 `Region` 为可选；`ApplyUpload`、`CommitUpload` 等接口文档将 `Region` 标为必填。本 SDK：

- `VodClient::new`：就近接入 `vod.tencentcloudapi.com`，默认不注入 Region
- 锁定地域节点，或调用文档要求 Region 的接口：使用 `VodClient::new_with_region`

## 快速开始

```rust,no_run
use tencent_cloud_vod::{VodClient, Credential, DescribeMediaInfosRequest};

# async fn example() -> tencent_cloud_vod::SdkResult<()> {
let credential = Credential::builder()
    .secret_id("AKIDxxxxxxxx")
    .secret_key("xxxxxxxx")
    .build();

let client = VodClient::new(credential)?;
let resp = client
    .describe_media_infos(
        DescribeMediaInfosRequest::builder()
            .file_ids(vec!["5285485487985271487".to_string()])
            .build(),
    )
    .await?;
println!("RequestId: {}, media={}", resp.request_id(), resp.media_info_set.len());
# Ok(())
# }
```

## 能力清单

与 [官方 API 概览](https://cloud.tencent.com/document/product/266/31753) 分组一致，源码按分组拆分：

- `src/api/`：各分组 VodClient 方法
- `src/models/`：各分组请求/响应及数据类型（跨组共享类型在 `models/common.rs`）

对外仍通过 `tencent_cloud_vod::*` 统一导出。

官方概览共 246 个接口，均已按对应接口文档封装。常用示例：

| 类别 | 方法 |
|------|------|
| AI 创作 | `create_aigc_image_task` / `create_aigc_video_task` |
| 媒体上传 | `apply_upload` / `commit_upload` / `pull_upload` |
| 媒体管理 | `describe_media_infos` / `search_media` / `delete_media` |
| 媒体处理 | `process_media` / `process_media_by_procedure` |
| 参数模板 | `create_transcode_template` / `describe_transcode_templates` |
| 任务流 | `create_procedure_template` / `describe_procedure_templates` |
| 任务管理 | `describe_task_detail` / `describe_tasks` |
| 事件通知 | `pull_events` / `confirm_events` |
| 废弃接口 | 仍封装，方法文档中标注已废弃 |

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

- [API 概览](https://cloud.tencent.com/document/product/266/31753)
- [请求结构](https://cloud.tencent.com/document/product/266/31755)
- [数据结构](https://cloud.tencent.com/document/product/266/31773)
