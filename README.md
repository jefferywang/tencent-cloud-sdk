# tencent-cloud-sdk

腾讯云 Rust SDK workspace。当前版本 `0.2.0`，MSRV `1.88`，edition 2024，许可证 MIT。

JSON 产品走云 API 3.0（TC3-HMAC-SHA256）。COS 走对象存储 XML / REST 协议。公共类型 `Credential`、`CredentialHandle`、`HttpClient`、`Region`、`SdkError`、`SdkResponse`、`SdkResult` 定义在 [`tencent-cloud-common`](sdk/common/README.md)，并由各产品 crate 与门面 `tencent-cloud` 重新导出。只使用单个产品时，依赖对应产品 crate 即可。同时使用多个产品时，依赖门面并按 feature 打开产品。重新导出的是同一类型。

## 产品矩阵

| Crate | 路径 | 产品 | 协议 / 版本 | 说明 |
| --- | --- | --- | --- | --- |
| [`tencent-cloud`](README.md) | `.` | 统一门面 | — | 仓库根包；按 feature 打开产品，统一版本、TLS 与 tracing |
| [`tencent-cloud-common`](sdk/common/README.md) | `sdk/common` | 公共内核 | TC3 / HTTP | 凭证、签名、客户端、地域、错误 |
| [`tencent-cloud-cam`](sdk/cam/README.md) | `sdk/cam` | [访问管理 CAM](https://cloud.tencent.com/document/product/598) | 策略 JSON | 只建模 Policy，不发 HTTP |
| [`tencent-cloud-sts`](sdk/sts/README.md) | `sdk/sts` | [安全凭证服务 STS](https://cloud.tencent.com/document/product/1312) | JSON `2018-08-13` | 临时密钥、联合身份；依赖 CAM |
| [`tencent-cloud-cos`](sdk/cos/README.md) | `sdk/cos` | [对象存储 COS](https://cloud.tencent.com/document/product/436) | XML / REST | 可选 CI、向量、批量、客户端加密 |
| [`tencent-cloud-cos-derive`](sdk/cos-derive/README.md) | `sdk/cos-derive` | COS 过程宏 | — | 由 COS 内部使用 |
| [`tencent-cloud-cvm`](sdk/cvm/README.md) | `sdk/cvm` | [云服务器 CVM](https://cloud.tencent.com/document/product/213) | JSON `2017-03-12` | Region 必填 |
| [`tencent-cloud-dnspod`](sdk/dnspod/README.md) | `sdk/dnspod` | [DNSPod](https://cloud.tencent.com/document/product/1427) | JSON `2021-03-23` | Region 可选 |
| [`tencent-cloud-lighthouse`](sdk/lighthouse/README.md) | `sdk/lighthouse` | [轻量应用服务器](https://cloud.tencent.com/document/product/1207) | JSON `2020-03-24` | Region 必填 |
| [`tencent-cloud-tke`](sdk/tke/README.md) | `sdk/tke` | [容器服务 TKE](https://cloud.tencent.com/document/product/457) | JSON `2018-05-25` | Region 必填 |
| [`tencent-cloud-teo`](sdk/teo/README.md) | `sdk/teo` | [边缘安全加速 EdgeOne](https://cloud.tencent.com/document/product/1552) | JSON `2022-09-01` | Region 可选 |
| [`tencent-cloud-kms`](sdk/kms/README.md) | `sdk/kms` | [密钥管理系统 KMS](https://cloud.tencent.com/document/product/573) | JSON `2019-01-18` | Region 必填 |
| [`tencent-cloud-sms`](sdk/sms/README.md) | `sdk/sms` | [短信 SMS](https://cloud.tencent.com/document/product/382) | JSON `2021-01-11` | 创建 SmsClient 时绑定 Region |
| [`tencent-cloud-ssl`](sdk/ssl/README.md) | `sdk/ssl` | [SSL 证书](https://cloud.tencent.com/document/product/400) | JSON `2019-12-05` | Region 可选 |
| [`tencent-cloud-captcha`](sdk/captcha/README.md) | `sdk/captcha` | [验证码 Captcha](https://cloud.tencent.com/document/product/1110) | JSON `2019-07-22` | 控制台接口与票据核查 |
| [`tencent-cloud-vod`](sdk/vod/README.md) | `sdk/vod` | [云点播 VOD](https://cloud.tencent.com/document/product/266) | JSON `2018-07-17` | Region 可选 |
| [`tencent-cloud-cdb`](sdk/cdb/README.md) | `sdk/cdb` | [云数据库 MySQL](https://cloud.tencent.com/document/product/236) | JSON `2017-03-20` | Region 必填 |
| [`tencent-cloud-cls`](sdk/cls/README.md) | `sdk/cls` | [日志服务 CLS](https://cloud.tencent.com/document/product/614) | JSON `2020-10-16` | Region 必填 |

各 crate 的安装方式、Region 约定和示例见对应 README。

## 依赖关系

```
tencent-cloud                     # 门面，按 feature 打开下列 crate
├── tencent-cloud-common
├── tencent-cloud-cvm
├── tencent-cloud-dnspod
├── tencent-cloud-lighthouse
├── tencent-cloud-tke
├── tencent-cloud-teo
├── tencent-cloud-kms
├── tencent-cloud-sms
├── tencent-cloud-ssl
├── tencent-cloud-vod
├── tencent-cloud-cdb
├── tencent-cloud-cls
├── tencent-cloud-captcha
├── tencent-cloud-cos
│   ├── tencent-cloud-cos-derive
│   └── tencent-cloud-kms          # 仅 crypto-kms / full
├── tencent-cloud-cam
└── tencent-cloud-sts
    ├── tencent-cloud-cam
    └── tencent-cloud-common
```

- 门面 `tencent-cloud` 依赖 common，并按 feature 可选依赖各产品 crate
- JSON 产品 crate 依赖 `tencent-cloud-common`
- `tencent-cloud-sts` 额外依赖 `tencent-cloud-cam`
- `tencent-cloud-cos` 依赖 `tencent-cloud-common` 与 `tencent-cloud-cos-derive`；启用 `crypto-kms` 或 `full` 时再依赖 `tencent-cloud-kms`
- `tencent-cloud-cam` 不依赖 common，也不发起请求

## 安装

同时使用多个产品时，依赖门面并按 feature 打开产品：

```toml
[dependencies]
tencent-cloud = { version = "0.2.0", features = ["cvm", "sms"] }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

只使用单个产品时，仍可只依赖对应产品 crate：

```toml
[dependencies]
tencent-cloud-cvm = "0.2.0"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

本地联调可改用 path：

```toml
[dependencies]
tencent-cloud = { path = ".", features = ["cvm"] }
```

默认 TLS 后端是 `rustls`。改用系统 TLS 时，只需在门面上配置一次：

```toml
tencent-cloud = { version = "0.2.0", default-features = false, features = ["native-tls", "cvm", "sms"] }
```

产品模块默认关闭。只打开实际用到的 feature，避免编译未使用的产品。

### Feature Flags

| Feature | 默认 | 说明 |
|---------|------|------|
| `rustls` | 是 | 使用 `rustls` 作为 TLS 后端，并转发给已启用的产品 crate |
| `native-tls` | 否 | 使用系统原生 TLS 后端。与 `rustls` 互斥，启用时需配合 `default-features = false` |
| `tracing` | 否 | 在请求发送链路输出脱敏后的 span / 事件；需自行初始化 subscriber |
| `cam` | 否 | CAM 策略模型 |
| `captcha` | 否 | 验证码 |
| `cdb` | 否 | 云数据库 MySQL |
| `cls` | 否 | 日志服务 |
| `cos` | 否 | 对象存储 |
| `cos-ci` | 否 | COS 数据万象；会同时启用 `cos` |
| `cos-vector` | 否 | COS 向量存储；会同时启用 `cos` |
| `cos-batch` | 否 | COS 批量处理；会同时启用 `cos` |
| `cos-crypto` | 否 | COS 客户端加密；会同时启用 `cos` |
| `cos-crypto-kms` | 否 | COS 客户端加密并支持 KMS；会同时启用 `cos` 与 `kms` |
| `cos-full` | 否 | COS 全部可选模块；会同时启用 `cos` 与 `kms` |
| `cvm` | 否 | 云服务器 |
| `dnspod` | 否 | DNS 解析 DNSPod |
| `kms` | 否 | 密钥管理系统 |
| `lighthouse` | 否 | 轻量应用服务器 |
| `sms` | 否 | 短信 |
| `ssl` | 否 | SSL 证书 |
| `sts` | 否 | 安全凭证服务；会同时启用 `cam` |
| `teo` | 否 | 边缘安全加速 |
| `tke` | 否 | 容器服务 |
| `vod` | 否 | 云点播 |
| `full` | 否 | 打开全部产品与 COS 可选模块（不含 `tracing`） |
| `reqwest` | 否 | 打开 `HttpClient::from_reqwest`，允许注入已有 `reqwest::Client` |

## 快速开始

```rust,no_run
use tencent_cloud::cvm::{CvmClient, DescribeInstancesRequest};
use tencent_cloud::{Credential, Region};

# async fn example() -> tencent_cloud::SdkResult<()> {
let credential = Credential::builder()
    .secret_id("AKIDxxxxxxxx")
    .secret_key("xxxxxxxx")
    .build();

let client = CvmClient::new(credential, Region::Guangzhou)?;
let resp = client
    .describe_instances(DescribeInstancesRequest::builder().limit(20u64).build())
    .await?;
println!("RequestId: {}, total={}", resp.request_id(), resp.total_count);
# Ok(())
# }
```

凭证也可通过 `Credential::from_env` 或 `load_default_credentials` 加载，详见 [common README](sdk/common/README.md)。

## 开发

```bash
cargo fmt --all
cargo clippy --workspace --all-targets --tests --benches -- -D warnings
cargo clippy -p tencent-cloud --all-targets --features full,tracing --tests --benches -- -D warnings
cargo clippy -p tencent-cloud --all-targets --no-default-features --features native-tls,full,tracing --tests --benches -- -D warnings
cargo test --workspace --all-targets
cargo test -p tencent-cloud --all-targets --features full,tracing
cargo test -p tencent-cloud --all-targets --no-default-features --features native-tls,full,tracing
cargo test --workspace --doc
```

文档：`make doc`。覆盖率：`make ut`（需要 `cargo-tarpaulin`）。升版本：`make bump VERSION=x.y.z`，会同步 `Cargo.toml`、`Cargo.lock`、安装示例和 CHANGELOG。

## 变更记录

版本变更、破坏性改动和迁移说明见 [CHANGELOG.md](CHANGELOG.md)。

## 许可证

[MIT](LICENSE)
