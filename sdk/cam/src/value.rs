use serde::{Deserialize, Serialize};

/// 条件标量值：字符串或数字。
///
/// 作为 [`Value`] 的元素，对应条件值中的单个标量。字符串常用于 IP/CIDR、ISO8601
/// 时间、标签等；数字用于 `numeric_*` 等数值型条件操作符。
///
/// 序列化使用 `#[serde(untagged)]`，即按底层类型直接产出 JSON 字符串或数字。
/// 各标量类型均可通过 [`From`] / [`Into`] 便捷构造。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ValueItem {
    /// 字符串值（IP、CIDR、ISO8601 时间、标签等）
    String(String),
    /// 有符号整型
    I64(i64),
    /// 无符号整型
    U64(u64),
    /// 浮点型
    F64(f64),
}

/// 条件值（Value）：单个标量，或多个标量组成的数组。
///
/// 用于 [`Condition`](crate::Condition) 中条件键对应的取值，以及
/// [`Principal::qcs`](crate::Principal::qcs)。序列化使用 `#[serde(untagged)]`，
/// [`Single`](Self::Single) 产出标量、[`List`](Self::List) 产出数组。
///
/// # 便捷构造
///
/// 实现了丰富的 [`From`]，可从标量或 `Vec` 直接转换：
///
/// ```
/// use tencent_cloud_cam::Value;
///
/// let single: Value = "10.9.189.79".into();          // 单个字符串
/// let number: Value = 42i64.into();                   // 单个数字
/// let list: Value = vec!["10.9.189.79", "10.9.189.80"].into(); // 字符串数组
/// let nums: Value = vec![1u32, 2, 3].into();          // 数字数组
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Value {
    /// 单个值
    Single(ValueItem),
    /// 值数组
    List(Vec<ValueItem>),
}

/// 为每个标量类型同时实现 `From<T> for ValueItem` 与 `From<T> for Value`。
macro_rules! impl_scalar {
    ($($ty:ty => $variant:ident),+ $(,)?) => {
        $(
            impl From<$ty> for ValueItem {
                fn from(value: $ty) -> Self {
                    Self::$variant(value.into())
                }
            }

            impl From<$ty> for Value {
                fn from(value: $ty) -> Self {
                    Self::Single(value.into())
                }
            }
        )+
    };
}

impl_scalar!(
    &str => String, String => String,
    i8 => I64, i16 => I64, i32 => I64, i64 => I64,
    u8 => U64, u16 => U64, u32 => U64, u64 => U64,
    f32 => F64, f64 => F64,
);

/// 任意可转成 [`ValueItem`] 的元素组成的数组都能转成 [`Value::List`]。
impl<T: Into<ValueItem>> From<Vec<T>> for Value {
    fn from(value: Vec<T>) -> Self {
        Self::List(value.into_iter().map(Into::into).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_value() {
        let value: Value = "test".into();
        assert_eq!(serde_json::to_string(&value).unwrap(), r#""test""#);
        let value: Value = "test".to_string().into();
        assert_eq!(serde_json::to_string(&value).unwrap(), r#""test""#);
        let value = vec!["test"];
        assert_eq!(serde_json::to_string(&value).unwrap(), r#"["test"]"#);
        let value = vec!["test".to_string()];
        assert_eq!(serde_json::to_string(&value).unwrap(), r#"["test"]"#);
        let value = vec!["test", "test"];
        assert_eq!(serde_json::to_string(&value).unwrap(), r#"["test","test"]"#);

        // 整型
        let value: Value = 1i8.into();
        assert_eq!(serde_json::to_string(&value).unwrap(), r#"1"#);
        let value: Value = 1i16.into();
        assert_eq!(serde_json::to_string(&value).unwrap(), r#"1"#);
        let value: Value = 1i32.into();
        assert_eq!(serde_json::to_string(&value).unwrap(), r#"1"#);
        let value: Value = 1i64.into();
        assert_eq!(serde_json::to_string(&value).unwrap(), r#"1"#);
        // 整型 Vec
        let value = vec![1i8, 2i8];
        assert_eq!(serde_json::to_string(&value).unwrap(), r#"[1,2]"#);
        let value = vec![1i16, 2i16];
        assert_eq!(serde_json::to_string(&value).unwrap(), r#"[1,2]"#);
        let value = vec![1i32, 2i32];
        assert_eq!(serde_json::to_string(&value).unwrap(), r#"[1,2]"#);
        let value = vec![1i64, 2i64];
        assert_eq!(serde_json::to_string(&value).unwrap(), r#"[1,2]"#);

        // 无符号整型
        let value: Value = 1u8.into();
        assert_eq!(serde_json::to_string(&value).unwrap(), r#"1"#);
        let value: Value = 1u16.into();
        assert_eq!(serde_json::to_string(&value).unwrap(), r#"1"#);
        let value: Value = 1u32.into();
        assert_eq!(serde_json::to_string(&value).unwrap(), r#"1"#);
        let value: Value = 1u64.into();
        assert_eq!(serde_json::to_string(&value).unwrap(), r#"1"#);
        // 无符号整型 Vec
        let value = vec![1u8, 2u8];
        assert_eq!(serde_json::to_string(&value).unwrap(), r#"[1,2]"#);
        let value = vec![1u16, 2u16];
        assert_eq!(serde_json::to_string(&value).unwrap(), r#"[1,2]"#);
        let value = vec![1u32, 2u32];
        assert_eq!(serde_json::to_string(&value).unwrap(), r#"[1,2]"#);
        let value = vec![1u64, 2u64];
        assert_eq!(serde_json::to_string(&value).unwrap(), r#"[1,2]"#);

        // 浮点型
        let value: Value = 1.5f32.into();
        assert_eq!(serde_json::to_string(&value).unwrap(), r#"1.5"#);
        let value: Value = 1.5f64.into();
        assert_eq!(serde_json::to_string(&value).unwrap(), r#"1.5"#);
        // 浮点型 Vec
        let value = vec![1.5f32, 2.5f32];
        assert_eq!(serde_json::to_string(&value).unwrap(), r#"[1.5,2.5]"#);
        let value = vec![1.5f64, 2.5f64];
        assert_eq!(serde_json::to_string(&value).unwrap(), r#"[1.5,2.5]"#);
    }
}
