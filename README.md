# tencent-cloud-sdk

腾讯云 Rust SDK workspace。当前版本 `0.1.1`，MSRV `1.88`，edition 2024，许可证 MIT。

JSON 产品走云 API 3.0（TC3-HMAC-SHA256）。COS 走对象存储 XML / REST 协议。公共类型 `Credential`、`CredentialHandle`、`Region`、`SdkError`、`SdkResponse`、`SdkResult` 由 [`tencent-cloud-common`](sdk/common/README.md) 提供；JSON 产品 crate 不重新导出这些类型，业务侧需同时依赖对应产品 crate 与 `tencent-cloud-common`。

## 产品矩阵

| Crate | 路径 | 产品 | 协议 / 版本 | 说明 |
| --- | --- | --- | --- | --- |
| [`tencent-cloud-common`](sdk/common/README.md) | `sdk/common` | 公共内核 | TC3 / HTTP | 凭证、签名、客户端、地域、错误 |
| [`tencent-cloud-cam`](sdk/cam/README.md) | `sdk/cam` | [访问管理 CAM](https://cloud.tencent.com/document/product/598) | 策略 JSON | 只建模 Policy，不发 HTTP |
| [`tencent-cloud-sts`](sdk/sts/README.md) | `sdk/sts` | [安全凭证服务 STS](https://cloud.tencent.com/document/product/1312) | JSON `2018-08-13` | 临时密钥、联合身份；依赖 CAM |
| [`tencent-cloud-cos`](sdk/cos/README.md) | `sdk/cos` | [对象存储 COS](https://cloud.tencent.com/document/product/436) | XML / REST | 可选 CI、向量、批量、客户端加密 |
| [`tencent-cloud-cos-derive`](sdk/cos-derive/README.md) | `sdk/cos-derive` | COS 过程宏 | — | 由 COS 内部使用 |
| [`tencent-cloud-cvm`](sdk/cvm/README.md) | `sdk/cvm` | [云服务器 CVM](https://cloud.tencent.com/document/product/213) | JSON `2017-03-12` | Region 必填 |
| [`tencent-cloud-lighthouse`](sdk/lighthouse/README.md) | `sdk/lighthouse` | [轻量应用服务器](https://cloud.tencent.com/document/product/1207) | JSON `2020-03-24` | Region 必填 |
| [`tencent-cloud-tke`](sdk/tke/README.md) | `sdk/tke` | [容器服务 TKE](https://cloud.tencent.com/document/product/457) | JSON `2018-05-25` | Region 必填 |
| [`tencent-cloud-teo`](sdk/teo/README.md) | `sdk/teo` | [边缘安全加速 EdgeOne](https://cloud.tencent.com/document/product/1552) | JSON `2022-09-01` | Region 可选 |
| [`tencent-cloud-kms`](sdk/kms/README.md) | `sdk/kms` | [密钥管理系统 KMS](https://cloud.tencent.com/document/product/573) | JSON `2019-01-18` | Region 必填 |
| [`tencent-cloud-sms`](sdk/sms/README.md) | `sdk/sms` | [短信 SMS](https://cloud.tencent.com/document/product/382) | JSON `2021-01-11` | 创建 Client 时绑定 Region |
| [`tencent-cloud-captcha`](sdk/captcha/README.md) | `sdk/captcha` | [验证码 Captcha](https://cloud.tencent.com/document/product/1110) | JSON `2019-07-22` | 控制台接口与票据核查 |

各 crate 的安装方式、Region 约定和示例见对应 README。

## 依赖关系

```
tencent-cloud-common
├── tencent-cloud-cvm
├── tencent-cloud-lighthouse
├── tencent-cloud-tke
├── tencent-cloud-teo
├── tencent-cloud-kms
├── tencent-cloud-sms
├── tencent-cloud-captcha
└── tencent-cloud-cos
    ├── tencent-cloud-cos-derive
    └── tencent-cloud-kms          # 仅 crypto-kms / full

tencent-cloud-cam
└── tencent-cloud-sts
    └── tencent-cloud-common
```

- JSON 产品 crate 依赖 `tencent-cloud-common`
- `tencent-cloud-sts` 额外依赖 `tencent-cloud-cam`
- `tencent-cloud-cos` 依赖 `tencent-cloud-common` 与 `tencent-cloud-cos-derive`；启用 `crypto-kms` 或 `full` 时再依赖 `tencent-cloud-kms`
- `tencent-cloud-cam` 不依赖 common，也不发起请求

## 安装

本仓库尚未作为统一门面 crate 发布。按产品分别依赖：

```toml
[dependencies]
tencent-cloud-cvm = "0.1.1"
tencent-cloud-common = "0.1.1"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

本地联调可改用 path：

```toml
[dependencies]
tencent-cloud-cvm = { path = "sdk/cvm" }
tencent-cloud-common = { path = "sdk/common" }
```

默认 TLS 后端是 `rustls`。改用系统 TLS 时：

```toml
tencent-cloud-cvm = { version = "0.1.1", default-features = false, features = ["native-tls"] }
tencent-cloud-common = { version = "0.1.1", default-features = false, features = ["native-tls"] }
```

## 快速开始

```rust,no_run
use tencent_cloud_common::{Credential, Region};
use tencent_cloud_cvm::{Client, DescribeInstancesRequest};

# async fn example() -> tencent_cloud_common::SdkResult<()> {
let credential = Credential::builder()
    .secret_id("AKIDxxxxxxxx")
    .secret_key("xxxxxxxx")
    .build();

let client = Client::new(credential, Region::Guangzhou)?;
let resp = client
    .describe_instances(DescribeInstancesRequest::builder().limit(20u64).build())
    .await?;
println!("RequestId: {}, total={}", resp.request_id, resp.total_count);
# Ok(())
# }
```

凭证也可通过 `Credential::from_env` 或 `load_default_credentials` 加载，详见 [common README](sdk/common/README.md)。

## 开发

```bash
cargo fmt --all
cargo clippy --workspace --all-targets --all-features --tests --benches -- -D warnings
cargo test --workspace --all-targets --all-features
cargo test --workspace --doc
```

文档：`make doc`。覆盖率：`make ut`（需要 `cargo-tarpaulin`）。

## 许可证

[MIT](LICENSE)
