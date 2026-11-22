//! Rapid RenameObject 类型
//!
//! 官方文档：<https://cloud.tencent.com/document/product/436/139754>

use bon::Builder;

use crate::CosOptions;

/// RenameObject 请求选项（Rapid）
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct ObjectRenameOptions {
    /// 是否禁止覆盖目标路径上的同名文件对象（`x-cos-forbid-overwrite`）
    ///
    /// 仅对文件对象生效；目录对象不支持覆盖。
    #[cos(header = "x-cos-forbid-overwrite")]
    pub forbid_overwrite: Option<bool>,
}
