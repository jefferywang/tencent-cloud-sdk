use std::{fmt::Display, str::FromStr};

use crate::SdkError;

/// 签名方法(Sign Method)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum SignMethod {
    /// TC3-HMAC-SHA256
    #[default]
    Tc3HmacSha256,
}

impl SignMethod {
    /// 返回签名算法名，当前为 `TC3-HMAC-SHA256`。
    pub fn as_str(&self) -> &'static str {
        match self {
            SignMethod::Tc3HmacSha256 => "TC3-HMAC-SHA256",
        }
    }
}

impl Display for SignMethod {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl AsRef<str> for SignMethod {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl FromStr for SignMethod {
    type Err = SdkError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        // 大小写不敏感，并兼容下划线写法（例如 `ap_beijing`）。
        let normalized = s.trim().to_ascii_lowercase().replace('_', "-");
        let method = match normalized.as_str() {
            "tc3-hmac-sha256" => SignMethod::Tc3HmacSha256,
            _ => {
                return Err(SdkError::ParseSignMethodError(s.to_owned()));
            }
        };
        Ok(method)
    }
}

impl TryFrom<&str> for SignMethod {
    type Error = SdkError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl TryFrom<String> for SignMethod {
    type Error = SdkError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl TryFrom<&String> for SignMethod {
    type Error = SdkError;

    fn try_from(value: &String) -> Result<Self, Self::Error> {
        value.as_str().parse()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sign_method_as_str() {
        let sign_method = SignMethod::Tc3HmacSha256;
        assert_eq!(format!("{}", sign_method), "TC3-HMAC-SHA256");
        assert_eq!(sign_method.as_str(), "TC3-HMAC-SHA256");
        assert_eq!(sign_method.to_string(), "TC3-HMAC-SHA256");
        assert_eq!(sign_method.as_ref(), "TC3-HMAC-SHA256");
    }

    #[test]
    fn test_sign_method_from_str() {
        assert_eq!(
            "TC3-HMAC-SHA256".parse::<SignMethod>().unwrap(),
            SignMethod::Tc3HmacSha256
        );
        assert!("invalid".parse::<SignMethod>().is_err());

        // try from &str
        assert_eq!(
            SignMethod::try_from("TC3-HMAC-SHA256").unwrap(),
            SignMethod::Tc3HmacSha256
        );
        assert!(SignMethod::try_from("invalid").is_err());

        // try from String
        assert_eq!(
            SignMethod::try_from("TC3-HMAC-SHA256".to_string()).unwrap(),
            SignMethod::Tc3HmacSha256
        );
        assert!(SignMethod::try_from("invalid".to_string()).is_err());

        // try from &String
        assert_eq!(
            SignMethod::try_from(&"TC3-HMAC-SHA256".to_string()).unwrap(),
            SignMethod::Tc3HmacSha256
        );
        assert!(SignMethod::try_from(&"invalid".to_string()).is_err());
    }
}
