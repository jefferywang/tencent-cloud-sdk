use bon::Builder;
use tencent_cloud_cos_derive::FromHttpResponse;

/// 对象最多 10 个标签，存储桶最多 50 个；PUT 为覆盖写。
#[derive(
    Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize, FromHttpResponse,
)]
#[cos(from_http = "xml")]
#[serde(rename = "Tagging")]
pub struct Tagging {
    /// 标签集合
    #[serde(rename = "TagSet", default)]
    pub tag_set: TagSet,
}

impl Tagging {
    /// 由标签列表构造
    pub fn from_tags(tags: impl IntoIterator<Item = Tag>) -> Self {
        Self {
            tag_set: TagSet {
                tags: tags.into_iter().collect(),
            },
        }
    }
}

/// 标签集合容器
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TagSet {
    /// 标签列表（对象最多 10 个，存储桶最多 50 个）
    #[serde(rename = "Tag", default)]
    pub tags: Vec<Tag>,
}

/// 单个标签（键值对）
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct Tag {
    /// 标签键，不可为空，长度小于 128 字节
    #[builder(into)]
    #[serde(rename = "Key")]
    pub key: String,

    /// 标签值，长度小于 256 字节
    #[builder(into)]
    #[serde(rename = "Value")]
    pub value: String,
}

impl Tag {
    /// 构造标签
    pub fn new(key: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            value: value.into(),
        }
    }
}
