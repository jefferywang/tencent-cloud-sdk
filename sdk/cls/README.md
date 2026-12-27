# tencent-cloud-cls

腾讯云 [日志服务（CLS）](https://cloud.tencent.com/document/product/614) Rust SDK。

接口版本：`2020-10-16`（云 API 3.0 / TC3）。接口概览：<https://cloud.tencent.com/document/product/614/56480>

## 安装

```toml
[dependencies]
tencent-cloud-cls = "0.2.0"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

本 crate 重新导出 `Credential`、`HttpClient`、`Region`、`SdkError` 等公共类型，与 `tencent-cloud-common` 中的定义是同一类型。只使用本产品时无需再单独依赖 common。同时使用多个产品时，可依赖 `tencent-cloud` 并启用 `cls`。推荐使用 `ClsClient`；`Client` 是同一类型的原名称。

密码、密钥、访问令牌等敏感字段使用 `secrecy::SecretString` 保存，`Debug` 不会输出明文。读取明文时调用对应结构体上的同名方法（例如 `secret_access_key()`、`api_key()`），或 `secrecy::ExposeSecret::expose_secret`。

### Feature Flags

| Feature | 默认 | 说明 |
|---------|------|------|
| `rustls` | 是 | 使用 `rustls` 作为 TLS 后端 |
| `native-tls` | 否 | 使用系统原生 TLS 后端。与 `rustls` 互斥，启用时需配合 `default-features = false` |
| `tracing` | 否 | 透传 common：在请求发送链路输出脱敏后的 span / 事件；需自行初始化 subscriber |
| `reqwest` | 否 | 打开 `HttpClient::from_reqwest`，允许注入已有 `reqwest::Client` |

## Region 说明

CLS 公共参数 `Region` 为必填。本 SDK：

- 创建客户端时必须传入业务 `Region`，并自动写入每次请求的 `X-TC-Region`
- 默认 endpoint：`cls.tencentcloudapi.com`（就近解析）
- 锁定地域节点或访问金融区：使用 `ClsClient::new_with_region`
- AI 接口（`ChatCompletions`）使用独立域名，见下文“AI 对话”

## 快速开始

```rust,no_run
use tencent_cloud_cls::{ClsClient, Credential, DescribeTopicsRequest, Region};

# async fn example() -> tencent_cloud_cls::SdkResult<()> {
let credential = Credential::builder()
    .secret_id("AKIDxxxxxxxx")
    .secret_key("xxxxxxxx")
    .build();

let client = ClsClient::new(credential, Region::Guangzhou)?;
let resp = client
    .describe_topics(DescribeTopicsRequest::builder().limit(20u64).build())
    .await?;
println!("RequestId: {}, total={:?}", resp.request_id(), resp.total_count);
# Ok(())
# }
```

## 上传日志

`UploadLog` 的请求体是 protobuf 二进制流。SDK 按官方 `cls.proto` 编码，调用方只需组装日志组：

```rust,no_run
use tencent_cloud_cls::{
    ClsClient, Log, LogContent, LogGroup, LogGroupList, SdkResult, UploadLogRequest,
};

# async fn example(client: ClsClient) -> SdkResult<()> {
let log = Log::builder()
    .time(1_700_000_000_000)
    .contents(vec![LogContent::new("level", "info")])
    .build();
let groups = LogGroupList::new(vec![LogGroup::builder().logs(vec![log]).build()]);
client.upload_log(UploadLogRequest::new("topic-id", &groups)).await?;
# Ok(())
# }
```

SDK 不内置压缩算法。需要 `lz4` / `zstd` 时，自行压缩 `LogGroupList::encode` 的结果，再用 `UploadLogRequest::compressed` 上传。上传不具备幂等性，SDK 默认不会在网络失败或 5xx 时自动重试。

## AI 对话

`ChatCompletions` 默认发往 `cls.ai.tencentcloudapi.com`，不受客户端 `endpoint` 影响。VPC 内网环境需单独设置 `ai_endpoint`：

```rust,no_run
use tencent_cloud_cls::{AI_INTERNAL_ENDPOINT, ClsClient, Credential, Region, SdkResult};

# fn example(credential: Credential) -> SdkResult<ClsClient> {
ClsClient::builder()
    .credential(credential)
    .region(Region::Guangzhou)
    .endpoint("cls.internal.tencentcloudapi.com")
    .ai_endpoint(AI_INTERNAL_ENDPOINT)
    .build()
# }
```

`chat_completions` 一次返回完整结果，`chat_completions_stream` 逐段返回增量内容：

```rust,no_run
use tencent_cloud_cls::{ChatCompletionsRequest, ClsClient, Message, SdkResult};

# async fn example(client: ClsClient) -> SdkResult<()> {
let request = ChatCompletionsRequest::builder()
    .model("text2sql")
    .messages(vec![Message::builder().role("user").content("统计 5xx 日志条数").build()])
    .build();
let mut stream = client.chat_completions_stream(request).await?;
while let Some(chunk) = stream.next_event().await? {
    for choice in &chunk.choices {
        if let Some(text) = choice.delta.as_ref().and_then(|delta| delta.content.as_deref()) {
            print!("{text}");
        }
    }
}
# Ok(())
# }
```

- 流式调用时，`HttpProfile::req_timeout` 限制等待响应和相邻两段数据的间隔，不限制总时长。非流式调用仍按总时长计算，耗时较长时请调大该值。
- 开始返回数据后出错不会自动重试。
- `finish_reason` 为 `sensitive` 表示安全审核未通过，已展示的内容需要自行撤回。

完整示例见 `examples/chat_completions_stream.rs`。

## 能力清单

已封装 [官方 API 概览](https://cloud.tencent.com/document/product/614/56480) 所列的全部 236 个接口，源码按功能拆分：

- `src/api/`：各分组 ClsClient 方法
- `src/models/`：各分组请求/响应及数据类型

对外仍通过 `tencent_cloud_cls::*` 统一导出。

| 分组 | 接口数 | 常用方法 |
|------|------|------|
| 告警（策略、通知渠道、屏蔽、内容模板、回调） | 22 | `create_alarm` / `describe_alarms` / `create_alarm_notice` / `get_alarm_log` |
| 指标（查询、预聚合、采集配置） | 21 | `query_metric` / `query_range_metric` / `create_recording_rule_task` / `create_metric_config` |
| Kafka 协议消费、投递 Ckafka、Kafka 导入 | 21 | `open_kafka_consumer` / `create_consumer` / `create_kafka_recharge` |
| 资源图谱 | 19 | `create_resource_graph` / `describe_resource_graphs` / `describe_resource_graph_entities` |
| COS、ES、S3 导入 | 15 | `create_cos_recharge` / `create_es_recharge` / `create_s3_recharge` |
| 网络应用、Agent 可观测 | 15 | `create_network_application` / `create_agent_application` / `create_api_key` |
| 控制台定制、指标订阅 | 14 | `create_console` / `create_console_sharing` / `create_metric_subscribe` |
| Splunk、RemoteWrite、跨账号投递 | 13 | `create_splunk_deliver` / `create_remote_write_task` / `create_cls_deliver_task` |
| 采集配置 | 12 | `create_config` / `apply_config_to_machine_group` / `create_config_extra` |
| COS、SCF、DLC 投递 | 11 | `create_shipper` / `create_deliver_cloud_function` / `create_dlc_deliver` |
| 日志（检索、上传、下载、修改、删除） | 10 | `search_log` / `upload_log` / `describe_log_context` / `create_export` |
| 仪表盘 | 9 | `create_dashboard` / `describe_dashboards` / `create_dashboard_subscribe` |
| 数据加工、定时 SQL | 9 | `create_data_transform` / `create_scheduled_sql` |
| 索引 | 8 | `create_index` / `describe_index` / `create_rebuild_index_task` |
| 机器组 | 8 | `create_machine_group` / `describe_machines` |
| 日志主题、主题分区 | 7 | `create_topic` / `describe_topics` |
| 统一消费组 | 7 | `create_consumer_group` / `commit_consumer_offsets` / `send_consumer_heartbeat` |
| 云产品接入、服务开通 | 6 | `create_cloud_product_log_collection` / `open_cls_service` |
| 日志集 | 4 | `create_logset` / `describe_logsets` |
| 查询视图 | 4 | `create_search_view` / `describe_search_views` |
| AI | 1 | `chat_completions` / `chat_completions_stream` |

### 自动翻页

支持 `Offset` / `Limit` 的列表接口另有 `*_pages` 方法，例如 `describe_topics_pages`。`describe_resource_graph_entities_pages` 按官方游标翻页。

`search_log` 使用响应中的 `context` 续拉，需由调用方填入下一次请求。

### 使用限制

- 主题分区的 `describe_partitions`、`split_partition`、`merge_partition` 已被官方废弃，仅为兼容保留。
- `modify_kafka_consumer_group_offset`、`describe_kafka_consumer_topics`、`describe_kafka_consumer_preview`、`describe_consumer_preview`、`describe_metric_correct_dimension` 的官方文档没有列出业务请求参数，SDK 按文档发送空请求。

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

- [API 概览](https://cloud.tencent.com/document/product/614/56480)
- [请求结构](https://cloud.tencent.com/document/product/614/56473)
- [数据结构](https://cloud.tencent.com/document/product/614/56471)
