use bon::Builder;

/// 批量打标签参数
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct CosPutObjectTagging {
    /// 标签处理方式：`Replaced` / `Add`
    ///
    /// * `Replaced`：替换源标签。
    /// * `Add`：在源标签的基础上添加新的标签。
    #[builder(into)]
    #[serde(
        rename = "TaggingDirective",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub tagging_directive: Option<String>,

    /// 标签集合
    #[serde(rename = "TagSet", default, skip_serializing_if = "Option::is_none")]
    pub tag_set: Option<NewObjectTagging>,
}

/// 对象标签集合（批量处理用，标签节点为 `COSTag`）
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct NewObjectTagging {
    /// 标签列表
    #[serde(rename = "COSTag", default)]
    pub tags: Vec<CosTag>,
}

impl NewObjectTagging {
    /// 由标签列表构造
    pub fn from_tags(tags: impl IntoIterator<Item = CosTag>) -> Self {
        Self {
            tags: tags.into_iter().collect(),
        }
    }
}

/// 批量处理标签项
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct CosTag {
    /// 键名
    #[builder(into)]
    #[serde(rename = "Key")]
    pub key: String,
    /// 值

    #[builder(into)]
    #[serde(rename = "Value")]
    pub value: String,
}

impl CosTag {
    /// 构造标签
    pub fn new(key: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            value: value.into(),
        }
    }
}
