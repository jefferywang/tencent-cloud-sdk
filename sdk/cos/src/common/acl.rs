use bon::Builder;

use crate::CosOptions;

/// ACL 权限头部选项（Bucket / Object 共用）
///
/// 展开为 `x-cos-acl`、`x-cos-grant-*` 请求头。
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct AclHeaderOptions {
    /// 预定义 ACL。
    ///
    /// 对象侧常见取值：
    /// - `default`: 继承存储桶权限
    /// - `private`: 私有读写
    /// - `public-read`: 公有读私有写
    ///
    /// 存储桶侧常见取值如 `private`、`public-read`。
    #[builder(into)]
    #[cos(header = "x-cos-acl")]
    pub x_cos_acl: Option<String>,

    /// 授予读权限，格式为 `id="[OwnerUin]"`，例如 `id="100000000001"`，
    /// 可使用半角逗号（,）分隔多组被授权者。
    #[builder(into)]
    #[cos(header = "x-cos-grant-read")]
    pub x_cos_grant_read: Option<String>,

    /// 授予写权限，格式同上。
    #[builder(into)]
    #[cos(header = "x-cos-grant-write")]
    pub x_cos_grant_write: Option<String>,

    /// 授予读 ACP 权限，格式同上。
    #[builder(into)]
    #[cos(header = "x-cos-grant-read-acp")]
    pub x_cos_grant_read_acp: Option<String>,

    /// 授予写 ACP 权限，格式同上。
    #[builder(into)]
    #[cos(header = "x-cos-grant-write-acp")]
    pub x_cos_grant_write_acp: Option<String>,

    /// 授予完全控制权限，格式同上。
    #[builder(into)]
    #[cos(header = "x-cos-grant-full-control")]
    pub x_cos_grant_full_control: Option<String>,
}

impl AclHeaderOptions {
    /// 是否未设置任何 ACL 相关请求头
    pub(crate) fn is_empty(&self) -> bool {
        self.x_cos_acl.is_none()
            && self.x_cos_grant_read.is_none()
            && self.x_cos_grant_write.is_none()
            && self.x_cos_grant_read_acp.is_none()
            && self.x_cos_grant_write_acp.is_none()
            && self.x_cos_grant_full_control.is_none()
    }
}
