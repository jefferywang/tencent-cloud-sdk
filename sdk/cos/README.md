# tencent-cloud-cos

腾讯云对象存储（[COS](https://cloud.tencent.com/document/product/436)）Rust SDK，覆盖账号 / 存储桶 / 对象 / 批量处理，以及数据万象（[CI](https://cloud.tencent.com/document/product/460)）。

## 安装

```toml
[dependencies]
tencent-cloud-cos = "0.1.1"
```

本 crate 重新导出 `Credential`、`CredentialHandle`、`HttpClient`、`Region`、`SdkError`，与 `tencent-cloud-common` 中的定义是同一类型。只使用 COS 时无需再单独依赖 common。同时使用多个产品时，可依赖 `tencent-cloud` 并启用 `cos`；COS 可选模块对应门面 feature `cos-ci`、`cos-vector`、`cos-batch`、`cos-crypto`、`cos-crypto-kms`、`cos-full`。

可选 feature：

| Feature      | 默认 | 说明                                                              |
| ------------ | ---- | ----------------------------------------------------------------- |
| `rustls`     | 是   | 使用 `rustls` 作为 TLS 后端                                       |
| `native-tls` | 否   | 使用系统原生 TLS 后端。与 `rustls` 互斥，启用时需配合 `default-features = false` |
| `ci`         | 否   | 启用数据万象（CI）模块                                            |
| `vector`     | 否   | 启用向量存储（Vector）模块                                        |
| `batch`      | 否   | 启用批量处理（Batch）模块                                         |
| `crypto`     | 否   | 启用客户端加密（AES-256-CTR + 本地 AES 主密钥）                   |
| `crypto-kms` | 否   | 启用客户端加密并支持腾讯云 KMS 主密钥（隐含 `crypto`）            |
| `full`       | 否   | 一键启用全部可选业务模块（`ci`、`vector`、`batch`、`crypto-kms`） |
| `tracing`    | 否   | 在请求发送链路输出脱敏后的 span / 事件；需自行初始化 subscriber   |
| `reqwest`    | 否   | 打开 `HttpClient::from_reqwest`，允许注入已有 `reqwest::Client` |

## 快速开始

```rust,no_run
use tencent_cloud_cos::{BaseUrl, CosClient, Credential, Region};

# async fn example() -> tencent_cloud_cos::CosResult<()> {
let credential = Credential::builder()
    .secret_id("AKIDxxxxxxxx")
    .secret_key("xxxxxxxx")
    .build();

// 同时配置 bucket / ci 域名
let base_url = BaseUrl::from_bucket_info("examplebucket-1250000000", Region::Shanghai, true)?;

let client = CosClient::builder()
    .credential(credential)
    .base_url(base_url)
    .build()?;

// 可选：`.proxy("http://127.0.0.1:8080")` 或 `.http_client(custom)`。
// 二者不能同时设置；注入自定义客户端后，超时和 User-Agent 由该客户端自己负责。
// 未注入时，相同 CosConfig / proxy 的客户端会复用进程内共享连接池。

client
    .object()
    .put("hello.txt", b"hello cos".as_slice(), None)
    .await?;

let resp = client.object().get("hello.txt", None).await?;
let _bytes = resp.bytes().await?;
# Ok(())
# }
```

## 模块入口

| 模块      | 入口                   | Feature                 | 说明                                         |
| --------- | ---------------------- | ----------------------- | -------------------------------------------- |
| `service` | `client.service()`     | 默认                    | 账号级 API（列桶等）                         |
| `bucket`  | `client.bucket()`      | 默认                    | 存储桶配置与管理                             |
| `object`  | `client.object()`      | 默认                    | 对象读写、分片、Select、ACL/Tag              |
| `crypto`  | `crypto::CryptoClient` | `crypto` / `crypto-kms` | 客户端加密上传 / 下载（AES / KMS）           |
| `batch`   | `client.batch(appid)`  | `batch`                 | 批量处理任务                                 |
| `ci`      | `client.ci()`          | `ci`                    | 数据万象：媒体、审核、文档、文件、智能语音等 |
| `vector`  | `client.vector()`      | `vector`                | 向量存储                                     |

更细的方法级说明见 [docs.rs/tencent-cloud-cos](https://docs.rs/tencent-cloud-cos) 各模块文档。

## 能力清单

### Service（账号）

| 能力 | 方法            |
| ---- | --------------- |
| 列桶 | `service().get` |

### Bucket（存储桶）

| 类别           | 能力                                                                                                                   |
| -------------- | ---------------------------------------------------------------------------------------------------------------------- |
| 桶基础         | 创建 / Rapid 创建（`put_rapid`）/ Head / 是否存在 / 地域 / 删除 / 列举对象与版本 / CreateSession / GetMeta（聚合配置） |
| Rapid          | `BaseUrl::from_rapid_bucket_info`、`put_rapid`、`create_session`；列举用 `BucketGetObjectsOptions::for_rapid`          |
| 访问控制       | ACL、Policy、Tagging                                                                                                   |
| 跨域与站点     | CORS、Referer、静态网站、回源（Origin）、自定义域名（Domain）                                                          |
| 生命周期与清单 | Lifecycle、Inventory、智能分层                                                                                         |
| 事件通知       | `put_notification` / `get_notification` / `delete_notification`                                                        |
| 其它配置       | 版本控制、跨地域复制、日志、加速、加密、对象锁定（Object Lock）                                                        |

### Object（对象）

| 类别        | 能力                                                                                                                                                                                                                                                                                                                          |
| ----------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 读写        | `get`（支持 `bytes` / `write_to` / 带 CRC64 校验的 `into_bytes_stream`） / `get_to_file` / `put` / `put_file`（边读边算 CRC64） / `put_from_url` / `append` / `upload` / `download` / `head` / `is_exist` / `delete` / `delete_multiple` / `copy` / `multi_copy` / `post` / `rename`（Rapid） / `put_symlink` / `get_symlink` |
| 异步拉取    | `put_fetch_task` / `get_fetch_task`（`{region}.migration.myqcloud.com`）                                                                                                                                                                                                                                                      |
| 客户端加密  | `crypto::CryptoClient`：`put`/`put_file`/`get`/`get_to_writer`/`get_to_file`/`upload`/`multi_upload`/`download`（AES-256-CTR 流式加解密、`If-Match` 防 TOCTOU、可扩展 `MasterCipher` trait，内置 AES/KMS 主密钥）                                                                                                             |
| 预签名      | `get_presigned_url`（客户端当前凭证）；Rapid 场景用 `get_session_presigned_url`                                                                                                                                                                                                                                               |
| 归档 / 锁定 | `restore` / `get_retention` / `put_retention`                                                                                                                                                                                                                                                                                 |
| Select      | `select` / `select_stream` / `select_to_file`                                                                                                                                                                                                                                                                                 |
| 分片        | 初始化 / 上传分片 / 分片拷贝 / 完成（含 WithHead 兜底） / 中止 / 列举上传与分片                                                                                                                                                                                                                                               |
| ACL / Tag   | get/put ACL，get/put/delete Tagging                                                                                                                                                                                                                                                                                           |
| 其它        | `get_object_url` / `options`                                                                                                                                                                                                                                                                                                  |

### Vector（向量存储，需启用 `vector` feature）

| 能力         | 说明                                         |
| ------------ | -------------------------------------------- |
| 向量桶与索引 | 向量存储桶管理、命名空间、向量索引创建与查询 |
| 向量数据     | 向量写入、检索、删除与元数据过滤             |

### Batch（批量处理，需启用 `batch` feature）

| 能力 | 方法                                        |
| ---- | ------------------------------------------- |
| 任务 | `create_job` / `describe_job` / `list_jobs` |
| 调度 | `update_job_priority` / `update_job_status` |

### CI（数据万象）

| 类别              | 能力                                                                                                                                                                                                                          |
| ----------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 服务绑定          | 开通绑定 / 查询状态 / 解绑 / 查询已绑定桶列表                                                                                                                                                                                 |
| 防盗链 / 原图保护 | 设置与查询防盗链；开通 / 查询 / 关闭原图保护（pic 域名）                                                                                                                                                                      |
| 病毒检测          | 提交 / 查询任务                                                                                                                                                                                                               |
| 媒体工作流        | 创建 / 查询 / 更新 / 删除 / 暂停 / 启用 / 触发 / 执行查询                                                                                                                                                                     |
| 媒体任务与模板    | 查询 / 取消任务；查询 / 删除模板；类型化 `describe_*_job`                                                                                                                                                                     |
| 清单触发          | 创建 / 查询 / 取消                                                                                                                                                                                                            |
| 内容审核          | 图片（同步/批量）、视频、直播、音频、文本（同步/异步）、文档、网页                                                                                                                                                            |
| 图片处理          | 持久化处理、规则下载、信息/主色/Exif、审核式检测、样式；极智压缩 / Guetzli                                                                                                                                                    |
| 图片异步          | PicProcess 开通与队列、模板、任务；图片检测任务                                                                                                                                                                               |
| 媒体处理          | 开通服务 / 队列 / PlayKey；同步 videoinfo、avinfo、AIGC、私有 m3u8、更新 HLS Token、转码、播放列表、截帧                                                                                                                      |
| 媒体异步任务      | 转码、MediaInfo、边转边播、分段、DNA、拼接、集锦、截帧、画质增强、水印、标签、质检、动图、数字水印、拆条、智能封面、合成及对应模板                                                                                            |
| AI 内容识别       | 开通与队列；上色 / 超分 / 增强 / 裁剪 / 修复 / 抠图 / 二维码 / 标签 / 质量 / 人脸 / 人体 / 车辆 / 宠物 / 主体检测 / 游戏场景 / 以图搜图（开通 / 入库 / 检索 / 删图） / OCR / 卡证 / 分析等；OCR 与目标检测 / 人像抠图异步任务 |
| 文档处理          | 开通与队列；同步预览（含 HTML / 签名 URL）、AIGC 元数据；转码与 AIGC 异步任务                                                                                                                                                 |
| 文件处理          | 开通与队列；同步哈希 / zip 预览；哈希、解压、打包异步任务                                                                                                                                                                     |
| 智能语音          | 开通与队列；人声分离、降噪、TTS、ASR（任务 + 模板 + 类型化查询）                                                                                                                                                              |

CI 任务回调类型（`*JobCallback` / 审核 Simple·Detail）见 `ci` 模块 rustdoc 中的「回调类型索引」。

## Examples

### 列出存储桶

```rust,no_run
use tencent_cloud_cos::service::ServiceGetOptions;
use tencent_cloud_cos::{BaseUrl, CosClient, Credential};

# async fn example() -> tencent_cloud_cos::CosResult<()> {
let client = CosClient::builder()
    .credential(
        Credential::builder()
            .secret_id("AKIDxxxxxxxx")
            .secret_key("xxxxxxxx")
            .build(),
    )
    .base_url(BaseUrl::service_only(true))
    .build()?;

let resp = client
    .service()
    .get(Some(ServiceGetOptions::builder().region("ap-shanghai").build()))
    .await?;
for bucket in &resp.data.buckets.bucket {
    println!("{} ({})", bucket.name, bucket.location);
}
# Ok(())
# }
```

### 获取媒体信息（CI 同步，需启用 `ci` feature）

```rust,no_run
use tencent_cloud_cos::{BaseUrl, CosClient, Credential, Region};

# async fn example() -> tencent_cloud_cos::CosResult<()> {
let client = CosClient::builder()
    .credential(
        Credential::builder()
            .secret_id("AKIDxxxxxxxx")
            .secret_key("xxxxxxxx")
            .build(),
    )
    .base_url(BaseUrl::from_bucket_info(
        "examplebucket-1250000000",
        Region::Shanghai,
        true,
    )?)
    .build()?;

let resp = client.ci().describe_media_info("videos/demo.mp4").await?;
if let Some(format) = resp.data.media_info.as_ref().and_then(|m| m.format.as_ref()) {
    println!("format={:?}", format.format_name);
}
# Ok(())
# }
```

### 提交并查询 MediaInfo 异步任务（需启用 `ci` feature）

```rust,no_run
use tencent_cloud_cos::ci::CreateMediaInfoJobRequest;
use tencent_cloud_cos::{BaseUrl, CosClient, Credential, Region};

# async fn example() -> tencent_cloud_cos::CosResult<()> {
# let client = CosClient::builder()
#     .credential(Credential::builder().secret_id("AKIDxxxxxxxx").secret_key("xxxxxxxx").build())
#     .base_url(BaseUrl::from_bucket_info("examplebucket-1250000000", Region::Shanghai, true)?)
#     .build()?;
let ci = client.ci();
let created = ci
    .create_media_info_job(CreateMediaInfoJobRequest::for_object("videos/demo.mp4"))
    .await?;
let job_id = created.data.jobs_detail[0].job_id.as_deref().unwrap();

let resp = ci.describe_media_info_job(job_id).await?;
println!("state={:?}", resp.data.jobs_detail[0].state);
# Ok(())
# }
```

对象上传 / 下载见上文「快速开始」。完整可运行示例见源码 `examples/`（含 `ci_media_info`、`ci_media_info_job`）。

## 设计要点

- **Builder + Validate**：复杂请求体多用 `bon::Builder`，调用前可做参数校验。
- **多 Host**：`BaseUrl` 分别维护 service / bucket / ci / batch / vector 域名（构造器返回 `CosResult` 不对外部输入 panic）；Rapid 桶用 `from_rapid_bucket_info` / `rapid_service_only`（`*.cosrapid.{region}.myqcloud.com`）。访问另一个 bucket 时，用 `CosClient::clone_with_bucket` 克隆出新客户端；返回的客户端共享 HTTP 连接池和凭证槽，bucket 域名彼此独立。
- **统一错误**：公开 API 返回 `CosResult` / `CosError`（`#[non_exhaustive]`）。启用 `crypto-kms` 后，KMS 调用失败返回 `CosError::Kms`，可用 `kms_source` 取出原始 `SdkError`、错误码和 `RequestId`。
- **CRC64 与流式传输**：默认开启对象上传 / 下载校验（可在 `CosClientBuilder::enable_crc` 关闭）；支持 `put_file` 边读边算 CRC64 与 `ObjectGetResponse::into_bytes_stream` 流式校验。
- **重试与断点续传**：内置 429/`Retry-After`、幂等性区分与 jitter 重试；`CosConfig::max_elapsed` 默认不限制，设置后只约束重试等待与是否再试，当前正在进行的大文件上传 / 下载不会被该预算中途打断。断点续传采用临时文件 + `rename` 原子写并在服务端分片失效时自动降级重传。
- **凭证热更新**：`Clone` 后共享同一凭证槽。跨客户端共享时，用 `CosClient::credential_handle` 取出 handle，再交给 `CosClientBuilder::credential_handle`。随后任意一方 `set_credential`，共享方的后续请求都会使用新凭证。两次分别传入 `Credential` 会得到两份独立 handle。临时凭证到期后，签名返回 `CosError::Credential`。
- **签名密钥清零**：`SignKey` 与 HMAC-SHA1 中间结果使用 `Zeroizing` 包裹，离开作用域后清零。
- **脱敏观测**：启用 `tracing` feature 后对敏感请求头自动脱敏。

## 相关文档

- COS：https://cloud.tencent.com/document/product/436
- 数据万象（CI）：https://cloud.tencent.com/document/product/460
- API 文档：https://docs.rs/tencent-cloud-cos
