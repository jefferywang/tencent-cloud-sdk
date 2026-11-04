//! 请求参数校验工具
//!
//! 配置类请求体实现 [`Validate`]，API 方法入口调用 `validate()`；
//! 简单标量参数直接使用本模块的 `ensure_*` helpers。

use std::fmt::Display;
use std::ops::RangeInclusive;

use crate::{CosError, CosResult};

/// 可校验的请求参数 / 配置体
pub trait Validate {
    /// 校验自身；失败时返回 [`CosError::InvalidParameter`]
    fn validate(&self) -> CosResult<()>;
}

/// 字符串非空
#[inline]
pub fn ensure_non_empty_str(value: &str, field: &str) -> CosResult<()> {
    if value.is_empty() {
        return Err(invalid(format!("{field} must not be empty")));
    }
    Ok(())
}

/// 字符串长度落在闭区间内（按字节）
#[inline]
pub fn ensure_str_len(value: &str, range: RangeInclusive<usize>, field: &str) -> CosResult<()> {
    let len = value.len();
    if !range.contains(&len) {
        return Err(invalid(format!(
            "{field} length must be in range {}..={}",
            range.start(),
            range.end()
        )));
    }
    Ok(())
}

/// 字符串最大长度（按字节）
#[inline]
pub fn ensure_max_str_len(value: &str, max: usize, field: &str) -> CosResult<()> {
    if value.len() > max {
        return Err(invalid(format!("{field} length must be <= {max}")));
    }
    Ok(())
}

/// 数值落在闭区间内
#[inline]
pub fn ensure_in_range<T>(value: &T, range: RangeInclusive<T>, field: &str) -> CosResult<()>
where
    T: PartialOrd + Display + Clone,
{
    if !range.contains(value) {
        return Err(invalid(format!(
            "{field} must be in range {}..={}",
            range.start(),
            range.end()
        )));
    }
    Ok(())
}

/// 值必须是允许列表之一
#[inline]
pub fn ensure_one_of(value: &str, allowed: &[&str], field: &str) -> CosResult<()> {
    if !allowed.contains(&value) {
        return Err(invalid(format!(
            "{field} must be {}",
            format_allowed(allowed)
        )));
    }
    Ok(())
}

/// 切片非空（至少一项）
#[inline]
pub fn ensure_non_empty<T>(items: &[T], field: &str) -> CosResult<()> {
    if items.is_empty() {
        return Err(invalid(format!("{field} requires at least one entry")));
    }
    Ok(())
}

/// 切片长度上限
#[inline]
pub fn ensure_max_len<T>(items: &[T], max: usize, field: &str) -> CosResult<()> {
    if items.len() > max {
        return Err(invalid(format!("{field} supports at most {max} entries")));
    }
    Ok(())
}

/// 切片长度落在闭区间内
#[inline]
pub fn ensure_len_range<T>(
    items: &[T],
    range: RangeInclusive<usize>,
    field: &str,
) -> CosResult<()> {
    ensure_non_empty(items, field)?;
    if items.len() > *range.end() {
        return Err(invalid(format!(
            "{field} supports at most {} entries",
            range.end()
        )));
    }
    // 若 range.start() > 1，再检查下界（当前调用方多为 1..=N）
    if items.len() < *range.start() {
        return Err(invalid(format!(
            "{field} requires at least {} entries",
            range.start()
        )));
    }
    Ok(())
}

/// 必填集合非空（错误文案用 `is required`）
#[inline]
pub fn ensure_required_non_empty<T>(items: &[T], field: &str) -> CosResult<()> {
    if items.is_empty() {
        return Err(invalid(format!("{field} is required")));
    }
    Ok(())
}

/// 两个互斥条件恰好一个为 true
#[inline]
pub fn ensure_exclusive(a: bool, b: bool, message: &str) -> CosResult<()> {
    if a == b {
        return Err(invalid(message.to_string()));
    }
    Ok(())
}

fn invalid(message: String) -> CosError {
    CosError::InvalidParameter(message)
}

fn format_allowed(allowed: &[&str]) -> String {
    match allowed {
        [] => "one of the allowed values".into(),
        [only] => (*only).to_string(),
        [a, b] => format!("{a} or {b}"),
        _ => {
            let (last, rest) = allowed.split_last().unwrap();
            format!("{} or {last}", rest.join(", "))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ensure_helpers() {
        assert!(ensure_non_empty_str("x", "f").is_ok());
        assert!(ensure_non_empty_str("", "f").is_err());

        assert!(ensure_str_len("abcd", 1..=64, "token").is_ok());
        assert!(ensure_str_len("", 1..=64, "token").is_err());

        assert!(ensure_max_str_len("hi", 256, "reason").is_ok());
        assert!(ensure_max_str_len(&"x".repeat(257), 256, "reason").is_err());

        assert!(ensure_in_range(&50u32, 1..=100, "n").is_ok());
        assert!(ensure_in_range(&0u32, 1..=100, "n").is_err());

        assert!(ensure_one_of("Enabled", &["Enabled", "Disabled"], "Status").is_ok());
        let err = ensure_one_of("Maybe", &["Enabled", "Disabled"], "Status").unwrap_err();
        assert!(err.to_string().contains("Enabled or Disabled"));

        assert!(ensure_non_empty(&[1], "items").is_ok());
        assert!(ensure_non_empty::<i32>(&[], "items").is_err());

        assert!(ensure_max_len(&[1, 2], 2, "items").is_ok());
        assert!(ensure_max_len(&[1, 2, 3], 2, "items").is_err());

        assert!(ensure_len_range(&[1], 1..=2, "items").is_ok());
        assert!(ensure_len_range::<i32>(&[], 1..=2, "items").is_err());
        assert!(ensure_len_range(&[1, 2, 3], 1..=2, "items").is_err());

        assert!(ensure_exclusive(true, false, "xor").is_ok());
        assert!(ensure_exclusive(true, true, "xor").is_err());
        assert!(ensure_exclusive(false, false, "xor").is_err());
    }
}
