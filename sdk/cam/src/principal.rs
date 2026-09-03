use bon::Builder;
use serde::{Deserialize, Serialize};

use crate::Value;

/// 委托人（Principal），描述 [`Statement`](crate::Statement) 授权给谁。
///
/// 仅用于**角色信任策略**和 **COS 存储桶策略**。委托人通过一个或多个 QCS
/// 六段式资源标识给出（如账号 `uin`、用户组 `groupid`）。
///
/// [`qcs`](Self::qcs) 字段类型为 [`Value`]，因此既可以传单个字符串，也可以传字符串数组，
/// 通过 builder 的 `into` 自动转换。
///
/// # 示例
///
/// ```
/// use tencent_cloud_cam::Principal;
///
/// // 单个委托人
/// let p = Principal::builder()
///     .qcs("qcs::cam::uin/1238423:uin/3232")
///     .build();
///
/// // 多个委托人
/// let p = Principal::builder()
///     .qcs(vec![
///         "qcs::cam::uin/1238423:uin/3232",
///         "qcs::cam::uin/1238423:groupid/13",
///     ])
///     .build();
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Builder)]
pub struct Principal {
    /// 委托人的 QCS（QCloud Service）资源标识，单个或多个。
    #[builder(into)]
    pub qcs: Value,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_principal() {
        let principal = Principal::builder()
            .qcs(vec![
                "qcs::cam::uin/1238423:uin/3232",
                "qcs::cam::uin/1238423:groupid/13",
            ])
            .build();
        assert_eq!(
            serde_json::to_string(&principal).unwrap(),
            r#"{"qcs":["qcs::cam::uin/1238423:uin/3232","qcs::cam::uin/1238423:groupid/13"]}"#
        );

        let principal = Principal::builder()
            .qcs("qcs::cam::uin/1238423:groupid/13")
            .build();
        assert_eq!(
            serde_json::to_string(&principal).unwrap(),
            r#"{"qcs":"qcs::cam::uin/1238423:groupid/13"}"#
        );
    }
}
