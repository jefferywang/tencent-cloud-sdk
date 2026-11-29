//! 增强型（ENHANCED）命名空间 / 文档 API
//!
//! Schema 定义：<https://cloud.tencent.com/document/product/436/141440>
//! 写入负载：<https://cloud.tencent.com/document/product/436/141447>
//! DSL 语法：<https://cloud.tencent.com/document/product/436/141448>

use std::collections::HashMap;

use bon::Builder;
use http::Method;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::VectorBucketService;
use crate::{CosRequest, CosResponse, CosResult, FromHttpResponse, RequestParts, Validate};

fn skip_if_empty_str(s: &Option<String>) -> bool {
    s.as_ref().map(|v| v.is_empty()).unwrap_or(true)
}

fn skip_if_empty_map<K, V>(m: &HashMap<K, V>) -> bool {
    m.is_empty()
}

async fn enhanced_exec<R: FromHttpResponse>(
    svc: &VectorBucketService<'_>,
    path: &str,
    body: Option<&impl Serialize>,
) -> CosResult<CosResponse<R>> {
    let mut parts = RequestParts::default();
    if let Some(b) = body {
        parts.set_json_body(b)?;
    } else {
        parts.insert_header("content-type", &&"application/json")?;
    }
    parts.insert_header("accept", &&"application/json")?;
    let url = svc.client.make_vector_bucket_url(&svc.bucket, path)?;
    let request = CosRequest::builder()
        .url(url)
        .method(Method::POST)
        .headers(parts.headers)
        .query(parts.query)
        .maybe_body(parts.body)
        .build();
    svc.client.execute(request).await
}

fn ns_path(namespace: &str, action: &str) -> String {
    format!("_native/{namespace}/{action}")
}

// ---------------------------------------------------------------------------
// Schema
// ---------------------------------------------------------------------------

/// 全文索引配置（Schema `full_text_search`）
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/141440>
#[derive(Debug, Clone, Default, Serialize, Deserialize, Builder)]
pub struct FullTextSearchConfig {
    /// 是否启用全文索引
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub enabled: Option<bool>,
    /// 分词器：`simple` / `whitespace` / `raw`
    #[serde(skip_serializing_if = "skip_if_empty_str")]
    #[builder(into)]
    pub tokenizer: Option<String>,
    /// 分析语言
    #[serde(skip_serializing_if = "skip_if_empty_str")]
    #[builder(into)]
    pub language: Option<String>,
    /// 词干提取
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub stemming: Option<bool>,
    /// 停用词过滤
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub stopwords: Option<bool>,
    /// 大小写敏感
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub case_sensitive: Option<bool>,
    /// ASCII 折叠
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ascii_folding: Option<bool>,
}

/// Schema 字段定义
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/141440>
#[derive(Debug, Clone, Default, Serialize, Deserialize, Builder)]
pub struct SchemaField {
    /// 字段类型（必填）
    #[builder(into)]
    pub r#type: String,
    /// 是否可过滤
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filterable: Option<bool>,
    /// 向量维度
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dimension: Option<u32>,
    /// 向量元素类型
    #[serde(skip_serializing_if = "skip_if_empty_str")]
    #[builder(into)]
    pub data_type: Option<String>,
    /// 距离度量：`cosine` / `l2` / `dot_product`
    #[serde(skip_serializing_if = "skip_if_empty_str")]
    #[builder(into)]
    pub distance_metric: Option<String>,
    /// 是否参与 ANN
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ann: Option<bool>,
    /// 全文索引配置
    #[serde(skip_serializing_if = "Option::is_none")]
    pub full_text_search: Option<FullTextSearchConfig>,
}

/// 命名空间 Schema
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/141440>
#[derive(Debug, Clone, Default, Serialize, Deserialize, Builder)]
pub struct NamespaceSchema {
    /// 用户主键字段名；省略时使用系统 `_id`
    #[serde(skip_serializing_if = "skip_if_empty_str")]
    #[builder(into)]
    pub primary_key: Option<String>,
    /// 字段定义
    #[serde(default, skip_serializing_if = "skip_if_empty_map")]
    #[builder(default)]
    pub fields: HashMap<String, SchemaField>,
}

/// 新增字段（ModifyNamespace `addColumns` 平铺定义）
#[derive(Debug, Clone, Default, Serialize, Deserialize, Builder)]
pub struct AddColumnSpec {
    /// 字段名
    #[builder(into)]
    pub name: String,
    /// 字段类型
    #[builder(into)]
    pub r#type: String,
    /// 是否可过滤
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filterable: Option<bool>,
    /// 向量维度
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dimension: Option<u32>,
    /// 向量元素类型
    #[serde(skip_serializing_if = "skip_if_empty_str")]
    #[builder(into)]
    pub data_type: Option<String>,
    /// 距离度量
    #[serde(skip_serializing_if = "skip_if_empty_str")]
    #[builder(into)]
    pub distance_metric: Option<String>,
    /// 是否参与 ANN
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ann: Option<bool>,
    /// 全文索引配置
    #[serde(skip_serializing_if = "Option::is_none")]
    pub full_text_search: Option<FullTextSearchConfig>,
}

// ---------------------------------------------------------------------------
// Namespace requests / responses
// ---------------------------------------------------------------------------

/// 创建命名空间请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/141435>
#[derive(Debug, Clone, Default, Serialize, Builder)]
pub struct CreateNamespaceRequest {
    /// Schema
    pub schema: NamespaceSchema,
    /// 描述元数据
    #[serde(default, skip_serializing_if = "skip_if_empty_map")]
    #[builder(default)]
    pub metadata: HashMap<String, String>,
}

/// 命名空间摘要（List）
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NamespaceSummary {
    /// 所属向量桶
    pub bucket_name: Option<String>,
    /// 命名空间名称
    pub namespace_name: Option<String>,
    /// 创建时间
    pub creation_time: Option<i64>,
}

/// 命名空间详情
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NamespaceDetail {
    /// 所属向量桶
    pub bucket_name: Option<String>,
    /// 命名空间名称
    pub namespace_name: Option<String>,
    /// Schema
    pub schema: Option<NamespaceSchema>,
}

/// 查询 / 修改命名空间响应
///
/// 官方文档：
/// - Get：<https://cloud.tencent.com/document/product/436/141436>
/// - Modify：<https://cloud.tencent.com/document/product/436/141438>
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "json")]
#[serde(rename_all = "camelCase")]
pub struct GetNamespaceResult {
    /// 命名空间详情
    pub namespace: Option<NamespaceDetail>,
}

/// 列举命名空间请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/141437>
#[derive(Debug, Clone, Default, Serialize, Builder)]
#[serde(rename_all = "camelCase")]
pub struct ListNamespacesRequest {
    /// 单页数量，1–500
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub max_results: Option<u32>,
    /// 分页游标
    #[serde(skip_serializing_if = "skip_if_empty_str")]
    #[builder(into)]
    pub next_token: Option<String>,
    /// 名称前缀
    #[serde(skip_serializing_if = "skip_if_empty_str")]
    #[builder(into)]
    pub prefix: Option<String>,
}

/// 列举命名空间响应
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "json")]
#[serde(rename_all = "camelCase")]
pub struct ListNamespacesResult {
    /// 命名空间列表
    #[serde(default)]
    pub namespaces: Vec<NamespaceSummary>,
    /// 下一页游标
    pub next_token: Option<String>,
}

/// 修改命名空间请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/141438>
#[derive(Debug, Clone, Default, Serialize, Builder)]
#[serde(rename_all = "camelCase")]
pub struct ModifyNamespaceRequest {
    /// 新增字段
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[builder(default)]
    pub add_columns: Vec<AddColumnSpec>,
    /// 删除字段名
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[builder(default)]
    pub drop_columns: Vec<String>,
}

// ---------------------------------------------------------------------------
// Documents
// ---------------------------------------------------------------------------

/// 文档写入负载（Upsert / Patch）
///
/// `rows` 与 `columns` 二选一。
///
/// 官方文档：
/// - Upsert：<https://cloud.tencent.com/document/product/436/141442>
/// - Patch：<https://cloud.tencent.com/document/product/436/141443>
/// - 负载编码：<https://cloud.tencent.com/document/product/436/141447>
#[derive(Debug, Clone, Default, Serialize, Builder)]
pub struct DocumentWriteRequest {
    /// 行式文档数组
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[builder(default)]
    pub rows: Vec<Value>,
    /// 列式字段对象
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub columns: Option<Value>,
}

/// 按主键删除文档请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/141444>
#[derive(Debug, Clone, Default, Serialize, Builder)]
pub struct DeleteDocumentsRequest {
    /// 主键值列表（1–500）
    #[builder(default)]
    pub ids: Vec<String>,
}

/// 查询融合配置
#[derive(Debug, Clone, Default, Serialize, Deserialize, Builder)]
pub struct QueryFusion {
    /// 融合算法，当前仅 `rrf`
    #[builder(into)]
    pub kind: String,
    /// RRF 平滑常数
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub rrf_k: Option<u32>,
}

/// 字段投影
#[derive(Debug, Clone, Default, Serialize, Deserialize, Builder)]
pub struct FieldProjection {
    /// 只返回列出字段
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[builder(default)]
    pub includes: Vec<String>,
    /// 排除列出字段
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[builder(default)]
    pub excludes: Vec<String>,
}

/// 文档检索请求
///
/// DSL 表达式以 [`serde_json::Value`] 表示，完整语法见：
/// <https://cloud.tencent.com/document/product/436/141448>
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/141445>
#[derive(Debug, Clone, Default, Serialize, Builder)]
pub struct QueryDocumentsRequest {
    /// 单路召回表达式
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub query: Option<Value>,
    /// 多路召回
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[builder(default)]
    pub queries: Vec<Value>,
    /// 过滤条件
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filter: Option<Value>,
    /// 多路融合
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub fusion: Option<QueryFusion>,
    /// 排序项
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[builder(default)]
    pub sort: Vec<Value>,
    /// 返回条数
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u32>,
    /// 偏移量
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u32>,
    /// 字段投影
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub projection: Option<FieldProjection>,
}

/// 检索命中文档
#[derive(Debug, Clone, Default, Deserialize)]
pub struct DocumentHit {
    /// 文档主键
    #[serde(rename = "_id")]
    pub id: Option<String>,
    /// 相关性评分
    #[serde(rename = "_score")]
    pub score: Option<f64>,
    /// 向量距离
    #[serde(rename = "_distance")]
    pub distance: Option<f64>,
    /// 文档字段
    #[serde(rename = "_source")]
    pub source: Option<Value>,
}

/// 文档检索响应
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "json")]
#[serde(rename_all = "camelCase")]
pub struct QueryDocumentsResult {
    /// 单路 / 融合 / 仅过滤命中
    #[serde(default)]
    pub hits: Vec<DocumentHit>,
    /// 多路并行召回命中
    #[serde(default)]
    pub multi_hits: Vec<Vec<DocumentHit>>,
}

/// 枚举文档请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/141446>
#[derive(Debug, Clone, Default, Serialize, Builder)]
#[serde(rename_all = "camelCase")]
pub struct ListDocumentsRequest {
    /// 过滤条件
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filter: Option<Value>,
    /// 单页条数
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub max_results: Option<u32>,
    /// 分页游标
    #[serde(skip_serializing_if = "skip_if_empty_str")]
    #[builder(into)]
    pub next_token: Option<String>,
    /// 字段投影
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub projection: Option<FieldProjection>,
    /// 总分段数
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub segment_count: Option<u32>,
    /// 当前分段下标
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub segment_index: Option<u32>,
}

/// 枚举出的文档
#[derive(Debug, Clone, Default, Deserialize)]
pub struct ListedDocument {
    /// 文档主键
    #[serde(rename = "_id")]
    pub id: Option<String>,
    /// 文档字段
    #[serde(rename = "_source")]
    pub source: Option<Value>,
}

/// 枚举文档响应
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "json")]
#[serde(rename_all = "camelCase")]
pub struct ListDocumentsResult {
    /// 本页文档
    #[serde(default)]
    pub documents: Vec<ListedDocument>,
    /// 下一页游标
    pub next_token: Option<String>,
}

// ---------------------------------------------------------------------------
// API
// ---------------------------------------------------------------------------

impl<'a> VectorBucketService<'a> {
    /// 创建命名空间（`POST /_native/{ns}/_create_namespace`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/141435>
    pub async fn create_namespace(
        &self,
        namespace: &str,
        req: CreateNamespaceRequest,
    ) -> CosResult<CosResponse<()>> {
        req.validate()?;
        crate::vector::validate::ensure_namespace(namespace)?;
        enhanced_exec(self, &ns_path(namespace, "_create_namespace"), Some(&req)).await
    }

    /// 查询命名空间（`POST /_native/{ns}/_get_namespace`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/141436>
    pub async fn get_namespace(
        &self,
        namespace: &str,
    ) -> CosResult<CosResponse<GetNamespaceResult>> {
        crate::vector::validate::ensure_namespace(namespace)?;
        enhanced_exec::<GetNamespaceResult>(
            self,
            &ns_path(namespace, "_get_namespace"),
            None::<&()>,
        )
        .await
    }

    /// 列举命名空间（`POST /_native/_list_namespaces`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/141437>
    pub async fn list_namespaces(
        &self,
        req: Option<ListNamespacesRequest>,
    ) -> CosResult<CosResponse<ListNamespacesResult>> {
        if let Some(ref r) = req {
            r.validate()?;
        }
        match req {
            Some(r) => enhanced_exec(self, "_native/_list_namespaces", Some(&r)).await,
            None => {
                enhanced_exec::<ListNamespacesResult>(self, "_native/_list_namespaces", None::<&()>)
                    .await
            }
        }
    }

    /// 修改命名空间字段（`POST /_native/{ns}/_modify_namespace`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/141438>
    pub async fn modify_namespace(
        &self,
        namespace: &str,
        req: ModifyNamespaceRequest,
    ) -> CosResult<CosResponse<GetNamespaceResult>> {
        req.validate()?;
        crate::vector::validate::ensure_namespace(namespace)?;
        enhanced_exec(self, &ns_path(namespace, "_modify_namespace"), Some(&req)).await
    }

    /// 删除命名空间（`POST /_native/{ns}/_delete_namespace`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/141439>
    pub async fn delete_namespace(&self, namespace: &str) -> CosResult<CosResponse<()>> {
        crate::vector::validate::ensure_namespace(namespace)?;
        enhanced_exec::<()>(self, &ns_path(namespace, "_delete_namespace"), None::<&()>).await
    }

    /// 整行 Upsert 文档（`POST /_native/{ns}/_upsert`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/141442>
    pub async fn upsert_documents(
        &self,
        namespace: &str,
        req: DocumentWriteRequest,
    ) -> CosResult<CosResponse<()>> {
        req.validate()?;
        crate::vector::validate::ensure_namespace(namespace)?;
        enhanced_exec(self, &ns_path(namespace, "_upsert"), Some(&req)).await
    }

    /// 部分更新文档（`POST /_native/{ns}/_patch`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/141443>
    pub async fn patch_documents(
        &self,
        namespace: &str,
        req: DocumentWriteRequest,
    ) -> CosResult<CosResponse<()>> {
        req.validate()?;
        crate::vector::validate::ensure_namespace(namespace)?;
        enhanced_exec(self, &ns_path(namespace, "_patch"), Some(&req)).await
    }

    /// 按主键删除文档（`POST /_native/{ns}/_delete`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/141444>
    pub async fn delete_documents(
        &self,
        namespace: &str,
        req: DeleteDocumentsRequest,
    ) -> CosResult<CosResponse<()>> {
        req.validate()?;
        crate::vector::validate::ensure_namespace(namespace)?;
        enhanced_exec(self, &ns_path(namespace, "_delete"), Some(&req)).await
    }

    /// DSL 检索文档（`POST /_native/{ns}/_query`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/141445>
    pub async fn query_documents(
        &self,
        namespace: &str,
        req: QueryDocumentsRequest,
    ) -> CosResult<CosResponse<QueryDocumentsResult>> {
        req.validate()?;
        crate::vector::validate::ensure_namespace(namespace)?;
        enhanced_exec(self, &ns_path(namespace, "_query"), Some(&req)).await
    }

    /// 枚举文档（`POST /_native/{ns}/_list`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/141446>
    pub async fn list_documents(
        &self,
        namespace: &str,
        req: Option<ListDocumentsRequest>,
    ) -> CosResult<CosResponse<ListDocumentsResult>> {
        crate::vector::validate::ensure_namespace(namespace)?;
        if let Some(ref r) = req {
            r.validate()?;
        }
        match req {
            Some(r) => enhanced_exec(self, &ns_path(namespace, "_list"), Some(&r)).await,
            None => {
                enhanced_exec::<ListDocumentsResult>(
                    self,
                    &ns_path(namespace, "_list"),
                    None::<&()>,
                )
                .await
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::Result;

    #[test]
    fn test_create_namespace_schema_json() -> Result<()> {
        let mut fields = HashMap::new();
        fields.insert("id".into(), SchemaField::builder().r#type("string").build());
        fields.insert(
            "embedding".into(),
            SchemaField::builder()
                .r#type("vector")
                .dimension(4u32)
                .data_type("float32")
                .distance_metric("cosine")
                .build(),
        );
        let req = CreateNamespaceRequest::builder()
            .schema(
                NamespaceSchema::builder()
                    .primary_key("id")
                    .fields(fields)
                    .build(),
            )
            .build();
        let json = serde_json::to_string(&req)?;
        assert!(json.contains("\"primary_key\":\"id\""));
        assert!(json.contains("\"distance_metric\":\"cosine\""));
        Ok(())
    }

    #[test]
    fn test_query_documents_json() -> Result<()> {
        let req = QueryDocumentsRequest::builder()
            .query(serde_json::json!(["title", "BM25", "vector"]))
            .filter(serde_json::json!(["price", "Lt", 100]))
            .limit(10u32)
            .projection(
                FieldProjection::builder()
                    .includes(vec!["title".into(), "price".into()])
                    .build(),
            )
            .build();
        let json = serde_json::to_string(&req)?;
        assert!(json.contains("\"BM25\""));
        assert!(json.contains("\"includes\""));
        Ok(())
    }

    #[test]
    fn test_document_hit_json() -> Result<()> {
        let json = r#"{"hits":[{"_id":"p1","_score":1.2,"_source":{"title":"t"}}]}"#;
        let resp: QueryDocumentsResult = serde_json::from_str(json)?;
        assert_eq!(resp.hits[0].id.as_deref(), Some("p1"));
        assert_eq!(resp.hits[0].score, Some(1.2));
        Ok(())
    }
}
