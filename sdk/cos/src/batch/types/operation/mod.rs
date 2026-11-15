//! 批量操作类型

mod copy;
mod delete;
mod restore;
mod tagging;

pub use copy::*;
pub use delete::*;
pub use restore::*;
pub use tagging::*;

use bon::Builder;

/// 批量操作（单个任务只能包含其中一种）
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct Operation {
    /// 批量复制
    #[serde(
        rename = "COSPutObjectCopy",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub put_object_copy: Option<CosPutObjectCopy>,

    /// 批量恢复归档
    #[serde(
        rename = "COSInitiateRestoreObject",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub initiate_restore_object: Option<CosInitiateRestoreObject>,

    /// 批量删除（空节点即可，指定即表示删除）
    #[serde(
        rename = "COSDeleteObject",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub delete_object: Option<CosDeleteObject>,

    /// 批量打标签
    #[serde(
        rename = "COSPutObjectTagging",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub put_object_tagging: Option<CosPutObjectTagging>,
}

impl Operation {
    /// 批量复制操作
    pub fn put_object_copy(copy: CosPutObjectCopy) -> Self {
        Self {
            put_object_copy: Some(copy),
            ..Default::default()
        }
    }

    /// 批量恢复归档操作
    pub fn initiate_restore_object(restore: CosInitiateRestoreObject) -> Self {
        Self {
            initiate_restore_object: Some(restore),
            ..Default::default()
        }
    }

    /// 批量删除操作
    pub fn delete_object() -> Self {
        Self {
            delete_object: Some(CosDeleteObject {}),
            ..Default::default()
        }
    }

    /// 批量打标签操作
    pub fn put_object_tagging(tagging: CosPutObjectTagging) -> Self {
        Self {
            put_object_tagging: Some(tagging),
            ..Default::default()
        }
    }
}
