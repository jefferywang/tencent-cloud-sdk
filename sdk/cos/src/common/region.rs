//! 腾讯云 COS 地域（Region）定义。
use std::fmt;
use std::str::FromStr;

use serde::de::{self, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::error::CosError;

/// 腾讯云 COS 地域
///
/// 参考 [地域和访问域名](https://cloud.tencent.com/document/product/436/6224)，
/// 覆盖全部公有云与金融云地域。每个变体对应一个官方地域标识（如
/// [`Region::Guangzhou`] 对应 `ap-guangzhou`），未在枚举中列出的地域可用
/// [`Region::Custom`] 承载任意标识。地域标识用于拼接访问域名，例如
/// `<BucketName-APPID>.cos.<region>.myqcloud.com`。
///
/// # 示例
///
/// ```
/// use tencent_cloud_cos::Region;
///
/// // 枚举 -> 地域标识
/// assert_eq!(Region::Guangzhou.as_str(), "ap-guangzhou");
///
/// // 地域标识 -> 枚举（大小写不敏感，可容忍首尾空白）
/// let region: Region = "ap-guangzhou".parse().unwrap();
/// assert_eq!(region, Region::Guangzhou);
///
/// // 未识别的标识会归入 Custom，解析永不失败
/// let custom: Region = "ap-mars".parse().unwrap();
/// assert_eq!(custom, Region::Custom("ap-mars".to_string()));
///
/// // Display 与 as_str 一致，可直接拼接访问域名
/// let host = format!("examplebucket-1250000000.cos.{}.myqcloud.com", Region::Beijing);
/// assert_eq!(host, "examplebucket-1250000000.cos.ap-beijing.myqcloud.com");
///
/// // 也可用于任何接收 `AsRef<str>` 的 API
/// fn build_url(region: impl AsRef<str>) -> String {
///     format!("cos.{}.myqcloud.com", region.as_ref())
/// }
/// assert_eq!(build_url(Region::Singapore), "cos.ap-singapore.myqcloud.com");
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum Region {
    /// 北京一区（ap-beijing-1，已售罄）
    Beijing1,
    /// 北京（ap-beijing）
    Beijing,
    /// 南京（ap-nanjing）
    Nanjing,
    /// 上海（ap-shanghai）
    Shanghai,
    /// 广州（ap-guangzhou）
    #[default]
    Guangzhou,
    /// 成都（ap-chengdu）
    Chengdu,
    /// 重庆（ap-chongqing）
    Chongqing,
    /// 深圳金融（ap-shenzhen-fsi）
    ShenzhenFsi,
    /// 上海金融（ap-shanghai-fsi）
    ShanghaiFsi,
    /// 北京金融（ap-beijing-fsi）
    BeijingFsi,
    /// 中国香港（ap-hongkong）
    Hongkong,
    /// 新加坡（ap-singapore）
    Singapore,
    /// 雅加达（ap-jakarta）
    Jakarta,
    /// 首尔（ap-seoul）
    Seoul,
    /// 曼谷（ap-bangkok）
    Bangkok,
    /// 东京（ap-tokyo）
    Tokyo,
    /// 利雅得（me-saudi-arabia）
    SaudiArabia,
    /// 硅谷/美西（na-siliconvalley）
    SiliconValley,
    /// 弗吉尼亚/美东（na-ashburn）
    Ashburn,
    /// 圣保罗（sa-saopaulo）
    SaoPaulo,
    /// 法兰克福（eu-frankfurt）
    Frankfurt,
    /// 自定义区域
    Custom(String),
}

impl Region {
    /// 返回地域标识字符串，如 `ap-guangzhou`。
    ///
    /// # 示例
    ///
    /// ```
    /// use tencent_cloud_cos::Region;
    ///
    /// assert_eq!(Region::Chengdu.as_str(), "ap-chengdu");
    /// assert_eq!(Region::Custom("ap-mars".into()).as_str(), "ap-mars");
    /// ```
    pub fn as_str(&self) -> &str {
        match self {
            Self::Beijing1 => "ap-beijing-1",
            Self::Beijing => "ap-beijing",
            Self::Nanjing => "ap-nanjing",
            Self::Shanghai => "ap-shanghai",
            Self::Guangzhou => "ap-guangzhou",
            Self::Chengdu => "ap-chengdu",
            Self::Chongqing => "ap-chongqing",
            Self::ShenzhenFsi => "ap-shenzhen-fsi",
            Self::ShanghaiFsi => "ap-shanghai-fsi",
            Self::BeijingFsi => "ap-beijing-fsi",
            Self::Hongkong => "ap-hongkong",
            Self::Singapore => "ap-singapore",
            Self::Jakarta => "ap-jakarta",
            Self::Seoul => "ap-seoul",
            Self::Bangkok => "ap-bangkok",
            Self::Tokyo => "ap-tokyo",
            Self::SaudiArabia => "me-saudi-arabia",
            Self::SiliconValley => "na-siliconvalley",
            Self::Ashburn => "na-ashburn",
            Self::SaoPaulo => "sa-saopaulo",
            Self::Frankfurt => "eu-frankfurt",
            Self::Custom(region) => region,
        }
    }
}

impl fmt::Display for Region {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl AsRef<str> for Region {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl FromStr for Region {
    type Err = CosError;

    /// 从地域标识解析，如 `"ap-guangzhou"` -> [`Region::Guangzhou`]。
    ///
    /// 大小写不敏感；无法识别的标识会归入 [`Region::Custom`]（保存规整后的小写标识），
    /// 因此该解析永不失败。
    ///
    /// # 示例
    ///
    /// ```
    /// use tencent_cloud_cos::Region;
    ///
    /// assert_eq!("AP-BEIJING".parse::<Region>().unwrap(), Region::Beijing);
    /// assert_eq!("  ap-tokyo  ".parse::<Region>().unwrap(), Region::Tokyo);
    /// assert_eq!("unknown".parse::<Region>().unwrap(), Region::Custom("unknown".into()));
    /// ```
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let normalized = s.trim().to_ascii_lowercase();
        match normalized.as_str() {
            "ap-beijing-1" => Ok(Region::Beijing1),
            "ap-beijing" => Ok(Region::Beijing),
            "ap-nanjing" => Ok(Region::Nanjing),
            "ap-shanghai" => Ok(Region::Shanghai),
            "ap-guangzhou" => Ok(Region::Guangzhou),
            "ap-chengdu" => Ok(Region::Chengdu),
            "ap-chongqing" => Ok(Region::Chongqing),
            "ap-shenzhen-fsi" => Ok(Region::ShenzhenFsi),
            "ap-shanghai-fsi" => Ok(Region::ShanghaiFsi),
            "ap-beijing-fsi" => Ok(Region::BeijingFsi),
            "ap-hongkong" => Ok(Region::Hongkong),
            "ap-singapore" => Ok(Region::Singapore),
            "ap-jakarta" => Ok(Region::Jakarta),
            "ap-seoul" => Ok(Region::Seoul),
            "ap-bangkok" => Ok(Region::Bangkok),
            "ap-tokyo" => Ok(Region::Tokyo),
            "me-saudi-arabia" => Ok(Region::SaudiArabia),
            "na-siliconvalley" => Ok(Region::SiliconValley),
            "na-ashburn" => Ok(Region::Ashburn),
            "sa-saopaulo" => Ok(Region::SaoPaulo),
            "eu-frankfurt" => Ok(Region::Frankfurt),
            region => Ok(Self::Custom(region.to_string())),
        }
    }
}

impl Serialize for Region {
    /// 序列化为扁平的地域标识字符串，如 [`Region::Guangzhou`] -> `"ap-guangzhou"`。
    ///
    /// 直接复用 [`Region::as_str`]，不会产生带变体名的标签结构，与 COS 实际
    /// 使用的地域标识格式一致。
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for Region {
    /// 从地域标识字符串反序列化，如 `"ap-guangzhou"` -> [`Region::Guangzhou`]。
    ///
    /// 复用 [`FromStr`] 的解析规则：大小写不敏感、容忍首尾空白，无法识别的标识
    /// 归入 [`Region::Custom`]，因此反序列化永不因「未知地域」而失败。
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct RegionVisitor;

        impl Visitor<'_> for RegionVisitor {
            type Value = Region;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a COS region identifier string, e.g. \"ap-guangzhou\"")
            }

            fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
            where
                E: de::Error,
            {
                // FromStr 永不失败（未知归入 Custom），这里的 map_err 仅为满足类型。
                v.parse().map_err(de::Error::custom)
            }
        }

        deserializer.deserialize_str(RegionVisitor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 全部预定义地域（不含 Custom），仅用于测试遍历。
    const PREDEFINED: [Region; 21] = [
        Region::Beijing1,
        Region::Beijing,
        Region::Nanjing,
        Region::Shanghai,
        Region::Guangzhou,
        Region::Chengdu,
        Region::Chongqing,
        Region::ShenzhenFsi,
        Region::ShanghaiFsi,
        Region::BeijingFsi,
        Region::Hongkong,
        Region::Singapore,
        Region::Jakarta,
        Region::Seoul,
        Region::Bangkok,
        Region::Tokyo,
        Region::SaudiArabia,
        Region::SiliconValley,
        Region::Ashburn,
        Region::SaoPaulo,
        Region::Frankfurt,
    ];

    /// 每个地域的 as_str 都应能被 FromStr 原样解析回来（round-trip）。
    #[test]
    fn test_as_str_and_from_str_round_trip() {
        for region in PREDEFINED {
            let s = region.as_str();
            let parsed = s.parse::<Region>().expect("should parse");
            assert_eq!(parsed, region, "round-trip failed for {}", s);
        }
    }

    /// Display 输出应与 as_str 一致。
    #[test]
    fn test_display_matches_as_str() {
        assert_eq!(Region::Guangzhou.to_string(), "ap-guangzhou");
        assert_eq!(Region::SaudiArabia.to_string(), "me-saudi-arabia");
        assert_eq!(Region::SiliconValley.to_string(), "na-siliconvalley");
    }

    /// FromStr 应大小写不敏感并容忍首尾空白。
    #[test]
    fn test_from_str_case_insensitive_and_trim() {
        assert_eq!("AP-GUANGZHOU".parse::<Region>().unwrap(), Region::Guangzhou);
        assert_eq!("  ap-tokyo  ".parse::<Region>().unwrap(), Region::Tokyo);
    }

    /// 无法识别的标识应归入 Custom（规整为小写），而非报错。
    #[test]
    fn test_from_str_unknown_region() {
        let region = "AP-Mars".parse::<Region>().unwrap();
        assert_eq!(region, Region::Custom("ap-mars".to_string()));
        // Custom 的 as_str 应原样回显其内容
        assert_eq!(region.as_str(), "ap-mars");
    }

    /// AsRef<str> 应返回与 as_str 一致的地域标识，涵盖预定义与 Custom。
    #[test]
    fn test_as_ref_str() {
        // 预定义地域
        let region = Region::Guangzhou;
        let s: &str = region.as_ref();
        assert_eq!(s, "ap-guangzhou");
        assert_eq!(s, region.as_str());

        // Custom 地域
        let custom = Region::Custom("ap-mars".to_string());
        assert_eq!(custom.as_ref() as &str, "ap-mars");

        // 可用于接收 AsRef<str> 的泛型 API
        fn takes_as_ref<S: AsRef<str>>(v: S) -> String {
            v.as_ref().to_string()
        }
        assert_eq!(takes_as_ref(Region::Tokyo), "ap-tokyo");
    }

    /// PREDEFINED 中不应出现重复的地域标识。
    #[test]
    fn test_all_identifiers_unique() {
        let mut seen = std::collections::HashSet::new();
        for region in PREDEFINED {
            let id = region.as_str().to_string();
            assert!(seen.insert(id.clone()), "duplicate: {}", id);
        }
        assert_eq!(seen.len(), 21);
    }

    /// 序列化应产出扁平的地域标识字符串（含 Custom），而非带变体名的标签结构。
    #[test]
    fn test_serialize_as_plain_string() {
        assert_eq!(
            serde_json::to_string(&Region::Guangzhou).unwrap(),
            r#""ap-guangzhou""#
        );
        assert_eq!(
            serde_json::to_string(&Region::Custom("ap-mars".into())).unwrap(),
            r#""ap-mars""#
        );
    }

    /// 反序列化应复用 FromStr 规则：大小写不敏感、容忍空白、未知归入 Custom。
    #[test]
    fn test_deserialize_from_string() {
        assert_eq!(
            serde_json::from_str::<Region>(r#""ap-tokyo""#).unwrap(),
            Region::Tokyo
        );
        assert_eq!(
            serde_json::from_str::<Region>(r#""AP-BEIJING""#).unwrap(),
            Region::Beijing
        );
        assert_eq!(
            serde_json::from_str::<Region>(r#""ap-mars""#).unwrap(),
            Region::Custom("ap-mars".into())
        );
    }

    /// 每个预定义地域都应能 JSON round-trip 回原值。
    #[test]
    fn test_serde_round_trip() {
        for region in PREDEFINED {
            let json = serde_json::to_string(&region).unwrap();
            let back: Region = serde_json::from_str(&json).unwrap();
            assert_eq!(back, region, "serde round-trip failed for {}", region);
        }
    }

    /// 作为结构体字段内嵌时应表现为普通字符串字段。
    #[test]
    fn test_serde_as_struct_field() {
        #[derive(Debug, PartialEq, Serialize, Deserialize)]
        struct Bucket {
            name: String,
            region: Region,
        }

        let bucket = Bucket {
            name: "examplebucket".into(),
            region: Region::Singapore,
        };
        let json = serde_json::to_string(&bucket).unwrap();
        assert_eq!(json, r#"{"name":"examplebucket","region":"ap-singapore"}"#);

        let back: Bucket = serde_json::from_str(&json).unwrap();
        assert_eq!(back, bucket);
    }
}
