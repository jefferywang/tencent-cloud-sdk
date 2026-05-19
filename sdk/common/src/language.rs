use std::{fmt::Display, str::FromStr};

use crate::SdkError;

/// 语言(Language)
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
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
    pub fn as_str(&self) -> &str {
        match self {
            Language::ZhCN => "zh-CN",
            Language::EnUS => "en-US",
            Language::Custom(s) => s.as_str(),
        }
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
    type Err = SdkError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        // 大小写不敏感，并兼容下划线写法（例如 `ap_beijing`）。
        let normalized = s.trim().to_ascii_lowercase().replace('_', "-");
        let method = match normalized.as_str() {
            "zh-cn" => Language::ZhCN,
            "en-us" => Language::EnUS,
            _ => Language::Custom(s.trim().to_string()),
        };
        Ok(method)
    }
}

impl TryFrom<&str> for Language {
    type Error = SdkError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl TryFrom<String> for Language {
    type Error = SdkError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl TryFrom<&String> for Language {
    type Error = SdkError;

    fn try_from(value: &String) -> Result<Self, Self::Error> {
        value.as_str().parse()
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

        // try from &str
        assert_eq!(Language::try_from("zh-CN").unwrap(), Language::ZhCN);
        assert_eq!(Language::try_from("en-US").unwrap(), Language::EnUS);
        assert_eq!(
            Language::try_from("zh-TW").unwrap(),
            Language::Custom("zh-TW".to_string())
        );

        // try from String
        assert_eq!(
            Language::try_from("zh-CN".to_string()).unwrap(),
            Language::ZhCN
        );
        assert_eq!(
            Language::try_from("en-US".to_string()).unwrap(),
            Language::EnUS
        );
        assert_eq!(
            Language::try_from("zh-TW".to_string()).unwrap(),
            Language::Custom("zh-TW".to_string())
        );

        // try from &String
        assert_eq!(
            Language::try_from(&"zh-CN".to_string()).unwrap(),
            Language::ZhCN
        );
        assert_eq!(
            Language::try_from(&"en-US".to_string()).unwrap(),
            Language::EnUS
        );
        assert_eq!(
            Language::try_from(&"zh-TW".to_string()).unwrap(),
            Language::Custom("zh-TW".to_string())
        );
    }
}
