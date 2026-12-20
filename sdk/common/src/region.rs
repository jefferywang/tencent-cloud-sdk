use std::fmt::{self, Display};
use std::hash::{Hash, Hasher};
use std::str::FromStr;

use serde::de::{self, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::{SdkError, SdkResult};

/// 腾讯云地域（Region）
///
/// 统一覆盖云 API（TC3）与 COS 公有云/金融云地域。
/// 未在枚举中列出的地域可用 [`Region::Custom`] 承载任意标识。
///
/// - `FromStr` 会去掉首尾空白、转小写，并把 `_` 换成 `-`；空字符串返回错误。
/// - 仍实现 `From<&str>` / `From<String>`，便于已知合法标识的转换。
/// - `PartialEq` / `Eq` / `Hash` 按规范地域字符串比较，因此
///   `Region::Custom("ap-beijing".into()) == Region::Beijing` 且哈希一致。
#[derive(Debug, Clone, Default)]
#[non_exhaustive]
pub enum Region {
    /// 曼谷（`ap-bangkok`）
    Bangkok,
    /// 北京（`ap-beijing`）
    Beijing,
    /// 北京一区（`ap-beijing-1`，已售罄）
    Beijing1,
    /// 北京金融（`ap-beijing-fsi`）
    BeijingFSI,
    /// 成都（`ap-chengdu`）
    Chengdu,
    /// 重庆（`ap-chongqing`）
    Chongqing,
    /// 广州（`ap-guangzhou`）
    #[default]
    Guangzhou,
    /// 广州 Open（`ap-guangzhou-open`）
    GuangzhouOpen,
    /// 中国香港（`ap-hongkong`）
    HongKong,
    /// 雅加达（`ap-jakarta`）
    Jakarta,
    /// 孟买（`ap-mumbai`）
    Mumbai,
    /// 南京（`ap-nanjing`）
    Nanjing,
    /// 首尔（`ap-seoul`）
    Seoul,
    /// 上海（`ap-shanghai`）
    Shanghai,
    /// 上海金融（`ap-shanghai-fsi`）
    ShanghaiFSI,
    /// 深圳金融（`ap-shenzhen-fsi`）
    ShenzhenFSI,
    /// 新加坡（`ap-singapore`）
    Singapore,
    /// 东京（`ap-tokyo`）
    Tokyo,
    /// 利雅得（`me-saudi-arabia`）
    SaudiArabia,
    /// 法兰克福（`eu-frankfurt`）
    Frankfurt,
    /// 莫斯科（`eu-moscow`）
    Moscow,
    /// 弗吉尼亚 / 阿什本（`na-ashburn`）
    Ashburn,
    /// 硅谷（`na-siliconvalley`）
    SiliconValley,
    /// 多伦多（`na-toronto`）
    Toronto,
    /// 圣保罗（`sa-saopaulo`）
    SaoPaulo,
    /// 自定义地域（规避腾讯云新增区域时无法使用的问题）
    Custom(String),
}

impl Region {
    /// 返回该地域对应的腾讯云 API / COS 标识字符串，例如 `ap-beijing`。
    pub fn as_str(&self) -> &str {
        match self {
            Region::Bangkok => "ap-bangkok",
            Region::Beijing => "ap-beijing",
            Region::Beijing1 => "ap-beijing-1",
            Region::BeijingFSI => "ap-beijing-fsi",
            Region::Chengdu => "ap-chengdu",
            Region::Chongqing => "ap-chongqing",
            Region::Guangzhou => "ap-guangzhou",
            Region::GuangzhouOpen => "ap-guangzhou-open",
            Region::HongKong => "ap-hongkong",
            Region::Jakarta => "ap-jakarta",
            Region::Mumbai => "ap-mumbai",
            Region::Nanjing => "ap-nanjing",
            Region::Seoul => "ap-seoul",
            Region::Shanghai => "ap-shanghai",
            Region::ShanghaiFSI => "ap-shanghai-fsi",
            Region::ShenzhenFSI => "ap-shenzhen-fsi",
            Region::Singapore => "ap-singapore",
            Region::Tokyo => "ap-tokyo",
            Region::SaudiArabia => "me-saudi-arabia",
            Region::Frankfurt => "eu-frankfurt",
            Region::Moscow => "eu-moscow",
            Region::Ashburn => "na-ashburn",
            Region::SiliconValley => "na-siliconvalley",
            Region::Toronto => "na-toronto",
            Region::SaoPaulo => "sa-saopaulo",
            Region::Custom(s) => s,
        }
    }

    fn normalize(s: &str) -> String {
        s.trim().to_ascii_lowercase().replace('_', "-")
    }

    fn parse_str(s: &str) -> SdkResult<Self> {
        // 大小写不敏感，并兼容下划线写法（例如 `ap_beijing`）。
        let normalized = Self::normalize(s);
        if normalized.is_empty() {
            return Err(SdkError::InvalidParameter {
                field: "region".into(),
                message: "region must not be empty".into(),
            });
        }
        Ok(match normalized.as_str() {
            "ap-bangkok" => Region::Bangkok,
            "ap-beijing" => Region::Beijing,
            "ap-beijing-1" => Region::Beijing1,
            "ap-beijing-fsi" => Region::BeijingFSI,
            "ap-chengdu" => Region::Chengdu,
            "ap-chongqing" => Region::Chongqing,
            "ap-guangzhou" => Region::Guangzhou,
            "ap-guangzhou-open" => Region::GuangzhouOpen,
            "ap-hongkong" => Region::HongKong,
            "ap-jakarta" => Region::Jakarta,
            "ap-mumbai" => Region::Mumbai,
            "ap-nanjing" => Region::Nanjing,
            "ap-seoul" => Region::Seoul,
            "ap-shanghai" => Region::Shanghai,
            "ap-shanghai-fsi" => Region::ShanghaiFSI,
            "ap-shenzhen-fsi" => Region::ShenzhenFSI,
            "ap-singapore" => Region::Singapore,
            "ap-tokyo" => Region::Tokyo,
            "me-saudi-arabia" => Region::SaudiArabia,
            "eu-frankfurt" => Region::Frankfurt,
            "eu-moscow" => Region::Moscow,
            "na-ashburn" => Region::Ashburn,
            "na-siliconvalley" => Region::SiliconValley,
            "na-toronto" => Region::Toronto,
            "sa-saopaulo" => Region::SaoPaulo,
            _ => Region::Custom(normalized),
        })
    }

    fn from_normalized(s: &str) -> Self {
        Self::parse_str(s).unwrap_or_else(|_| Region::Custom(Self::normalize(s)))
    }
}

impl Display for Region {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl AsRef<str> for Region {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl PartialEq for Region {
    fn eq(&self, other: &Self) -> bool {
        self.as_str() == other.as_str()
    }
}

impl Eq for Region {}

impl Hash for Region {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.as_str().hash(state);
    }
}

impl FromStr for Region {
    type Err = SdkError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse_str(s)
    }
}

impl From<&str> for Region {
    fn from(value: &str) -> Self {
        Self::from_normalized(value)
    }
}

impl From<String> for Region {
    fn from(value: String) -> Self {
        Self::from_normalized(&value)
    }
}

impl From<&String> for Region {
    fn from(value: &String) -> Self {
        Self::from_normalized(value)
    }
}

impl Serialize for Region {
    /// 序列化为扁平的地域标识字符串，如 [`Region::Guangzhou`] -> `"ap-guangzhou"`。
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for Region {
    /// 从地域标识字符串反序列化：大小写不敏感，未知标识归入 [`Region::Custom`]，空字符串报错。
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct RegionVisitor;

        impl Visitor<'_> for RegionVisitor {
            type Value = Region;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a Tencent Cloud region identifier string, e.g. \"ap-guangzhou\"")
            }

            fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
            where
                E: de::Error,
            {
                Region::parse_str(v).map_err(E::custom)
            }
        }

        deserializer.deserialize_str(RegionVisitor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PREDEFINED: [Region; 25] = [
        Region::Bangkok,
        Region::Beijing,
        Region::Beijing1,
        Region::BeijingFSI,
        Region::Chengdu,
        Region::Chongqing,
        Region::Guangzhou,
        Region::GuangzhouOpen,
        Region::HongKong,
        Region::Jakarta,
        Region::Mumbai,
        Region::Nanjing,
        Region::Seoul,
        Region::Shanghai,
        Region::ShanghaiFSI,
        Region::ShenzhenFSI,
        Region::Singapore,
        Region::Tokyo,
        Region::SaudiArabia,
        Region::Frankfurt,
        Region::Moscow,
        Region::Ashburn,
        Region::SiliconValley,
        Region::Toronto,
        Region::SaoPaulo,
    ];

    #[test]
    fn parse_from_str() {
        assert_eq!(Region::from_str("ap-beijing").unwrap(), Region::Beijing);
        assert_eq!("ap-shanghai".parse::<Region>().unwrap(), Region::Shanghai);
        assert_eq!(
            "me-saudi-arabia".parse::<Region>().unwrap(),
            Region::SaudiArabia
        );
    }

    #[test]
    fn parse_case_insensitive_and_trim() {
        assert_eq!("  AP-Beijing  ".parse::<Region>().unwrap(), Region::Beijing);
        assert_eq!("ap_beijing".parse::<Region>().unwrap(), Region::Beijing);
    }

    #[test]
    fn from_string_and_str() {
        let owned = String::from("ap-guangzhou");
        assert_eq!(Region::from(owned.clone()), Region::Guangzhou);
        assert_eq!(Region::from(&owned), Region::Guangzhou);
        assert_eq!(Region::from("ap-guangzhou"), Region::Guangzhou);
    }

    #[test]
    fn custom_equals_predefined_variant_and_same_hash() {
        use std::collections::hash_map::DefaultHasher;

        let custom = Region::Custom("ap-beijing".to_string());
        assert_eq!(custom, Region::Beijing);

        let hash_of = |r: &Region| {
            let mut h = DefaultHasher::new();
            r.hash(&mut h);
            h.finish()
        };
        assert_eq!(hash_of(&custom), hash_of(&Region::Beijing));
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
    fn parse_unknown_normalizes_case_and_underscore() {
        let region: Region = "  AP_Mars  ".parse().unwrap();
        assert_eq!(region, Region::Custom("ap-mars".to_string()));
        assert_eq!(region.as_str(), "ap-mars");
    }

    #[test]
    fn parse_empty_region_is_rejected() {
        assert!(matches!(
            "".parse::<Region>(),
            Err(SdkError::InvalidParameter { field, .. }) if field == "region"
        ));
        assert!(matches!(
            "   ".parse::<Region>(),
            Err(SdkError::InvalidParameter { field, .. }) if field == "region"
        ));
        assert!(serde_json::from_str::<Region>(r#""""#).is_err());
    }

    #[test]
    fn display_round_trip() {
        for region in PREDEFINED {
            let s = region.to_string();
            assert_eq!(s.parse::<Region>().unwrap(), region);
        }
    }

    #[test]
    fn serde_round_trip() {
        for region in PREDEFINED {
            let json = serde_json::to_string(&region).unwrap();
            let back: Region = serde_json::from_str(&json).unwrap();
            assert_eq!(back, region);
        }
        assert_eq!(
            serde_json::to_string(&Region::Custom("ap-mars".into())).unwrap(),
            r#""ap-mars""#
        );
        assert_eq!(
            serde_json::from_str::<Region>(r#""ap-mars""#).unwrap(),
            Region::Custom("ap-mars".into())
        );
    }
}
