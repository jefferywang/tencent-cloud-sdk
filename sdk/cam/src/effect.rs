use serde::{Deserialize, Serialize};

/// 声明的效力（Effect），决定 [`Statement`](crate::Statement) 是授予还是拒绝权限。
///
/// 序列化为小写字符串：[`Allow`](Self::Allow) → `"allow"`，
/// [`Deny`](Self::Deny) → `"deny"`。
///
/// 在权限判定中，**显式拒绝（`deny`）的优先级高于允许（`allow`）**。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Effect {
    /// 允许该声明描述的操作。
    Allow,
    /// 拒绝该声明描述的操作。
    Deny,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_effect() {
        assert_eq!(serde_json::to_string(&Effect::Allow).unwrap(), r#""allow""#);
        assert_eq!(serde_json::to_string(&Effect::Deny).unwrap(), r#""deny""#);
    }
}
