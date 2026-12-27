//! # 腾讯云访问管理（CAM）策略模型 Rust SDK
//!
//! 本 crate 提供腾讯云 [访问管理 CAM](https://cloud.tencent.com/document/product/598)
//! **策略语法（Policy）**的一套强类型 Rust 模型，用于以类型安全的方式构造、序列化
//! 和反序列化 CAM 权限策略 JSON。
//!
//! 类型设计严格对应官方
//! [策略语法 · 元素参考](https://cloud.tencent.com/document/product/598/10603)：
//! 一个 [`Policy`] 由 `version` 和一组 [`Statement`] 组成，每条 `statement` 又包含
//! [`Principal`]、[`Effect`]、`action`、`resource` 与 [`Condition`] 等元素。
//!
//! ## 快速开始
//!
//! ```
//! use tencent_cloud_cam::{Effect, Policy, Statement};
//!
//! // 允许对指定 COS 存储桶执行 GetObject
//! let policy = Policy::builder()
//!     .statement(vec![
//!         Statement::builder()
//!             .effect(Effect::Allow)
//!             .action(vec!["cos:GetObject".to_string()])
//!             .resource(vec![
//!                 "qcs::cos:ap-beijing:uid/1238423:bucketA-1238423/*".to_string(),
//!             ])
//!             .build(),
//!     ])
//!     .build();
//!
//! let json = policy.to_json().unwrap();
//! assert!(json.contains("\"version\":\"2.0\""));
//! // 用于 STS `Policy` 参数时可直接 URL 编码：
//! let _encoded = policy.to_url_encoded().unwrap();
//! ```
//!
//! ## 带条件（Condition）的策略
//!
//! [`Condition`] 用于表达生效条件，结构是三层嵌套映射：
//! **操作符（[`ConditionOperator`]）→ 条件键（[`ConditionKey`]）→ 条件值（[`Value`]）**。
//! 条件值可以是单个标量或数组，通过 [`Into`] 便捷构造。
//!
//! ```
//! use std::collections::BTreeMap;
//! use tencent_cloud_cam::{Condition, ConditionKey, ConditionOperator, Value};
//!
//! // 仅当来源 IP 命中指定网段时才生效
//! let mut condition: Condition = BTreeMap::new();
//! condition.insert(
//!     ConditionOperator::IpEqual,
//!     BTreeMap::from([(ConditionKey::Ip, Value::from(vec!["10.9.189.79"]))]),
//! );
//!
//! let json = serde_json::to_value(&condition).unwrap();
//! assert_eq!(
//!     json,
//!     serde_json::json!({ "ip_equal": { "qcs:ip": ["10.9.189.79"] } })
//! );
//! ```
//!
//! ## 模型总览
//!
//! | 类型 | 对应策略元素 | 说明 |
//! |---|---|---|
//! | [`Policy`] | 顶层策略 | `version` + 一组 `statement` |
//! | [`Statement`] | 声明 | 单条授权规则 |
//! | [`Effect`] | `effect` | 允许（`allow`）或拒绝（`deny`） |
//! | [`Principal`] | `principal` | 被授权的委托人（QCS 资源六段式） |
//! | [`Condition`] | `condition` | 生效条件，见下 |
//! | [`ConditionOperator`] | 条件操作符 | 见 [条件操作符](https://cloud.tencent.com/document/product/598/10608) |
//! | [`ConditionKey`] | 条件键 | 通用条件键（`qcs:` 前缀） |
//! | [`Value`] / [`ValueItem`] | 条件值 | 标量或标量数组 |
//!
//! ## 序列化约定
//!
//! - [`Effect`] 序列化为小写：`allow` / `deny`
//! - [`ConditionOperator`] 序列化为 `snake_case`，如 `StringEqual` → `string_equal`
//! - [`ConditionKey`] 序列化为带 `qcs:` 前缀的固定名，如 `Ip` → `qcs:ip`
//! - [`Value`] 使用 `#[serde(untagged)]`，单值与数组按内容自适应
//! - [`Statement`] 中的 `principal` / `condition` 为 `None` 时不参与序列化

#![warn(missing_docs)]

mod condition;
mod effect;
mod policy;
mod principal;
mod value;

pub use condition::*;
pub use effect::*;
pub use policy::*;
pub use principal::*;
pub use value::*;
