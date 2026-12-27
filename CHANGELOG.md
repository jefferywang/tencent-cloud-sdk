# Changelog

本文件记录本仓库各 crate 的对外可见变更。格式遵循 [Keep a Changelog](https://keepachangelog.com/zh-CN/1.1.0/)，版本号遵循 [Semantic Versioning](https://semver.org/lang/zh-CN/)。

crates.io 上多数 crate 的最新已发布版本是 `0.1.1`（2026-12-13）。当前工作区版本为 `0.2.0`，源码相对该已发布版本已包含破坏性变更。

## [Unreleased]

### 新增

- 新产品 crate：`tencent-cloud-vod`（云点播，JSON `2018-07-17`）。门面增加 feature `vod`。已按官方 API 概览封装全部 246 个接口。
- 新产品 crate：`tencent-cloud-cdb`（云数据库 MySQL，JSON `2017-03-20`）。门面增加 feature `cdb`。已按官方 API 概览封装全部 182 个接口。
- 新产品 crate：`tencent-cloud-cls`（日志服务，JSON `2020-10-16`）。门面增加 feature `cls`。已按官方 API 概览封装全部 236 个接口。
- `tencent-cloud-common` 增加 `RawBody`，`SdkRequest` 可用 `raw_body` 发送非 JSON 请求体，内容类型参与 TC3 签名。CLS `UploadLog` 使用该能力。
- `tencent-cloud-common` 支持 SSE 流式响应：`SdkClient::execute_stream` 返回 `EventStream`，用 `next_event` 逐条读取。CLS `chat_completions_stream` 使用该能力。
- `SdkRequest` 增加可选的 `endpoint`，为单次请求指定接入域名；新增 `normalize_endpoint`。CLS AI 接口默认使用 `cls.ai.tencentcloudapi.com`，可通过客户端 builder 的 `ai_endpoint` 改为内网域名。

## [0.2.0] - 2026-12-27

相对 crates.io / docs.rs 上的 `0.1.1`。docs.rs 中 `tencent-cloud-common 0.1.1` 仍描述 `ReqMethod` 和类型别名形式的 `CredentialHandle`，与当前源码不一致。

### 新增

- 门面 crate `tencent-cloud`：按 feature 打开产品模块，统一 TLS 与 `tracing`。
- `tencent-cloud-common-derive`：提供 `#[derive(GetClientToken)]`。
- 新产品 crate：`tencent-cloud-dnspod`、`tencent-cloud-ssl`。
- 默认凭证链：`Credential::from_env`、`load_default_credentials`、`load_default_credential_handle`。支持环境变量、配置文件、CVM 实例角色和 TKE OIDC；CVM / OIDC 临时密钥会在到期前自动刷新。
- `CredentialHandle` 成为独立结构体，提供 `snapshot`、`valid_snapshot`、`replace`、`replace_expiring`、过期时间与最近一次刷新错误。
- `SdkClientBuilder` 从 `tencent-cloud-common` 根路径导出。
- `HttpClient`、`HttpClientOptions`、`build_http_client`、`shared_http_client`：JSON 与 COS 共用 HTTP 传输构建。
- `TransportError`、`TransportErrorKind`：SDK 公开的传输层错误。`SdkError::HttpError` 与 `CosError::Http` 携带该类型。
- feature `reqwest`：打开 `HttpClient::from_reqwest`，允许注入已有 `reqwest::Client`。默认关闭。
- `CloudApiClient` 及 Region 注入辅助类型。
- JSON 产品列表接口增加 `*_pages` 自动翻页。
- 产品 crate 重新导出 `Credential`、`CredentialHandle`、`HttpClient`、`Region`、`SdkError`、`SdkResponse`、`SdkResult`。
- 产品客户端增加 `CvmClient`、`SmsClient` 等带产品前缀的类型别名；原 `Client` 仍可用。
- STS 增加 `RefreshingCredential` 与自动刷新申请接口。
- `SdkError::request_id`、`SdkError::is_retryable`。
- `ClientProfile::max_elapsed`。JSON 与 COS 的重试等待可受剩余预算限制。

### 变更

以下条目相对已发布的 `0.1.1` 不兼容，升级时需要改调用方代码。

- `CredentialHandle` 由 `Arc<RwLock<Credential>>` 改为结构体。不再暴露内部锁。
- 移除 `ReqMethod`、`HttpProfile::req_method` 和 `SdkError::ParseReqMethodError`。JSON Cloud API 固定使用 POST。
- `tencent-cloud-common` 不再 `pub use reqwest`。
- 产品 Client builder 的 `http_client` 由 `reqwest::Client` 改为 `HttpClient`。自定义客户端使用 `HttpClientOptions` 与 `build_http_client`。注入已有 `reqwest::Client` 需启用 feature `reqwest` 后调用 `HttpClient::from_reqwest`。
- `HttpClient::as_reqwest` 标记为 `#[doc(hidden)]`，仅供本 SDK 产品 crate 使用。
- `build_http_client` / `shared_http_client` 的错误类型由 `reqwest::Error` 改为 `TransportError`。
- `SdkResponse::data` 与 `SdkResponse::request_id` 改为私有字段。读取分别使用 `data()` / `Deref` 与 `request_id()`。
- `SdkResponse` 不再实现 `DerefMut`。
- `SdkRequest` 字段改为私有，通过 builder 写入、getter 读取。
- `SdkError::JsonError` 由 `JsonError(serde_json::Error)` 改为带 `source` 与 `request_id` 的结构体变体。
- `SdkError::HttpError` 由 `HttpError(reqwest::Error)` 改为带 `source: TransportError` 与 `request_id` 的结构体变体。
- `CosError::Http` 由 `Http(reqwest::Error)` 改为 `Http(TransportError)`。
- `ErrorResponse::from_response` 改为 crate 内部方法。
- `SdkError::HttpStatus` 增加 `request_id` 字段。
- JSON 产品请求 / 响应及嵌套模型增加 `#[non_exhaustive]`。不能再用结构体字面量构造，改用 `Builder` 或 `Default`。
- JSON 分页字段 `offset` / `limit` / `total_count` 由 `i64` 或 `Option<i64>` 统一为 `u64` 或 `Option<u64>`。
- 部分敏感字段由 `String` 改为 `secrecy::SecretString`，包括 CVM 登录 / 救援 / BMC 密码与 `UserData`，以及 TKE / TEO / KMS 中的密钥材料。
- KMS 等无业务返回字段的接口，成功类型由空响应结构体改为 `SdkResponse<()>`。
- COS `ObjectApi::get_object_url` 由 `async fn` 改为同步方法。
- COS crate 重新导出 `Credential`。`0.1.1` 文档写明本 crate 不再导出该类型。
- SMS Region 写入 `X-TC-Region` 请求头。`0.1.1` 文档曾写成注入请求体。
- SMS `Client::new_with_local_endpoint` 标记为废弃，改用 `new_with_region`。

### 修复

- JSON 响应改为一次解析，缺少业务必填字段时返回真实反序列化错误，不再吞掉。
- 列表与计数字段在缺失或 `null` 时按空列表 / `0` 处理。
- IPv4 / IPv6 / DDoS 相关字段的 JSON 名称与官方文档对齐，例如 `IPv4AddressType`。
- 网络失败与 HTTP 5xx 仅在请求标记为可重试时自动重试；产品 API 在 payload 含非空 `ClientToken` 时打开该标记。
- 限流重试优先读取 `Retry-After`。
- 自定义 `http_client` 与 `HttpProfile::proxy` 同时设置时，`build()` 返回错误。
- 临时凭证到期后，签名返回 `SdkError::CredentialExpired`。
- COS 预签名查询参数做 URL 编码；HTTP 200 但 body 为 Error XML 时按失败处理。
- COS 签名黄金向量与 HTTP mock 覆盖往返、协议误判和重试。
- 修正 `GetClientToken` rustdoc 内部链接，避免 trait 与同名 derive 宏冲突。
- 补齐 CVM / KMS / SMS / Lighthouse / TKE / TEO 公开项文档，并为其余 crate 打开 `missing_docs` 检查。
- 各 crate README 的安装示例改为 crates.io 版本号，不再使用仓库内 path 依赖。
- 恢复 crates.io `homepage`，并为带 `tracing` 的 crate 配置 docs.rs 构建 feature。

### 迁移指南

从 crates.io 的 `0.1.1` 升级到当前源码时：

1. 凭证热更新不要再把 `CredentialHandle` 当成 `Arc<RwLock<Credential>>` 读写。读取当前凭证用 `snapshot()`，写入用 `replace()` 或客户端的 `set_credential()`。

```rust
// 0.1.1
// let guard = handle.read().unwrap();

// 当前
let credential = handle.snapshot();
handle.replace(Credential::new("AKIDnew", "new-key"));
```

2. 读取响应元数据改用方法，不要访问公开字段。

```rust
// 0.1.1
println!("{}", resp.request_id);
let total = resp.data.total_count;

// 当前
println!("{}", resp.request_id());
let total = resp.total_count;
```

3. 匹配错误时按新字段解构。

```rust
match err {
    SdkError::JsonError { source, request_id } => { /* ... */ }
    SdkError::HttpError { source, request_id } => {
        if source.is_timeout() { /* ... */ }
    }
    SdkError::HttpStatus { status, body, request_id } => { /* ... */ }
    SdkError::CredentialExpired { expired_time, last_refresh_error } => { /* ... */ }
    other => { /* ... */ }
}
```

4. 注入自定义 HTTP 客户端时用 `HttpClientOptions` 构建 `HttpClient`。

```rust
let http = build_http_client(&HttpClientOptions {
    timeout: Some(std::time::Duration::from_secs(30)),
    proxy: Some("http://127.0.0.1:8080".into()),
    ..HttpClientOptions::default()
})?;
let client = CvmClient::builder()
    .credential(credential)
    .region(Region::Guangzhou)
    .http_client(http)
    .build()?;
```

若必须注入已有 `reqwest::Client`，启用 feature `reqwest`：

```rust
let http = HttpClient::from_reqwest(reqwest_client);
```

5. 请求模型改为 builder 构造，分页字段改为 `u64`。

```rust
let req = DescribeInstancesRequest::builder()
    .limit(20u64)
    .build();
```

6. 读取敏感字段时调用暴露方法，或 `secrecy::ExposeSecret::expose_secret`。`Debug` 不再输出明文。

7. 删除对 `ReqMethod`、`HttpProfile::req_method`、`tencent_cloud_common::reqwest` 的引用。JSON 调用固定 POST。

8. COS 获取未签名对象 URL 时去掉 `.await`：

```rust
let url = client.object().get_object_url("hello.txt")?;
```

## [0.1.1] - 2026-12-13

### 新增

- 发布 `tencent-cloud-cvm`、`tencent-cloud-kms`、`tencent-cloud-lighthouse`、`tencent-cloud-teo`、`tencent-cloud-tke`。
- JSON Cloud API 请求链路增加可选 `tracing` feature。

### 变更

- 工作区版本从 `0.1.0` 升到 `0.1.1`。
- 已发布 crate 写入 `rust-version = "1.88"`。

## [0.1.0] - 2026-11-15

### 新增

- 首次发布 `tencent-cloud-common`、`tencent-cloud-cam`、`tencent-cloud-captcha`、`tencent-cloud-cos`、`tencent-cloud-cos-derive`、`tencent-cloud-sms`、`tencent-cloud-sts`。
- JSON 产品走云 API 3.0（TC3-HMAC-SHA256）；COS 走对象存储 XML / REST 协议。
