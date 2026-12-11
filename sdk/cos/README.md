# tencent-cloud-cos

腾讯云对象存储（[COS](https://cloud.tencent.com/document/product/436)）Rust SDK，覆盖账号 / 存储桶 / 对象 / 批量处理，以及数据万象（[CI](https://cloud.tencent.com/document/product/460)）。

## 安装

本仓库为 workspace 路径依赖时：

```toml
[dependencies]
tencent-cloud-cos = { path = "sdk/cos" }
tencent-cloud-common = { path = "sdk/common" }
```

发布到 crates.io 后改为版本号即可。`Credential` 来自 `tencent-cloud-common`（与其它产品 crate 一致），请显式依赖 common。

可选 feature：

| Feature | 说明 |
|---------|------|
| `tracing` | 在请求发送链路输出 span / 事件；需自行初始化 subscriber |

## 快速开始

```rust,no_run
use tencent_cloud_common::Credential;
use tencent_cloud_cos::{BaseUrl, CosClient, Region};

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

| 模块 | 入口 | 说明 |
|------|------|------|
| `service` | `client.service()` | 账号级 API（列桶等） |
| `bucket` | `client.bucket()` | 存储桶配置与管理 |
| `object` | `client.object()` | 对象读写、分片、Select、ACL/Tag |
| `batch` | `client.batch(appid)` | 批量处理任务 |
| `ci` | `client.ci()` | 数据万象：媒体、审核、文档、文件、智能语音等 |

更细的方法级说明见各模块 rustdoc（`cargo doc -p tencent-cloud-cos --open`）。

## 能力清单

### Service（账号）

| 能力 | 方法 |
|------|------|
| 列桶 | `service().get` |

### Bucket（存储桶）

| 类别 | 能力 |
|------|------|
| 桶基础 | 创建 / Rapid 创建（`put_rapid`）/ Head / 是否存在 / 地域 / 删除 / 列举对象与版本 / CreateSession / GetMeta（聚合配置） |
| Rapid | `BaseUrl::from_rapid_bucket_info`、`put_rapid`、`create_session`；列举用 `BucketGetObjectsOptions::for_rapid` |
| 访问控制 | ACL、Policy、Tagging |
| 跨域与站点 | CORS、Referer、静态网站、回源（Origin）、自定义域名（Domain） |
| 生命周期与清单 | Lifecycle、Inventory、智能分层 |
| 其它配置 | 版本控制、跨地域复制、日志、加速、加密、对象锁定（Object Lock） |

### Object（对象）

| 类别 | 能力 |
|------|------|
| 读写 | `get` / `get_to_file` / `put` / `put_file` / `put_from_url` / `append` / `upload` / `download` / `head` / `is_exist` / `delete` / `delete_multiple` / `copy` / `multi_copy` / `post` / `rename`（Rapid） / `put_symlink` / `get_symlink` |
| 异步拉取 | `put_fetch_task` / `get_fetch_task`（`{region}.migration.myqcloud.com`） |
| 客户端加密 | `crypto::CryptoClient`：`put`/`get`/`upload`/`multi_upload`/`download`（AES-CTR + AES/KMS 主密钥） |
| Rapid 预签名 | `get_session_presigned_url`（配合 CreateSession 临时凭证） |
| 归档 / 锁定 | `restore` / `get_retention` / `put_retention` |
| Select | `select` / `select_stream` / `select_to_file` |
| 分片 | 初始化 / 上传分片 / 分片拷贝 / 完成（含 WithHead 兜底） / 中止 / 列举上传与分片 |
| ACL / Tag | get/put ACL，get/put/delete Tagging |
| 其它 | `get_object_url` / `options` |

### Batch（批量处理）

| 能力 | 方法 |
|------|------|
| 任务 | `create_job` / `describe_job` / `list_jobs` |
| 调度 | `update_job_priority` / `update_job_status` |

### CI（数据万象）

| 类别 | 能力 |
|------|------|
| 服务绑定 | 开通绑定 / 查询状态 / 解绑 / 查询已绑定桶列表 |
| 防盗链 / 原图保护 | 设置与查询防盗链；开通 / 查询 / 关闭原图保护（pic 域名） |
| 病毒检测 | 提交 / 查询任务 |
| 媒体工作流 | 创建 / 查询 / 更新 / 删除 / 暂停 / 启用 / 触发 / 执行查询 |
| 媒体任务与模板 | 查询 / 取消任务；查询 / 删除模板；类型化 `describe_*_job` |
| 清单触发 | 创建 / 查询 / 取消 |
| 内容审核 | 图片（同步/批量）、视频、直播、音频、文本（同步/异步）、文档、网页 |
| 图片处理 | 持久化处理、规则下载、信息/主色/Exif、审核式检测、样式；极智压缩 / Guetzli |
| 图片异步 | PicProcess 开通与队列、模板、任务；图片检测任务 |
| 媒体处理 | 开通服务 / 队列 / PlayKey；同步 videoinfo、avinfo、AIGC、私有 m3u8、更新 HLS Token、转码、播放列表、截帧 |
| 媒体异步任务 | 转码、MediaInfo、边转边播、分段、DNA、拼接、集锦、截帧、画质增强、水印、标签、质检、动图、数字水印、拆条、智能封面、合成及对应模板 |
| AI 内容识别 | 开通与队列；上色 / 超分 / 增强 / 裁剪 / 修复 / 抠图 / 二维码 / 标签 / 质量 / 人脸 / 人体 / 车辆 / 宠物 / 主体检测 / 游戏场景 / 以图搜图（开通 / 入库 / 检索 / 删图） / OCR / 卡证 / 分析等；OCR 与目标检测 / 人像抠图异步任务 |
| 文档处理 | 开通与队列；同步预览（含 HTML / 签名 URL）、AIGC 元数据；转码与 AIGC 异步任务 |
| 文件处理 | 开通与队列；同步哈希 / zip 预览；哈希、解压、打包异步任务 |
| 智能语音 | 开通与队列；人声分离、降噪、TTS、ASR（任务 + 模板 + 类型化查询） |

CI 任务回调类型（`*JobCallback` / 审核 Simple·Detail）见 `ci` 模块 rustdoc 中的「回调类型索引」。

## Examples

### 列出存储桶

```rust,no_run
use tencent_cloud_common::Credential;
use tencent_cloud_cos::service::ServiceGetOptions;
use tencent_cloud_cos::{BaseUrl, CosClient};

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

### 获取媒体信息（CI 同步）

```rust,no_run
use tencent_cloud_common::Credential;
use tencent_cloud_cos::{BaseUrl, CosClient, Region};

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
    ))
    .build()?;

let resp = client.ci().describe_media_info("videos/demo.mp4").await?;
if let Some(format) = resp.data.media_info.as_ref().and_then(|m| m.format.as_ref()) {
    println!("format={:?}", format.format_name);
}
# Ok(())
# }
```

### 提交并查询 MediaInfo 异步任务

```rust,no_run
use tencent_cloud_common::Credential;
use tencent_cloud_cos::ci::CreateMediaInfoJobRequest;
use tencent_cloud_cos::{BaseUrl, CosClient, Region};

# async fn example() -> tencent_cloud_cos::CosResult<()> {
# let client = CosClient::builder()
#     .credential(Credential::builder().secret_id("AKIDxxxxxxxx").secret_key("xxxxxxxx").build())
#     .base_url(BaseUrl::from_bucket_info("examplebucket-1250000000", Region::Shanghai, true))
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
- **多 Host**：`BaseUrl` 分别维护 service / bucket / ci / batch 域名；Rapid 桶用 `from_rapid_bucket_info` / `rapid_service_only`（`*.cosrapid.{region}.myqcloud.com`）。
- **统一错误**：公开 API 返回 `CosResult` / `CosError`。
- **CRC64**：默认开启对象上传 / 下载校验（可在 `CosClientBuilder::enable_crc` 关闭）。

## 相关文档

- COS：https://cloud.tencent.com/document/product/436
- 数据万象（CI）：https://cloud.tencent.com/document/product/460
- API 文档：`cargo doc -p tencent-cloud-cos --open`
