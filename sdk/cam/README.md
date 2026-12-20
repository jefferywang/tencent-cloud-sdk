# tencent-cloud-cam

腾讯云 [访问管理 CAM](https://cloud.tencent.com/document/product/598) **策略语法（Policy）** 的强类型 Rust 模型，用于构造、序列化与反序列化 CAM 权限策略 JSON。

本 crate **不发起 HTTP 请求**；常与 `tencent-cloud-sts` 等产品配合，把策略作为请求参数传入。

## 安装

```toml
[dependencies]
tencent-cloud-cam = { path = "sdk/cam" }
serde_json = "1"
```

同时使用多个产品时，也可依赖 `tencent-cloud` 并启用 `cam`。启用门面的 `sts` 时会一并打开 CAM 策略模型。

## 快速开始

```rust
use tencent_cloud_cam::{Effect, Policy, Statement};

let policy = Policy::builder()
    .statement(vec![
        Statement::builder()
            .effect(Effect::Allow)
            .action(vec!["cos:GetObject".to_string()])
            .resource(vec![
                "qcs::cos:ap-beijing:uid/1238423:bucketA-1238423/*".to_string(),
            ])
            .build(),
    ])
    .build();

let json = serde_json::to_string_pretty(&policy).unwrap();
assert!(json.contains("\"version\": \"2.0\""));
```

## 模型总览

| 类型 | 对应策略元素 | 说明 |
|------|--------------|------|
| `Policy` | 顶层策略 | `version` + 一组 `statement` |
| `Statement` | 声明 | 单条授权规则 |
| `Effect` | `effect` | `allow` / `deny` |
| `Principal` | `principal` | 被授权的委托人 |
| `Condition` | `condition` | 生效条件（操作符 → 条件键 → 值） |
| `ConditionOperator` | 条件操作符 | 如 `string_equal`、`ip_equal` |
| `ConditionKey` | 条件键 | 通用 `qcs:` 前缀键 |
| `Value` / `ValueItem` | 条件值 | 标量或数组 |

## 序列化约定

- `Effect` → 小写 `allow` / `deny`
- `ConditionOperator` → `snake_case`（如 `StringEqual` → `string_equal`）
- `ConditionKey` → 带 `qcs:` 前缀（如 `Ip` → `qcs:ip`）
- `Statement` 中 `principal` / `condition` 为 `None` 时不序列化

## 相关文档

- 策略语法：https://cloud.tencent.com/document/product/598/10603
- 条件操作符：https://cloud.tencent.com/document/product/598/10608
- API 文档：https://docs.rs/tencent-cloud-cam
