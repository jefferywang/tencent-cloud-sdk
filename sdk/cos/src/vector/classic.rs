//! 经典型（CLASSIC）向量 API 类型与实现

use bon::Builder;
use http::Method;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::VectorService;
use crate::{
    CosRequest, CosResponse, CosResult, FromHttpResponse, RequestParts, Validate,
    helper::md5_base64,
};

fn skip_if_empty_str(s: &Option<String>) -> bool {
    s.as_ref().map(|v| v.is_empty()).unwrap_or(true)
}

async fn classic_json<R: FromHttpResponse>(
    svc: &VectorService<'_>,
    action: &str,
    body: &impl Serialize,
) -> CosResult<CosResponse<R>> {
    let mut parts = RequestParts::default();
    parts.set_json_body(body)?;
    let content_md5 = md5_base64(parts.body.as_deref().unwrap_or_default());
    parts.insert_header("content-md5", &content_md5)?;
    parts.insert_header("accept", &&"application/json")?;
    let url = svc.client.make_vector_url(action)?;
    let request = CosRequest::builder()
        .url(url)
        .method(Method::POST)
        .headers(parts.headers)
        .query(parts.query)
        .maybe_body(parts.body)
        .build();
    svc.client.execute(request).await
}

async fn classic_json_opt<R: FromHttpResponse>(
    svc: &VectorService<'_>,
    action: &str,
    body: Option<&impl Serialize>,
) -> CosResult<CosResponse<R>> {
    match body {
        Some(b) => classic_json(svc, action, b).await,
        None => {
            let mut parts = RequestParts::default();
            parts.insert_header("content-type", &&"application/json")?;
            parts.insert_header("accept", &&"application/json")?;
            let url = svc.client.make_vector_url(action)?;
            let request = CosRequest::builder()
                .url(url)
                .method(Method::POST)
                .headers(parts.headers)
                .build();
            svc.client.execute(request).await
        }
    }
}

// ---------------------------------------------------------------------------
// Bucket
// ---------------------------------------------------------------------------

/// 向量桶加密配置
#[derive(Debug, Clone, Default, Serialize, Deserialize, Builder)]
#[serde(rename_all = "camelCase")]
pub struct VectorEncryptionConfiguration {
    /// 服务端加密类型，当前仅支持 `AES256`
    #[serde(skip_serializing_if = "skip_if_empty_str")]
    #[builder(into)]
    pub sse_type: Option<String>,
}

/// 创建向量桶请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/127725>
#[derive(Debug, Clone, Default, Serialize, Builder)]
#[serde(rename_all = "camelCase")]
pub struct CreateVectorBucketRequest {
    /// 向量桶名称，如 `examplebucket-1250000000`
    #[builder(into)]
    pub vector_bucket_name: String,
    /// 桶类型：`CLASSIC` / `ENHANCED`，默认 CLASSIC
    #[serde(skip_serializing_if = "skip_if_empty_str")]
    #[builder(into)]
    pub mode: Option<String>,
    /// 服务端加密配置
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub encryption_configuration: Option<VectorEncryptionConfiguration>,
}

/// 创建向量桶响应
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "json")]
#[serde(rename_all = "camelCase")]
pub struct CreateVectorBucketResult {
    /// 向量桶 QCS
    pub vector_bucket_qcs: Option<String>,
}

/// 查询 / 删除向量桶等共用的桶标识请求
#[derive(Debug, Clone, Default, Serialize, Builder)]
#[serde(rename_all = "camelCase")]
pub struct VectorBucketIdentity {
    /// 向量桶名称
    #[serde(skip_serializing_if = "skip_if_empty_str")]
    #[builder(into)]
    pub vector_bucket_name: Option<String>,
    /// 向量桶 QCS
    #[serde(skip_serializing_if = "skip_if_empty_str")]
    #[builder(into)]
    pub vector_bucket_qcs: Option<String>,
}

/// 向量桶信息
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VectorBucketInfo {
    /// 创建时间（Unix 时间戳）
    pub creation_time: Option<i64>,
    /// 桶类型 CLASSIC / ENHANCED
    pub mode: Option<String>,
    /// 加密配置
    pub encryption_configuration: Option<VectorEncryptionConfiguration>,
    /// 向量桶 QCS
    pub vector_bucket_qcs: Option<String>,
    /// 向量桶名称
    pub vector_bucket_name: Option<String>,
}

/// 查询向量桶响应
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/127726>
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "json")]
#[serde(rename_all = "camelCase")]
pub struct GetVectorBucketResult {
    /// 向量桶详情
    pub vector_bucket: Option<VectorBucketInfo>,
}

/// 列举向量桶请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/127727>
#[derive(Debug, Clone, Default, Serialize, Builder)]
#[serde(rename_all = "camelCase")]
pub struct ListVectorBucketsRequest {
    /// 单页最大数量，1–500，默认 100
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub max_results: Option<u32>,
    /// 分页标记
    #[serde(skip_serializing_if = "skip_if_empty_str")]
    #[builder(into)]
    pub next_token: Option<String>,
    /// 名称前缀过滤
    #[serde(skip_serializing_if = "skip_if_empty_str")]
    #[builder(into)]
    pub prefix: Option<String>,
    /// 按类型过滤：CLASSIC / ENHANCED
    #[serde(skip_serializing_if = "skip_if_empty_str")]
    #[builder(into)]
    pub mode: Option<String>,
}

/// 列举向量桶响应
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "json")]
#[serde(rename_all = "camelCase")]
pub struct ListVectorBucketsResult {
    /// 下一页标记
    pub next_token: Option<String>,
    /// 向量桶列表
    #[serde(default)]
    pub vector_buckets: Vec<VectorBucketInfo>,
}

/// 设置向量桶策略请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/127711>
#[derive(Debug, Clone, Default, Serialize, Builder)]
#[serde(rename_all = "camelCase")]
pub struct PutVectorBucketPolicyRequest {
    /// 策略 JSON 序列化后的字符串
    #[builder(into)]
    pub policy: String,
    /// 向量桶名称
    #[serde(skip_serializing_if = "skip_if_empty_str")]
    #[builder(into)]
    pub vector_bucket_name: Option<String>,
    /// 向量桶 QCS
    #[serde(skip_serializing_if = "skip_if_empty_str")]
    #[builder(into)]
    pub vector_bucket_qcs: Option<String>,
}

/// 查询向量桶策略响应
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/127712>
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "json")]
#[serde(rename_all = "camelCase")]
pub struct GetVectorBucketPolicyResult {
    /// 策略字符串
    pub policy: Option<String>,
}

// ---------------------------------------------------------------------------
// Index
// ---------------------------------------------------------------------------

/// 索引元数据配置
#[derive(Debug, Clone, Default, Serialize, Deserialize, Builder)]
#[serde(rename_all = "camelCase")]
pub struct IndexMetadataConfiguration {
    /// 不可过滤的元数据键（1–10 个）
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[builder(default)]
    pub non_filterable_metadata_keys: Vec<String>,
}

/// 创建索引请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/127715>
#[derive(Debug, Clone, Default, Serialize, Builder)]
#[serde(rename_all = "camelCase")]
pub struct CreateIndexRequest {
    /// 向量桶名称
    #[serde(skip_serializing_if = "skip_if_empty_str")]
    #[builder(into)]
    pub vector_bucket_name: Option<String>,
    /// 向量桶 QCS
    #[serde(skip_serializing_if = "skip_if_empty_str")]
    #[builder(into)]
    pub vector_bucket_qcs: Option<String>,
    /// 索引名称
    #[builder(into)]
    pub index_name: String,
    /// 向量数据类型，默认 float32
    #[builder(into)]
    pub data_type: String,
    /// 向量维度，1–4096
    pub dimension: u32,
    /// 距离度量：`euclidean` / `cosine`
    #[builder(into)]
    pub distance_metric: String,
    /// 元数据配置
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub metadata_configuration: Option<IndexMetadataConfiguration>,
}

/// 创建索引响应
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "json")]
#[serde(rename_all = "camelCase")]
pub struct CreateIndexResult {
    /// 索引 QCS
    pub index_qcs: Option<String>,
}

/// 索引标识请求（Get / Delete Index）
#[derive(Debug, Clone, Default, Serialize, Builder)]
#[serde(rename_all = "camelCase")]
pub struct IndexIdentity {
    /// 向量桶名称
    #[serde(skip_serializing_if = "skip_if_empty_str")]
    #[builder(into)]
    pub vector_bucket_name: Option<String>,
    /// 索引名称
    #[serde(skip_serializing_if = "skip_if_empty_str")]
    #[builder(into)]
    pub index_name: Option<String>,
    /// 索引 QCS
    #[serde(skip_serializing_if = "skip_if_empty_str")]
    #[builder(into)]
    pub index_qcs: Option<String>,
}

/// 索引信息
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IndexInfo {
    /// 创建时间
    pub creation_time: Option<i64>,
    /// 数据类型
    pub data_type: Option<String>,
    /// 维度
    pub dimension: Option<u32>,
    /// 距离度量
    pub distance_metric: Option<String>,
    /// 索引 QCS
    pub index_qcs: Option<String>,
    /// 索引名称
    pub index_name: Option<String>,
    /// 元数据配置
    pub metadata_configuration: Option<IndexMetadataConfiguration>,
    /// 所属向量桶名称
    pub vector_bucket_name: Option<String>,
}

/// 查询索引响应
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/127717>
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "json")]
#[serde(rename_all = "camelCase")]
pub struct GetIndexResult {
    /// 索引详情
    pub index: Option<IndexInfo>,
}

/// 列举索引请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/127729>
#[derive(Debug, Clone, Default, Serialize, Builder)]
#[serde(rename_all = "camelCase")]
pub struct ListIndexesRequest {
    /// 向量桶名称
    #[serde(skip_serializing_if = "skip_if_empty_str")]
    #[builder(into)]
    pub vector_bucket_name: Option<String>,
    /// 向量桶 QCS
    #[serde(skip_serializing_if = "skip_if_empty_str")]
    #[builder(into)]
    pub vector_bucket_qcs: Option<String>,
    /// 单页最大数量
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub max_results: Option<u32>,
    /// 分页标记
    #[serde(skip_serializing_if = "skip_if_empty_str")]
    #[builder(into)]
    pub next_token: Option<String>,
    /// 索引名称前缀
    #[serde(skip_serializing_if = "skip_if_empty_str")]
    #[builder(into)]
    pub prefix: Option<String>,
}

/// 列举索引响应
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "json")]
#[serde(rename_all = "camelCase")]
pub struct ListIndexesResult {
    /// 下一页标记
    pub next_token: Option<String>,
    /// 索引列表
    #[serde(default)]
    pub indexes: Vec<IndexInfo>,
}

// ---------------------------------------------------------------------------
// Vectors
// ---------------------------------------------------------------------------

/// 向量数据（float32）
#[derive(Debug, Clone, Default, Serialize, Deserialize, Builder)]
#[serde(rename_all = "camelCase")]
pub struct VectorData {
    /// float32 向量分量
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[builder(default)]
    pub float32: Vec<f32>,
}

/// 写入的单条向量
#[derive(Debug, Clone, Default, Serialize, Builder)]
#[serde(rename_all = "camelCase")]
pub struct InputVector {
    /// 向量主键
    #[builder(into)]
    pub key: String,
    /// 向量数据
    pub data: VectorData,
    /// 关联元数据
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub metadata: Option<Value>,
}

/// 写入向量请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/127719>
#[derive(Debug, Clone, Default, Serialize, Builder)]
#[serde(rename_all = "camelCase")]
pub struct PutVectorsRequest {
    /// 索引 QCS
    #[serde(skip_serializing_if = "skip_if_empty_str")]
    #[builder(into)]
    pub index_qcs: Option<String>,
    /// 索引名称
    #[serde(skip_serializing_if = "skip_if_empty_str")]
    #[builder(into)]
    pub index_name: Option<String>,
    /// 向量桶名称
    #[serde(skip_serializing_if = "skip_if_empty_str")]
    #[builder(into)]
    pub vector_bucket_name: Option<String>,
    /// 向量列表（1–500）
    #[builder(default)]
    pub vectors: Vec<InputVector>,
}

/// 按 key 获取向量请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/127720>
#[derive(Debug, Clone, Default, Serialize, Builder)]
#[serde(rename_all = "camelCase")]
pub struct GetVectorsRequest {
    /// 索引 QCS
    #[serde(skip_serializing_if = "skip_if_empty_str")]
    #[builder(into)]
    pub index_qcs: Option<String>,
    /// 索引名称
    #[serde(skip_serializing_if = "skip_if_empty_str")]
    #[builder(into)]
    pub index_name: Option<String>,
    /// 向量桶名称
    #[serde(skip_serializing_if = "skip_if_empty_str")]
    #[builder(into)]
    pub vector_bucket_name: Option<String>,
    /// 主键列表（1–100）
    #[builder(default)]
    pub keys: Vec<String>,
    /// 是否返回向量数据
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub return_data: Option<bool>,
    /// 是否返回元数据
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub return_metadata: Option<bool>,
}

/// 输出向量
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OutputVector {
    /// 主键
    pub key: Option<String>,
    /// 向量数据
    pub data: Option<VectorData>,
    /// 元数据
    pub metadata: Option<Value>,
    /// 与查询向量的距离（仅 QueryVectors）
    pub distance: Option<f64>,
}

/// 获取向量响应
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "json")]
#[serde(rename_all = "camelCase")]
pub struct GetVectorsResult {
    /// 向量列表
    #[serde(default)]
    pub vectors: Vec<OutputVector>,
}

/// 列举向量请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/127721>
#[derive(Debug, Clone, Default, Serialize, Builder)]
#[serde(rename_all = "camelCase")]
pub struct ListVectorsRequest {
    /// 索引 QCS
    #[serde(skip_serializing_if = "skip_if_empty_str")]
    #[builder(into)]
    pub index_qcs: Option<String>,
    /// 索引名称
    #[serde(skip_serializing_if = "skip_if_empty_str")]
    #[builder(into)]
    pub index_name: Option<String>,
    /// 向量桶名称
    #[serde(skip_serializing_if = "skip_if_empty_str")]
    #[builder(into)]
    pub vector_bucket_name: Option<String>,
    /// 单页最大数量，1–500
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub max_results: Option<u32>,
    /// 元数据过滤器
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filter: Option<Value>,
    /// 分页标记
    #[serde(skip_serializing_if = "skip_if_empty_str")]
    #[builder(into)]
    pub next_token: Option<String>,
    /// 是否返回向量数据
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub return_data: Option<bool>,
    /// 是否返回元数据
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub return_metadata: Option<bool>,
    /// 并行列举段数，1–16
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub segment_count: Option<u32>,
    /// 当前段索引
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub segment_index: Option<u32>,
}

/// 列举向量响应
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "json")]
#[serde(rename_all = "camelCase")]
pub struct ListVectorsResult {
    /// 下一页标记
    pub next_token: Option<String>,
    /// 向量列表
    #[serde(default)]
    pub vectors: Vec<OutputVector>,
}

/// 删除向量请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/127722>
#[derive(Debug, Clone, Default, Serialize, Builder)]
#[serde(rename_all = "camelCase")]
pub struct DeleteVectorsRequest {
    /// 索引 QCS
    #[serde(skip_serializing_if = "skip_if_empty_str")]
    #[builder(into)]
    pub index_qcs: Option<String>,
    /// 索引名称
    #[serde(skip_serializing_if = "skip_if_empty_str")]
    #[builder(into)]
    pub index_name: Option<String>,
    /// 向量桶名称
    #[serde(skip_serializing_if = "skip_if_empty_str")]
    #[builder(into)]
    pub vector_bucket_name: Option<String>,
    /// 主键列表（1–500）
    #[builder(default)]
    pub keys: Vec<String>,
}

/// ANN 检索请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/127723>
#[derive(Debug, Clone, Default, Serialize, Builder)]
#[serde(rename_all = "camelCase")]
pub struct QueryVectorsRequest {
    /// 索引 QCS
    #[serde(skip_serializing_if = "skip_if_empty_str")]
    #[builder(into)]
    pub index_qcs: Option<String>,
    /// 索引名称
    #[serde(skip_serializing_if = "skip_if_empty_str")]
    #[builder(into)]
    pub index_name: Option<String>,
    /// 向量桶名称
    #[serde(skip_serializing_if = "skip_if_empty_str")]
    #[builder(into)]
    pub vector_bucket_name: Option<String>,
    /// 查询向量
    pub query_vector: VectorData,
    /// 返回近邻数量，1–500
    pub top_k: u32,
    /// 元数据预过滤
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filter: Option<Value>,
    /// 是否返回向量数据
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub return_data: Option<bool>,
    /// 是否返回元数据
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub return_metadata: Option<bool>,
    /// 是否返回距离
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub return_distance: Option<bool>,
}

/// ANN 检索响应
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "json")]
#[serde(rename_all = "camelCase")]
pub struct QueryVectorsResult {
    /// 检索结果
    #[serde(default)]
    pub vectors: Vec<OutputVector>,
}

// ---------------------------------------------------------------------------
// API
// ---------------------------------------------------------------------------

impl<'a> VectorService<'a> {
    /// 创建向量桶（`POST /CreateVectorBucket`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/127725>
    pub async fn create_vector_bucket(
        &self,
        req: CreateVectorBucketRequest,
    ) -> CosResult<CosResponse<CreateVectorBucketResult>> {
        req.validate()?;
        classic_json(self, "CreateVectorBucket", &req).await
    }

    /// 查询向量桶（`POST /GetVectorBucket`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/127726>
    pub async fn get_vector_bucket(
        &self,
        req: VectorBucketIdentity,
    ) -> CosResult<CosResponse<GetVectorBucketResult>> {
        req.validate()?;
        classic_json(self, "GetVectorBucket", &req).await
    }

    /// 列举向量桶（`POST /ListVectorBuckets`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/127727>
    pub async fn list_vector_buckets(
        &self,
        req: Option<ListVectorBucketsRequest>,
    ) -> CosResult<CosResponse<ListVectorBucketsResult>> {
        if let Some(ref r) = req {
            r.validate()?;
        }
        classic_json_opt(self, "ListVectorBuckets", req.as_ref()).await
    }

    /// 删除向量桶（`POST /DeleteVectorBucket`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/127728>
    pub async fn delete_vector_bucket(
        &self,
        req: VectorBucketIdentity,
    ) -> CosResult<CosResponse<()>> {
        req.validate()?;
        classic_json(self, "DeleteVectorBucket", &req).await
    }

    /// 设置向量桶策略（`POST /PutVectorBucketPolicy`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/127711>
    pub async fn put_vector_bucket_policy(
        &self,
        req: PutVectorBucketPolicyRequest,
    ) -> CosResult<CosResponse<()>> {
        req.validate()?;
        classic_json(self, "PutVectorBucketPolicy", &req).await
    }

    /// 查询向量桶策略（`POST /GetVectorBucketPolicy`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/127712>
    pub async fn get_vector_bucket_policy(
        &self,
        req: VectorBucketIdentity,
    ) -> CosResult<CosResponse<GetVectorBucketPolicyResult>> {
        req.validate()?;
        classic_json(self, "GetVectorBucketPolicy", &req).await
    }

    /// 删除向量桶策略（`POST /DeleteVectorBucketPolicy`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/127713>
    pub async fn delete_vector_bucket_policy(
        &self,
        req: VectorBucketIdentity,
    ) -> CosResult<CosResponse<()>> {
        req.validate()?;
        classic_json(self, "DeleteVectorBucketPolicy", &req).await
    }

    /// 创建索引（`POST /CreateIndex`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/127715>
    pub async fn create_index(
        &self,
        req: CreateIndexRequest,
    ) -> CosResult<CosResponse<CreateIndexResult>> {
        req.validate()?;
        classic_json(self, "CreateIndex", &req).await
    }

    /// 查询索引（`POST /GetIndex`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/127717>
    pub async fn get_index(&self, req: IndexIdentity) -> CosResult<CosResponse<GetIndexResult>> {
        req.validate()?;
        classic_json(self, "GetIndex", &req).await
    }

    /// 列举索引（`POST /ListIndexes`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/127729>
    pub async fn list_indexes(
        &self,
        req: ListIndexesRequest,
    ) -> CosResult<CosResponse<ListIndexesResult>> {
        req.validate()?;
        classic_json(self, "ListIndexes", &req).await
    }

    /// 删除索引（`POST /DeleteIndex`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/127716>
    pub async fn delete_index(&self, req: IndexIdentity) -> CosResult<CosResponse<()>> {
        req.validate()?;
        classic_json(self, "DeleteIndex", &req).await
    }

    /// 写入向量（`POST /PutVectors`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/127719>
    pub async fn put_vectors(&self, req: PutVectorsRequest) -> CosResult<CosResponse<()>> {
        req.validate()?;
        classic_json(self, "PutVectors", &req).await
    }

    /// 按 key 获取向量（`POST /GetVectors`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/127720>
    pub async fn get_vectors(
        &self,
        req: GetVectorsRequest,
    ) -> CosResult<CosResponse<GetVectorsResult>> {
        req.validate()?;
        classic_json(self, "GetVectors", &req).await
    }

    /// 列举向量（`POST /ListVectors`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/127721>
    pub async fn list_vectors(
        &self,
        req: ListVectorsRequest,
    ) -> CosResult<CosResponse<ListVectorsResult>> {
        req.validate()?;
        classic_json(self, "ListVectors", &req).await
    }

    /// 删除向量（`POST /DeleteVectors`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/127722>
    pub async fn delete_vectors(&self, req: DeleteVectorsRequest) -> CosResult<CosResponse<()>> {
        req.validate()?;
        classic_json(self, "DeleteVectors", &req).await
    }

    /// ANN 检索（`POST /QueryVectors`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/127723>
    pub async fn query_vectors(
        &self,
        req: QueryVectorsRequest,
    ) -> CosResult<CosResponse<QueryVectorsResult>> {
        req.validate()?;
        classic_json(self, "QueryVectors", &req).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::Result;

    #[test]
    fn test_create_vector_bucket_json() -> Result<()> {
        let req = CreateVectorBucketRequest::builder()
            .vector_bucket_name("examplebucket-1250000000")
            .mode("ENHANCED")
            .encryption_configuration(
                VectorEncryptionConfiguration::builder()
                    .sse_type("AES256")
                    .build(),
            )
            .build();
        let json = serde_json::to_string(&req)?;
        assert!(json.contains("\"vectorBucketName\""));
        assert!(json.contains("\"ENHANCED\""));
        assert!(json.contains("\"sseType\":\"AES256\""));
        Ok(())
    }

    #[test]
    fn test_query_vectors_json() -> Result<()> {
        let req = QueryVectorsRequest::builder()
            .index_name("example-index")
            .vector_bucket_name("examplebucket-1250000000")
            .query_vector(VectorData::builder().float32(vec![1.0, 2.0]).build())
            .top_k(2u32)
            .return_data(true)
            .return_distance(true)
            .filter(serde_json::json!({"color": {"$eq": "red"}}))
            .build();
        let json = serde_json::to_string(&req)?;
        assert!(json.contains("\"queryVector\""));
        assert!(json.contains("\"topK\":2"));
        assert!(json.contains("\"float32\""));
        Ok(())
    }

    #[test]
    fn test_get_vector_bucket_result() -> Result<()> {
        let json = r#"{"vectorBucket":{"creationTime":1,"mode":"CLASSIC","vectorBucketName":"b-1","vectorBucketQcs":"qcs::x"}}"#;
        let resp: GetVectorBucketResult = serde_json::from_str(json)?;
        assert_eq!(
            resp.vector_bucket.as_ref().and_then(|b| b.mode.as_deref()),
            Some("CLASSIC")
        );
        Ok(())
    }
}
