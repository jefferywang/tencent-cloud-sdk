use std::{fmt::Display, str::FromStr};

use crate::SdkError;

/// 请求协议(Schema)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Schema {
    /// HTTP
    Http,

    /// HTTPS
    #[default]
    Https,
}

impl Schema {
    /// 返回协议字符串：`http` 或 `https`。
    pub fn as_str(&self) -> &'static str {
        match self {
            Schema::Http => "http",
            Schema::Https => "https",
        }
    }
}

impl Display for Schema {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl AsRef<str> for Schema {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl FromStr for Schema {
    type Err = SdkError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        // 大小写不敏感，并兼容下划线写法（例如 `ap_beijing`）。
        let normalized = s.trim().to_ascii_lowercase().replace('_', "-");
        let method = match normalized.as_str() {
            "http" => Schema::Http,
            "https" => Schema::Https,
            _ => {
                return Err(SdkError::ParseSchemaError(s.to_owned()));
            }
        };
        Ok(method)
    }
}

impl TryFrom<&str> for Schema {
    type Error = SdkError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl TryFrom<String> for Schema {
    type Error = SdkError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl TryFrom<&String> for Schema {
    type Error = SdkError;

    fn try_from(value: &String) -> Result<Self, Self::Error> {
        value.as_str().parse()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_schema_as_str() {
        let schema = Schema::Http;
        assert_eq!(format!("{}", schema), "http");
        assert_eq!(schema.as_str(), "http");
        assert_eq!(schema.to_string(), "http");
        assert_eq!(schema.as_ref(), "http");

        let schema = Schema::Https;
        assert_eq!(format!("{}", schema), "https");
        assert_eq!(schema.as_str(), "https");
        assert_eq!(schema.to_string(), "https");
        assert_eq!(schema.as_ref(), "https");
    }

    #[test]
    fn test_schema_from_str() {
        // from_str
        assert_eq!("http".parse::<Schema>().unwrap(), Schema::Http);
        assert_eq!("https".parse::<Schema>().unwrap(), Schema::Https);
        assert_eq!("HTTP".parse::<Schema>().unwrap(), Schema::Http);
        assert_eq!("HTTPS".parse::<Schema>().unwrap(), Schema::Https);
        assert!("invalid".parse::<Schema>().is_err());

        // try from &str
        assert_eq!(Schema::try_from("http").unwrap(), Schema::Http);
        assert_eq!(Schema::try_from("https").unwrap(), Schema::Https);
        assert!(Schema::try_from("invalid").is_err());

        // try from String
        assert_eq!(Schema::try_from("http".to_string()).unwrap(), Schema::Http);
        assert_eq!(
            Schema::try_from("https".to_string()).unwrap(),
            Schema::Https
        );
        assert!(Schema::try_from("invalid".to_string()).is_err());

        // try from &String
        assert_eq!(Schema::try_from(&"http".to_string()).unwrap(), Schema::Http);
        assert_eq!(
            Schema::try_from(&"https".to_string()).unwrap(),
            Schema::Https
        );
        assert!(Schema::try_from(&"invalid".to_string()).is_err());
    }
}
