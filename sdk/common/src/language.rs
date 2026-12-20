use std::convert::Infallible;
use std::fmt::{self, Display};
use std::hash::{Hash, Hasher};
use std::str::FromStr;

use serde::de::{self, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// 语言（Language）
///
/// - `FromStr::Err = Infallible`，并实现 `From<&str>` / `From<String>`。
/// - `PartialEq` / `Eq` / `Hash` 按规范语言字符串比较，因此
///   `Language::Custom("zh-CN".into()) == Language::ZhCN` 且哈希一致。
#[derive(Debug, Clone, Default)]
#[non_exhaustive]
pub enum Language {
    /// 中文(zh-CN)
    #[default]
    ZhCN,

    /// 英文(en-US)
    EnUS,

    /// 自定义，此处主要是规避腾讯云有新增语言，但是无法使用的情况
    Custom(String),
}

impl Language {
    /// 返回语言标识，例如 `zh-CN`、`en-US`。
    pub fn as_str(&self) -> &str {
        match self {
            Language::ZhCN => "zh-CN",
            Language::EnUS => "en-US",
            Language::Custom(s) => s.as_str(),
        }
    }

    fn parse_str(s: &str) -> Self {
        // 大小写不敏感，并兼容下划线写法（例如 `zh_CN`）。
        let normalized = s.trim().to_ascii_lowercase().replace('_', "-");
        match normalized.as_str() {
            "zh-cn" => Language::ZhCN,
            "en-us" => Language::EnUS,
            _ => Language::Custom(s.trim().to_string()),
        }
    }
}

impl PartialEq for Language {
    fn eq(&self, other: &Self) -> bool {
        self.as_str() == other.as_str()
    }
}

impl Eq for Language {}

impl Hash for Language {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.as_str().hash(state);
    }
}

impl Display for Language {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl AsRef<str> for Language {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl FromStr for Language {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self::parse_str(s))
    }
}

impl From<&str> for Language {
    fn from(value: &str) -> Self {
        Self::parse_str(value)
    }
}

impl From<String> for Language {
    fn from(value: String) -> Self {
        Self::parse_str(&value)
    }
}

impl From<&String> for Language {
    fn from(value: &String) -> Self {
        Self::parse_str(value)
    }
}

impl Serialize for Language {
    /// 序列化为扁平的语言标识字符串，如 [`Language::ZhCN`] -> `"zh-CN"`。
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for Language {
    /// 从语言标识字符串反序列化，大小写不敏感、未知标识归入 [`Language::Custom`]。
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct LanguageVisitor;

        impl Visitor<'_> for LanguageVisitor {
            type Value = Language;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a Tencent Cloud language identifier string, e.g. \"zh-CN\"")
            }

            fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
            where
                E: de::Error,
            {
                Ok(Language::parse_str(v))
            }
        }

        deserializer.deserialize_str(LanguageVisitor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_language_as_str() {
        let language = Language::ZhCN;
        assert_eq!(format!("{}", language), "zh-CN");
        assert_eq!(language.as_str(), "zh-CN");
        assert_eq!(language.to_string(), "zh-CN");
        assert_eq!(language.as_ref(), "zh-CN");

        let language = Language::EnUS;
        assert_eq!(format!("{}", language), "en-US");
        assert_eq!(language.as_str(), "en-US");
        assert_eq!(language.to_string(), "en-US");
        assert_eq!(language.as_ref(), "en-US");

        let language = Language::Custom("zh-TW".to_string());
        assert_eq!(format!("{}", language), "zh-TW");
        assert_eq!(language.as_str(), "zh-TW");
        assert_eq!(language.to_string(), "zh-TW");
        assert_eq!(language.as_ref(), "zh-TW");
    }

    #[test]
    fn test_language_from_str() {
        // from_str
        assert_eq!("zh-CN".parse::<Language>().unwrap(), Language::ZhCN);
        assert_eq!("en-US".parse::<Language>().unwrap(), Language::EnUS);
        assert_eq!(
            "zh-TW".parse::<Language>().unwrap(),
            Language::Custom("zh-TW".to_string())
        );

        // from &str / String / &String
        assert_eq!(Language::from("zh-CN"), Language::ZhCN);
        assert_eq!(Language::from("en-US"), Language::EnUS);
        assert_eq!(
            Language::from("zh-TW"),
            Language::Custom("zh-TW".to_string())
        );
        assert_eq!(Language::from("zh-CN".to_string()), Language::ZhCN);
        assert_eq!(Language::from("en-US".to_string()), Language::EnUS);
        assert_eq!(
            Language::from("zh-TW".to_string()),
            Language::Custom("zh-TW".to_string())
        );
        assert_eq!(Language::from(&"zh-CN".to_string()), Language::ZhCN);
        assert_eq!(Language::from(&"en-US".to_string()), Language::EnUS);
        assert_eq!(
            Language::from(&"zh-TW".to_string()),
            Language::Custom("zh-TW".to_string())
        );

        // Custom 与已知变体比较语义一致
        assert_eq!(Language::Custom("zh-CN".to_string()), Language::ZhCN);
        assert_eq!(Language::Custom("en-US".to_string()), Language::EnUS);
    }

    #[test]
    fn serde_round_trip() {
        assert_eq!(
            serde_json::to_string(&Language::ZhCN).unwrap(),
            r#""zh-CN""#
        );
        assert_eq!(
            serde_json::from_str::<Language>(r#""zh-CN""#).unwrap(),
            Language::ZhCN
        );
        assert_eq!(
            serde_json::from_str::<Language>(r#""EN_us""#).unwrap(),
            Language::EnUS
        );
        assert_eq!(
            serde_json::to_string(&Language::Custom("zh-TW".into())).unwrap(),
            r#""zh-TW""#
        );
        assert_eq!(
            serde_json::from_str::<Language>(r#""zh-TW""#).unwrap(),
            Language::Custom("zh-TW".into())
        );
    }
}
