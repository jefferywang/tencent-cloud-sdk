//! 请求本地参数校验（在发往服务端前拦截明显非法值）。

use tencent_cloud_common::{SdkError, SdkResult};

use crate::{
    CreateKeyRequest, CreateWhiteBoxKeyRequest, GenerateDataKeyRequest, GenerateRandomRequest,
    ScheduleDataKeyDeletionRequest, ScheduleKeyDeletionRequest, UpdateAliasRequest,
};

fn invalid(field: &str, message: impl Into<String>) -> SdkError {
    SdkError::InvalidParameter {
        field: field.into(),
        message: message.into(),
    }
}

/// `NumberOfBytes`：区间 `[1, 1024]`。
pub fn ensure_number_of_bytes(n: i64) -> SdkResult<()> {
    if (1..=1024).contains(&n) {
        Ok(())
    } else {
        Err(invalid(
            "NumberOfBytes",
            format!("must be in [1, 1024], got {n}"),
        ))
    }
}

/// `PendingWindowInDays`：区间 `[7, 30]`。
pub fn ensure_pending_window_in_days(n: i64) -> SdkResult<()> {
    if (7..=30).contains(&n) {
        Ok(())
    } else {
        Err(invalid(
            "PendingWindowInDays",
            format!("must be in [7, 30], got {n}"),
        ))
    }
}

/// 别名：1–60 个字符，字母数字 `-` `_`，首字符须为字母或数字。
pub fn ensure_alias(alias: &str) -> SdkResult<()> {
    let chars: Vec<char> = alias.chars().collect();
    if !(1..=60).contains(&chars.len()) {
        return Err(invalid(
            "Alias",
            format!("length must be in [1, 60], got {}", chars.len()),
        ));
    }
    let Some(first) = chars.first() else {
        return Err(invalid("Alias", "must not be empty"));
    };
    if !first.is_ascii_alphanumeric() {
        return Err(invalid(
            "Alias",
            "first character must be a letter or digit",
        ));
    }
    if !chars
        .iter()
        .all(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
    {
        return Err(invalid(
            "Alias",
            "only letters, digits, '-' and '_' are allowed",
        ));
    }
    Ok(())
}

impl GenerateRandomRequest {
    /// 校验 `NumberOfBytes` ∈ `[1, 1024]`。
    pub fn validate(&self) -> SdkResult<()> {
        ensure_number_of_bytes(self.number_of_bytes)
    }
}

impl GenerateDataKeyRequest {
    /// 若填写 `NumberOfBytes`，校验其 ∈ `[1, 1024]`。
    pub fn validate(&self) -> SdkResult<()> {
        if let Some(n) = self.number_of_bytes {
            ensure_number_of_bytes(n)?;
        }
        Ok(())
    }
}

impl ScheduleDataKeyDeletionRequest {
    /// 校验 `PendingWindowInDays` ∈ `[7, 30]`。
    pub fn validate(&self) -> SdkResult<()> {
        ensure_pending_window_in_days(self.pending_window_in_days)
    }
}

impl ScheduleKeyDeletionRequest {
    /// 校验 `PendingWindowInDays` ∈ `[7, 30]`。
    pub fn validate(&self) -> SdkResult<()> {
        ensure_pending_window_in_days(self.pending_window_in_days)
    }
}

impl UpdateAliasRequest {
    /// 校验别名格式。
    pub fn validate(&self) -> SdkResult<()> {
        ensure_alias(&self.alias)
    }
}

impl CreateKeyRequest {
    /// 校验别名格式。
    pub fn validate(&self) -> SdkResult<()> {
        ensure_alias(&self.alias)
    }
}

impl CreateWhiteBoxKeyRequest {
    /// 校验别名格式。
    pub fn validate(&self) -> SdkResult<()> {
        ensure_alias(&self.alias)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn number_of_bytes_bounds() {
        assert!(ensure_number_of_bytes(1).is_ok());
        assert!(ensure_number_of_bytes(1024).is_ok());
        assert!(ensure_number_of_bytes(0).is_err());
        assert!(ensure_number_of_bytes(1025).is_err());
    }

    #[test]
    fn pending_window_bounds() {
        assert!(ensure_pending_window_in_days(7).is_ok());
        assert!(ensure_pending_window_in_days(30).is_ok());
        assert!(ensure_pending_window_in_days(6).is_err());
        assert!(ensure_pending_window_in_days(31).is_err());
    }

    #[test]
    fn alias_rules() {
        assert!(ensure_alias("a").is_ok());
        assert!(ensure_alias("test8-lzc").is_ok());
        assert!(ensure_alias("").is_err());
        assert!(ensure_alias(&"a".repeat(61)).is_err());
        assert!(ensure_alias("-bad").is_err());
        assert!(ensure_alias("bad!").is_err());
    }
}
