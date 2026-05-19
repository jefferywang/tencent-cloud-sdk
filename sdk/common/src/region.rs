use std::fmt::Display;
use std::str::FromStr;

use crate::SdkError;

/// 腾讯云地域(Region)
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Region {
    /// 曼谷
    Bangkok,
    /// 北京
    Beijing,
    /// 成都
    Chengdu,
    /// 重庆
    Chongqing,
    /// 广州
    Guangzhou,
    /// 广州Open
    GuangzhouOpen,
    /// 中国香港
    HongKong,
    /// 雅加达
    Jakarta,
    /// 孟买
    Mumbai,
    /// 首尔
    Seoul,
    /// 上海
    Shanghai,
    /// 南京
    Nanjing,
    /// 上海金融
    ShanghaiFSI,
    /// 深圳金融
    ShenzhenFSI,
    /// 新加坡
    Singapore,
    /// 东京
    Tokyo,
    /// 法兰克福
    Frankfurt,
    /// 莫斯科
    Moscow,
    /// 弗吉尼亚，阿什本
    Ashburn,
    /// 硅谷
    SiliconValley,
    /// 多伦多
    Toronto,
    /// 圣保罗
    SaoPaulo,
    /// 自定义，此处主要是规避腾讯云有新增区域，但是无法使用的情况
    Custom(String),
}

impl Region {
    /// 返回该地域对应的腾讯云 API 标识字符串，例如 `ap-beijing`。
    pub fn as_str(&self) -> &str {
        match self {
            Region::Bangkok => "ap-bangkok",
            Region::Beijing => "ap-beijing",
            Region::Chengdu => "ap-chengdu",
            Region::Chongqing => "ap-chongqing",
            Region::Guangzhou => "ap-guangzhou",
            Region::GuangzhouOpen => "ap-guangzhou-open",
            Region::HongKong => "ap-hongkong",
            Region::Jakarta => "ap-jakarta",
            Region::Mumbai => "ap-mumbai",
            Region::Seoul => "ap-seoul",
            Region::Shanghai => "ap-shanghai",
            Region::Nanjing => "ap-nanjing",
            Region::ShanghaiFSI => "ap-shanghai-fsi",
            Region::ShenzhenFSI => "ap-shenzhen-fsi",
            Region::Singapore => "ap-singapore",
            Region::Tokyo => "ap-tokyo",
            Region::Frankfurt => "eu-frankfurt",
            Region::Moscow => "eu-moscow",
            Region::Ashburn => "na-ashburn",
            Region::SiliconValley => "na-siliconvalley",
            Region::Toronto => "na-toronto",
            Region::SaoPaulo => "sa-saopaulo",
            Region::Custom(s) => s,
        }
    }
}

impl Display for Region {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl AsRef<str> for Region {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl FromStr for Region {
    type Err = SdkError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        // 大小写不敏感，并兼容下划线写法（例如 `ap_beijing`）。
        let normalized = s.trim().to_ascii_lowercase().replace('_', "-");
        let region = match normalized.as_str() {
            "ap-bangkok" => Region::Bangkok,
            "ap-beijing" => Region::Beijing,
            "ap-chengdu" => Region::Chengdu,
            "ap-chongqing" => Region::Chongqing,
            "ap-guangzhou" => Region::Guangzhou,
            "ap-guangzhou-open" => Region::GuangzhouOpen,
            "ap-hongkong" => Region::HongKong,
            "ap-jakarta" => Region::Jakarta,
            "ap-mumbai" => Region::Mumbai,
            "ap-seoul" => Region::Seoul,
            "ap-shanghai" => Region::Shanghai,
            "ap-nanjing" => Region::Nanjing,
            "ap-shanghai-fsi" => Region::ShanghaiFSI,
            "ap-shenzhen-fsi" => Region::ShenzhenFSI,
            "ap-singapore" => Region::Singapore,
            "ap-tokyo" => Region::Tokyo,
            "eu-frankfurt" => Region::Frankfurt,
            "eu-moscow" => Region::Moscow,
            "na-ashburn" => Region::Ashburn,
            "na-siliconvalley" => Region::SiliconValley,
            "na-toronto" => Region::Toronto,
            "sa-saopaulo" => Region::SaoPaulo,
            _ => Region::Custom(s.trim().to_string()),
        };
        Ok(region)
    }
}

impl TryFrom<&str> for Region {
    type Error = SdkError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl TryFrom<String> for Region {
    type Error = SdkError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl TryFrom<&String> for Region {
    type Error = SdkError;

    fn try_from(value: &String) -> Result<Self, Self::Error> {
        value.as_str().parse()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_from_str() {
        assert_eq!(Region::from_str("ap-beijing").unwrap(), Region::Beijing);
        assert_eq!("ap-shanghai".parse::<Region>().unwrap(), Region::Shanghai);
    }

    #[test]
    fn parse_case_insensitive_and_trim() {
        assert_eq!("  AP-Beijing  ".parse::<Region>().unwrap(), Region::Beijing);
        assert_eq!("ap_beijing".parse::<Region>().unwrap(), Region::Beijing);
    }

    #[test]
    fn try_from_string_and_str() {
        let owned = String::from("ap-guangzhou");
        assert_eq!(Region::try_from(owned.clone()).unwrap(), Region::Guangzhou);
        assert_eq!(Region::try_from(&owned).unwrap(), Region::Guangzhou);
        assert_eq!(Region::try_from("ap-guangzhou").unwrap(), Region::Guangzhou);
    }

    #[test]
    fn parse_unknown_falls_back_to_custom() {
        let region: Region = "ap-mars".parse().unwrap();
        assert_eq!(region, Region::Custom("ap-mars".to_string()));
        assert_eq!(region.as_str(), "ap-mars");
        assert_eq!(region.to_string(), "ap-mars");
        assert_eq!(region.as_ref(), "ap-mars");
    }

    #[test]
    fn display_round_trip() {
        for region in [
            Region::Bangkok,
            Region::Beijing,
            Region::Chengdu,
            Region::Chongqing,
            Region::Guangzhou,
            Region::GuangzhouOpen,
            Region::HongKong,
            Region::Jakarta,
            Region::Mumbai,
            Region::Seoul,
            Region::Shanghai,
            Region::Nanjing,
            Region::ShanghaiFSI,
            Region::ShenzhenFSI,
            Region::Singapore,
            Region::Tokyo,
            Region::Frankfurt,
            Region::Moscow,
            Region::Ashburn,
            Region::SiliconValley,
            Region::Toronto,
            Region::SaoPaulo,
        ] {
            let s = region.to_string();
            assert_eq!(s.parse::<Region>().unwrap(), region);
        }
    }
}
