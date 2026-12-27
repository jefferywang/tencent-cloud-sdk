# tencent-cloud-cdb

腾讯云 [云数据库 MySQL（CDB）](https://cloud.tencent.com/document/product/236) Rust SDK。

接口版本：`2017-03-20`（云 API 3.0 / TC3）。接口概览：<https://cloud.tencent.com/document/product/236/15830>

## 安装

```toml
[dependencies]
tencent-cloud-cdb = "0.2.0"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

本 crate 重新导出 `Credential`、`HttpClient`、`Region`、`SdkError` 等公共类型，与 `tencent-cloud-common` 中的定义是同一类型。只使用本产品时无需再单独依赖 common。同时使用多个产品时，可依赖 `tencent-cloud` 并启用 `cdb`。推荐使用 `CdbClient`；`Client` 是同一类型的原名称。

数据库账号密码与备份解密密钥使用 `secrecy::SecretString` 保存，`Debug` 不会输出明文。读取明文时调用对应结构体上的 `password()` / `new_password()` / `decryption_key()`，或 `secrecy::ExposeSecret::expose_secret`。

### Feature Flags

| Feature | 默认 | 说明 |
|---------|------|------|
| `rustls` | 是 | 使用 `rustls` 作为 TLS 后端 |
| `native-tls` | 否 | 使用系统原生 TLS 后端。与 `rustls` 互斥，启用时需配合 `default-features = false` |
| `tracing` | 否 | 透传 common：在请求发送链路输出脱敏后的 span / 事件；需自行初始化 subscriber |
| `reqwest` | 否 | 打开 `HttpClient::from_reqwest`，允许注入已有 `reqwest::Client` |

## Region 说明

CDB 公共参数 `Region` 为必填。本 SDK：

- 创建客户端时必须传入业务 `Region`，并自动写入每次请求的 `X-TC-Region`
- 默认 endpoint：`cdb.tencentcloudapi.com`（就近解析）
- 锁定地域节点或访问金融区：使用 `CdbClient::new_with_region`

`describe_db_price` 官方要求使用对应地域的接入点，请通过 `CdbClient::new_with_region` 创建客户端。`switch_dr_instance_to_master` 的请求必须发到灾备实例所在的地域。

## 快速开始

```rust,no_run
use tencent_cloud_cdb::{CdbClient, Credential, DescribeDBInstancesRequest, Region};

# async fn example() -> tencent_cloud_cdb::SdkResult<()> {
let credential = Credential::builder()
    .secret_id("AKIDxxxxxxxx")
    .secret_key("xxxxxxxx")
    .build();

let client = CdbClient::new(credential, Region::Guangzhou)?;
let resp = client
    .describe_db_instances(DescribeDBInstancesRequest::builder().limit(20u64).build())
    .await?;
println!("RequestId: {}, total={:?}", resp.request_id(), resp.total_count);
# Ok(())
# }
```

## 能力清单

已封装 [官方 API 概览](https://cloud.tencent.com/document/product/236/15830) 所列的全部 182 个接口，源码按官方分组拆分：

- `src/api/`：各分组 CdbClient 方法
- `src/models/`：各分组请求/响应及数据类型（跨组共享类型在 `models/common.rs`）

对外仍通过 `tencent_cloud_cdb::*` 统一导出。

| 分组 | 接口数 | 常用方法 |
|------|------|------|
| 实例 | 64 | `describe_db_instances` / `create_db_instance` / `create_db_instance_hour` / `upgrade_db_instance` / `restart_db_instances` |
| 数据库审计 | 23 | `open_audit_service` / `describe_audit_logs` / `create_audit_rule_template` |
| 备份 | 20 | `create_backup` / `describe_backups` / `describe_binlogs` / `modify_backup_config` |
| 账号 | 17 | `create_accounts` / `describe_accounts` / `modify_account_privileges` |
| 数据库代理 | 15 | `create_cdb_proxy` / `describe_cdb_proxy_info` |
| 参数 | 12 | `describe_instance_params` / `modify_instance_param` / `describe_param_templates` |
| 回档 | 6 | `start_batch_rollback` / `create_clone_instance` / `describe_rollback_range_time` |
| 安全组 | 5 | `describe_db_security_groups` / `modify_db_instance_security_groups` |
| 数据库 | 5 | `create_database` / `describe_databases` / `describe_tables` |
| 数据导入 | 4 | `create_db_import_job` / `describe_db_import_records` |
| 日志 | 4 | `describe_error_log_data` / `describe_slow_log_data` |
| 数据安全加密 | 3 | `describe_ssl_status` / `open_ssl` / `close_ssl` |
| 任务 | 2 | `describe_async_request_info` / `describe_tasks` |
| 监控 | 1 | `describe_device_monitor_info` |
| 其他 | 1 | `describe_cage_list` |

### 异步任务

多数变更接口返回 `async_request_id`，用 `describe_async_request_info` 查询执行结果。

### 自动翻页

支持 `Offset` / `Limit` 的列表接口另有 `*_pages` 方法，例如 `describe_db_instances_pages`。

### 幂等重试

`create_db_instance` 与 `create_db_instance_hour` 填写非空 `client_token` 后，才会对网络失败与 5xx 自动重试，避免重复下单。

### 预下线接口

官方已将 `CreateAuditRule`、`DeleteAuditRule`、`DescribeAuditRules`、`ModifyAuditRule` 标为预下线，并说明 `ModifyProtectMode` 仅专属集群可调用且即将下线。新接入审计能力请使用审计规则模板接口。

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

- [API 概览](https://cloud.tencent.com/document/product/236/15830)
- [请求结构](https://cloud.tencent.com/document/product/236/15832)
- [数据结构](https://cloud.tencent.com/document/product/236/15878)
