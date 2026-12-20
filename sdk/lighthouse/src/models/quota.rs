//! 配额相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// `DescribeGeneralResourceQuotasRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/55534>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeGeneralResourceQuotasRequest {
    /// 资源名列表，可取值: – GENERAL_BUNDLE_INSTANCE 通用型套餐实例 – STORAGE_BUNDLE_INSTANCE 存储型套餐实例 –
    /// ENTERPRISE_BUNDLE_INSTANCE 企业型套餐实例 – EXCLUSIVE_BUNDLE_INSTANCE 专属型套餐实例 – BEFAST_BUNDLE_INSTANCE
    /// 蜂驰型套餐实例 – STARTER_BUNDLE_INSTANCE 入门型套餐实例 – HK_EXCLUSIVE_BUNDLE_INSTANCE 中国香港专属型套餐实例 –
    /// CAREFREE_BUNDLE_INSTANCE 无忧型套餐实例 – EXCLUSIVE_BUNDLE_02_INSTANCE 境外专属Ⅱ型 –
    /// NEWCOMER_BUNDLE_INSTANCE 新客专享型 – GAME_PORTAL_BUNDLE_INSTANCE 游戏专区实例 – ECONOMY_BUNDLE_INSTANCE
    /// 经济型套餐实例 – BUDGET_BUNDLE_INSTANCE 特惠型套餐实例 – RAZOR_SPEED_BUNDLE_INSTANCE 锐驰套餐实例 –
    /// BANDWIDTH_BUNDLE_INSTANCE 带宽型套餐实例 – USER_KEY_PAIR 密钥对 – SNAPSHOT 快照 – BLUEPRINT 自定义镜像 –
    /// FREE_BLUEPRINT 免费自定义镜像 – DATA_DISK 数据盘
    #[builder(into)]
    pub resource_names: Vec<String>,
}

/// `DescribeGeneralResourceQuotasResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/55534>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeGeneralResourceQuotasResponse {
    /// 通用资源配额详细信息列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub general_resource_quota_set: Vec<GeneralResourceQuota>,
}

/// 描述通用资源配额信息。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct GeneralResourceQuota {
    /// 资源名称。
    pub resource_name: Option<String>,
    /// 资源当前可用数量。
    pub resource_quota_available: Option<i64>,
    /// 资源总数量。
    pub resource_quota_total: Option<i64>,
}
