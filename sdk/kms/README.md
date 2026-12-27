# tencent-cloud-kms

腾讯云 [密钥管理系统 KMS](https://cloud.tencent.com/document/product/573) Rust SDK。

当前封装：请求结构见 <https://cloud.tencent.com/document/product/573/34405>；覆盖 CMK 生命周期、DataKey、加解密（含后量子）、轮换、服务状态与地域。

## 安装

```toml
[dependencies]
tencent-cloud-kms = "0.1.1"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

本 crate 重新导出 `Credential`、`HttpClient`、`Region`、`SdkError` 等公共类型，与 `tencent-cloud-common` 中的定义是同一类型。只使用本产品时无需再单独依赖 common。同时使用多个产品时，可依赖 `tencent-cloud` 并启用 `kms`。推荐使用 `KmsClient`；`Client` 是同一类型的原名称。

### Feature Flags

| Feature | 默认 | 说明 |
|---------|------|------|
| `rustls` | 是 | 使用 `rustls` 作为 TLS 后端 |
| `native-tls` | 否 | 使用系统原生 TLS 后端。与 `rustls` 互斥，启用时需配合 `default-features = false` |
| `tracing` | 否 | 透传 common：在请求发送链路输出脱敏后的 span / 事件；需自行初始化 subscriber |
| `reqwest` | 否 | 打开 `HttpClient::from_reqwest`，允许注入已有 `reqwest::Client` |

## 快速开始

```rust,no_run
use tencent_cloud_kms::{KmsClient, Credential, GenerateRandomRequest, Region};

# async fn example() -> tencent_cloud_kms::SdkResult<()> {
let credential = Credential::builder()
    .secret_id("AKIDxxxxxxxx")
    .secret_key("xxxxxxxx")
    .build();

let client = KmsClient::new(credential, Region::Guangzhou)?;
let resp = client
    .generate_random(GenerateRandomRequest::builder().number_of_bytes(16).build())
    .await?;
println!("{}", resp.plaintext);
# Ok(())
# }
```

CMK 按地域隔离，创建客户端时必须传入 `Region`。默认接入 `kms.tencentcloudapi.com`（就近、非金融区）；金融区请用 `KmsClient::new_with_region`。

## 能力清单

| 能力 | 方法 |
|------|------|
| 随机数生成 | `generate_random` |
| 绑定 / 解绑 CMK 与云资源 | `bind_cloud_resource` / `unbind_cloud_resource` |
| 数据密钥导入 / 列表 / 详情 | `import_data_key` / `list_data_keys` / `list_data_key_detail` / `describe_data_key` / `describe_data_keys` |
| 数据密钥明文 / 密文 | `get_data_key_plaintext` / `get_data_key_ciphertext_blob` |
| 数据密钥启用 / 禁用 | `enable_data_key` / `enable_data_keys` / `disable_data_key` / `disable_data_keys` |
| 数据密钥名称 / 描述 / 删除计划 | `update_data_key_name` / `update_data_key_description` / `schedule_data_key_deletion` / `cancel_data_key_deletion` |
| 外部密钥材料 | `get_parameters_for_import` / `import_key_material` / `delete_imported_key_material` |
| CMK 创建 / 查询 / 列表 | `create_key` / `describe_key` / `describe_keys` / `list_keys` / `list_key_detail` |
| CMK 启用 / 禁用 / 归档 | `enable_key` / `enable_keys` / `disable_key` / `disable_keys` / `archive_key` / `cancel_key_archive` |
| CMK 计划删除 | `schedule_key_deletion` / `cancel_key_deletion` |
| CMK 描述 / 别名 | `update_key_description` / `update_alias` |
| 密钥轮换 | `enable_key_rotation` / `disable_key_rotation` / `get_key_rotation_status` / `rotate_key` |
| 加解密 / 生成 DataKey | `encrypt` / `decrypt` / `generate_data_key` / `re_encrypt`（明文可用 `from_plaintext_bytes` / `plaintext_bytes`） |
| 后量子加解密 | `post_quantum_crypto_encrypt` / `post_quantum_crypto_decrypt` |
| 非对称签名 / 验签 / 公钥 | `sign_by_asymmetric_key` / `verify_by_asymmetric_key` / `get_public_key` |
| 非对称解密 | `asymmetric_sm2_decrypt` / `asymmetric_rsa_decrypt` |
| 后量子签名 / 验签 | `post_quantum_crypto_sign` / `post_quantum_crypto_verify` |
| 白盒密钥 | `create_white_box_key` / `delete_white_box_key` / `enable_white_box_key` / `enable_white_box_keys` / `disable_white_box_key` / `disable_white_box_keys` / `encrypt_by_white_box` / `describe_white_box_key` / `describe_white_box_key_details` / `describe_white_box_decrypt_key` / `describe_white_box_service_status` |
| 白盒设备指纹 | `overwrite_white_box_device_fingerprints` / `describe_white_box_device_fingerprints` |
| 开通实例 / 服务状态 / 算法 / 地域 | `create_kms_instance` / `get_service_status` / `list_algorithms` / `get_regions` |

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
| `SdkError::InvalidParameter` | 本地参数校验失败，请求未发往服务端 |

创建客户端时，非法接入域名返回 `SdkError::InvalidEndpoint`。
可用 `SdkError::request_id()` 取出已知 `RequestId`，用于工单排查。

## 相关文档

- 产品文档：https://cloud.tencent.com/document/product/573
- API 文档：https://docs.rs/tencent-cloud-kms
