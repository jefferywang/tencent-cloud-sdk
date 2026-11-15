use bon::Builder;
use tencent_cloud_cos_derive::CosOptions;
use tencent_cloud_cos_derive::FromHttpResponse;

use crate::{AclHeaderOptions, service::Owner};

/// 用于 [`Grantee::group`] 的 `URI`。
pub const ACL_GROUP_ALL_USERS: &str = "http://cam.qcloud.com/groups/global/AllUsers";

/// 预设用户组：已认证用户
///
/// 用于 [`Grantee::group`] 的 `URI`。
pub const ACL_GROUP_AUTHENTICATED_USERS: &str =
    "http://cam.qcloud.com/groups/global/AuthenticatedUsers";

/// ACL 策略（Object / Bucket ACL 共用 XML 体）
///
/// 官方文档：
/// - GET Object：<https://cloud.tencent.com/document/product/436/7744>
/// - PUT Object：<https://cloud.tencent.com/document/product/436/7748>
/// - GET Bucket：<https://cloud.tencent.com/document/product/436/7733>
/// - PUT Bucket：<https://cloud.tencent.com/document/product/436/7737>
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "AccessControlPolicy")]
pub struct AccessControlPolicy {
    /// 持有者信息
    #[serde(rename = "Owner", default)]
    pub owner: Owner,

    /// 授权列表
    #[serde(rename = "AccessControlList", default)]
    pub access_control_list: AccessControlList,
}

/// 授权列表容器
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AccessControlList {
    /// 单条授权（最多 100 条）
    #[serde(rename = "Grant", default)]
    pub grants: Vec<Grant>,
}

/// 单条 ACL 授权
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct Grant {
    /// 被授权者
    #[serde(rename = "Grantee")]
    pub grantee: Grantee,

    /// 权限，例如 `READ`、`WRITE`、`READ_ACP`、`WRITE_ACP`、`FULL_CONTROL`
    #[builder(into)]
    #[serde(rename = "Permission")]
    pub permission: String,
}

/// 被授权者（`xsi:type` 为 `Group` 或 `CanonicalUser`）
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct Grantee {
    /// XML 命名空间，序列化时一般为
    /// `http://www.w3.org/2001/XMLSchema-instance`
    #[builder(into)]
    #[serde(
        rename = "@xmlns:xsi",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub xmlns_xsi: Option<String>,

    /// `Group` 或 `CanonicalUser`
    ///
    /// 反序列化时 quick-xml 使用属性 local name（`@type`）；
    /// 序列化时写出 `xsi:type` 以符合 COS 请求格式。
    #[builder(into)]
    #[serde(
        rename = "@xsi:type",
        alias = "@type",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub xsi_type: Option<String>,

    /// 预设用户组 URI（`xsi:type = Group` 时使用）
    #[builder(into)]
    #[serde(rename = "URI", default, skip_serializing_if = "Option::is_none")]
    pub uri: Option<String>,

    /// 被授权者完整 ID（`xsi:type = CanonicalUser` 时使用）
    #[builder(into)]
    #[serde(rename = "ID", default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,

    /// 被授权者显示名（响应中常见；请求时可选）
    #[builder(into)]
    #[serde(
        rename = "DisplayName",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 显示名称
    pub display_name: Option<String>,
}

impl Grantee {
    /// 构造预设用户组被授权者（`xsi:type = Group`）
    pub fn group(uri: impl Into<String>) -> Self {
        Self {
            xmlns_xsi: Some("http://www.w3.org/2001/XMLSchema-instance".into()),
            xsi_type: Some("Group".into()),
            uri: Some(uri.into()),
            id: None,
            display_name: None,
        }
    }

    /// 构造主账号 / 用户被授权者（`xsi:type = CanonicalUser`）
    pub fn canonical_user(id: impl Into<String>, display_name: Option<String>) -> Self {
        Self {
            xmlns_xsi: Some("http://www.w3.org/2001/XMLSchema-instance".into()),
            xsi_type: Some("CanonicalUser".into()),
            uri: None,
            id: Some(id.into()),
            display_name,
        }
    }
}

/// PUT Object ACL 请求选项
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/7748>
///
/// 通过请求头（[`acl`](Self::acl)）或请求体（[`access_control_policy`](Self::access_control_policy)）
/// 设置 ACL，**二者只能选其一**。
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct ObjectPutAclOptions {
    /// 通过 `x-cos-acl` / `x-cos-grant-*` 请求头设置 ACL
    #[cos(flatten)]
    pub acl: Option<AclHeaderOptions>,

    /// 通过 XML 请求体设置完整 ACL 策略
    #[cos(body = "xml")]
    pub access_control_policy: Option<AccessControlPolicy>,
}
