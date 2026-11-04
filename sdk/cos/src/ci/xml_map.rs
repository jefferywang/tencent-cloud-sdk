//! 将动态 XML 子元素名映射为 `BTreeMap`（用于工作流 Topology 等）

use std::{
    collections::BTreeMap,
    fmt,
    marker::PhantomData,
    ops::{Deref, DerefMut},
};

use serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{MapAccess, Visitor},
    ser::SerializeMap,
};

/// XML 子元素名 → 值 的映射
///
/// 序列化为同级子元素，例如：
/// ```xml
/// <Start>A,B</Start>
/// <A>End</A>
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct XmlNameMap<T>(pub BTreeMap<String, T>);

impl<T> XmlNameMap<T> {
    /// 空映射
    pub fn new() -> Self {
        Self(BTreeMap::new())
    }

    /// 插入一项
    pub fn insert(&mut self, key: impl Into<String>, value: T) -> Option<T> {
        self.0.insert(key.into(), value)
    }
}

impl<K, T> FromIterator<(K, T)> for XmlNameMap<T>
where
    K: Into<String>,
{
    fn from_iter<I: IntoIterator<Item = (K, T)>>(iter: I) -> Self {
        Self(iter.into_iter().map(|(k, v)| (k.into(), v)).collect())
    }
}

impl<T> Deref for XmlNameMap<T> {
    type Target = BTreeMap<String, T>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T> DerefMut for XmlNameMap<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl<T> From<BTreeMap<String, T>> for XmlNameMap<T> {
    fn from(value: BTreeMap<String, T>) -> Self {
        Self(value)
    }
}

impl<T: Serialize> Serialize for XmlNameMap<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(self.0.len()))?;
        for (k, v) in &self.0 {
            map.serialize_entry(k, v)?;
        }
        map.end()
    }
}

impl<'de, T: Deserialize<'de>> Deserialize<'de> for XmlNameMap<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct MapVisitor<T>(PhantomData<T>);

        impl<'de, T: Deserialize<'de>> Visitor<'de> for MapVisitor<T> {
            type Value = XmlNameMap<T>;

            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                write!(f, "a map of xml element names")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut access: A) -> Result<Self::Value, A::Error> {
                let mut out = BTreeMap::new();
                while let Some((k, v)) = access.next_entry()? {
                    out.insert(k, v);
                }
                Ok(XmlNameMap(out))
            }
        }

        deserializer.deserialize_map(MapVisitor(PhantomData))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::Result;
    use serde::{Deserialize, Serialize};

    #[derive(Debug, Serialize, Deserialize)]
    #[serde(rename = "Topology")]
    struct Topology {
        #[serde(rename = "Dependencies")]
        dependencies: XmlNameMap<String>,
    }

    #[test]
    fn test_xml_name_map_roundtrip() -> Result<()> {
        let topology = Topology {
            dependencies: [
                ("Start", "Snapshot_1,Transcode_1".into()),
                ("Snapshot_1", "End".into()),
            ]
            .into_iter()
            .collect(),
        };
        let xml = quick_xml::se::to_string(&topology)?;
        assert!(xml.contains("<Dependencies>"));
        assert!(xml.contains("<Start>Snapshot_1,Transcode_1</Start>"));
        assert!(xml.contains("<Snapshot_1>End</Snapshot_1>"));

        let parsed: Topology = quick_xml::de::from_str(&xml)?;
        assert_eq!(
            parsed.dependencies.get("Start").map(String::as_str),
            Some("Snapshot_1,Transcode_1")
        );
        assert_eq!(
            parsed.dependencies.get("Snapshot_1").map(String::as_str),
            Some("End")
        );
        Ok(())
    }
}
