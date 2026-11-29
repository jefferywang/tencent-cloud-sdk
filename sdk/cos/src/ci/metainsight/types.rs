//! MetaInsight JSON 请求 / 响应类型

use std::collections::HashMap;

use bon::Builder;
use serde::{Deserialize, Serialize};
use tencent_cloud_cos_derive::CosOptions;

use crate::FromHttpResponse;

fn skip_if_none_or_empty(v: &Option<String>) -> bool {
    v.as_ref().is_none_or(|s| s.is_empty())
}

/// 数据集信息
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct DatasetInfo {
    /// 数据集名称
    #[serde(rename = "DatasetName", default)]
    pub dataset_name: Option<String>,
    /// 描述
    #[serde(rename = "Description", default)]
    pub description: Option<String>,
    /// 检索模板 ID
    #[serde(rename = "TemplateId", default)]
    pub template_id: Option<String>,
    /// 绑定的存储桶数量
    #[serde(rename = "BindCount", default)]
    pub bind_count: Option<i64>,
    /// 已索引文件数
    #[serde(rename = "FileCount", default)]
    pub file_count: Option<i64>,
    /// 已索引文件总大小（字节）
    #[serde(rename = "TotalFileSize", default)]
    pub total_file_size: Option<i64>,
    /// 地域
    #[serde(rename = "Region", default)]
    pub region: Option<String>,
    /// 场景类型
    #[serde(rename = "SceneType", default)]
    pub scene_type: Option<String>,
    /// 训练状态
    #[serde(rename = "State", default)]
    pub state: Option<String>,
    /// 训练进度 0–100
    #[serde(rename = "TaskProgress", default)]
    pub task_progress: Option<i32>,
    /// 版本 `basic` / `standard`
    #[serde(rename = "Version", default)]
    pub version: Option<String>,
    /// 创建时间
    #[serde(rename = "CreateTime", default)]
    pub create_time: Option<String>,
    /// 更新时间
    #[serde(rename = "UpdateTime", default)]
    pub update_time: Option<String>,
}

/// 创建数据集
#[derive(Debug, Clone, Default, Builder, Serialize)]
pub struct CreateDatasetRequest {
    /// 数据集名称（账号下唯一）
    #[builder(into)]
    #[serde(rename = "DatasetName")]
    pub dataset_name: String,
    /// 描述
    #[builder(into)]
    #[serde(rename = "Description", skip_serializing_if = "skip_if_none_or_empty")]
    pub description: Option<String>,
    /// 检索模板，如 `Official:COSBasicMeta`
    #[builder(into)]
    #[serde(rename = "TemplateId", skip_serializing_if = "skip_if_none_or_empty")]
    pub template_id: Option<String>,
    /// `basic` / `standard`
    #[builder(into)]
    #[serde(rename = "Version", skip_serializing_if = "skip_if_none_or_empty")]
    pub version: Option<String>,
    /// 预估量级（万）
    #[serde(rename = "Volume", skip_serializing_if = "Option::is_none")]
    pub volume: Option<i32>,
    /// 训练数据来源模式
    #[serde(rename = "TrainingMode", skip_serializing_if = "Option::is_none")]
    pub training_mode: Option<i32>,
    /// 训练数据集
    #[builder(into)]
    #[serde(
        rename = "TrainingDataset",
        skip_serializing_if = "skip_if_none_or_empty"
    )]
    pub training_dataset: Option<String>,
    /// 训练数据 COS 路径
    #[builder(into)]
    #[serde(rename = "TrainingURI", skip_serializing_if = "skip_if_none_or_empty")]
    pub training_uri: Option<String>,
    /// 图像检索场景
    #[builder(into)]
    #[serde(rename = "SceneType", skip_serializing_if = "skip_if_none_or_empty")]
    pub scene_type: Option<String>,
}

/// 更新数据集
#[derive(Debug, Clone, Default, Builder, Serialize)]
pub struct UpdateDatasetRequest {
    /// 数据集名称
    #[builder(into)]
    #[serde(rename = "DatasetName")]
    pub dataset_name: String,
    /// 描述
    #[builder(into)]
    #[serde(rename = "Description", skip_serializing_if = "skip_if_none_or_empty")]
    pub description: Option<String>,
    /// 检索模板
    #[builder(into)]
    #[serde(rename = "TemplateId", skip_serializing_if = "skip_if_none_or_empty")]
    pub template_id: Option<String>,
}

/// 删除数据集
#[derive(Debug, Clone, Default, Builder, Serialize)]
pub struct DeleteDatasetRequest {
    /// 数据集名称
    #[builder(into)]
    #[serde(rename = "DatasetName")]
    pub dataset_name: String,
}

/// 查询单个数据集
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct DescribeDatasetOptions {
    /// 数据集名称
    #[builder(into)]
    #[cos(query = "datasetname")]
    pub dataset_name: String,
    /// 是否立即统计
    #[cos(query = "statistics")]
    pub statistics: Option<bool>,
}

/// 列出数据集
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct DescribeDatasetsOptions {
    /// 最大返回条数 0–200
    #[cos(query = "maxresults")]
    pub max_results: Option<i32>,
    /// 翻页标记
    #[builder(into)]
    #[cos(query = "nexttoken")]
    pub next_token: Option<String>,
    /// 名称前缀
    #[builder(into)]
    #[cos(query = "prefix")]
    pub prefix: Option<String>,
}

/// 单数据集响应
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "json")]
pub struct DatasetResult {
    /// 请求 ID
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,
    /// 数据集
    #[serde(rename = "Dataset", default)]
    pub dataset: Option<DatasetInfo>,
}

/// 数据集列表响应
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "json")]
pub struct DescribeDatasetsResult {
    /// 请求 ID
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,
    /// 数据集列表
    #[serde(rename = "Datasets", default)]
    pub datasets: Vec<DatasetInfo>,
    /// 翻页标记
    #[serde(rename = "NextToken", default)]
    pub next_token: Option<String>,
}

/// 绑定关系
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct DatasetBinding {
    /// 数据集名称
    #[serde(rename = "DatasetName", default)]
    pub dataset_name: Option<String>,
    /// `cos://bucket[/prefix]`
    #[serde(rename = "URI", default)]
    pub uri: Option<String>,
    /// 绑定状态
    #[serde(rename = "State", default)]
    pub state: Option<String>,
    /// 存量索引状态
    #[serde(rename = "StockState", default)]
    pub stock_state: Option<String>,
    /// 创建时间
    #[serde(rename = "CreateTime", default)]
    pub create_time: Option<String>,
    /// 更新时间
    #[serde(rename = "UpdateTime", default)]
    pub update_time: Option<String>,
}

/// 绑定存储桶
#[derive(Debug, Clone, Default, Builder, Serialize)]
pub struct CreateDatasetBindingRequest {
    /// 数据集名称
    #[builder(into)]
    #[serde(rename = "DatasetName")]
    pub dataset_name: String,
    /// `cos://bucket[/prefix]`
    #[builder(into)]
    #[serde(rename = "URI")]
    pub uri: String,
    /// 0 增量；1 增量+存量
    #[serde(rename = "Mode", skip_serializing_if = "Option::is_none")]
    pub mode: Option<i32>,
}

/// 解绑存储桶
#[derive(Debug, Clone, Default, Builder, Serialize)]
pub struct DeleteDatasetBindingRequest {
    /// 数据集名称
    #[builder(into)]
    #[serde(rename = "DatasetName")]
    pub dataset_name: String,
    /// `cos://bucket[/prefix]`
    #[builder(into)]
    #[serde(rename = "URI")]
    pub uri: String,
}

/// 查询单条绑定
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct DescribeDatasetBindingOptions {
    /// 数据集名称
    #[builder(into)]
    #[cos(query = "datasetname")]
    pub dataset_name: String,
    /// `cos://bucket[/prefix]`
    #[builder(into)]
    #[cos(query = "uri")]
    pub uri: String,
}

/// 绑定列表
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct DescribeDatasetBindingsOptions {
    /// 数据集名称
    #[builder(into)]
    #[cos(query = "datasetname")]
    pub dataset_name: String,
    /// 最大返回条数
    #[cos(query = "maxresults")]
    pub max_results: Option<i32>,
    /// 翻页标记
    #[builder(into)]
    #[cos(query = "nexttoken")]
    pub next_token: Option<String>,
}

/// 绑定响应
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "json")]
pub struct DatasetBindingResult {
    /// 请求 ID
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,
    /// 绑定信息
    #[serde(rename = "Binding", default)]
    pub binding: Option<DatasetBinding>,
}

/// 绑定列表响应
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "json")]
pub struct DescribeDatasetBindingsResult {
    /// 请求 ID
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,
    /// 绑定列表
    #[serde(rename = "Bindings", default)]
    pub bindings: Vec<DatasetBinding>,
    /// 翻页标记
    #[serde(rename = "NextToken", default)]
    pub next_token: Option<String>,
}

/// 人物属性
#[derive(Debug, Clone, Default, Builder, Deserialize, Serialize)]
pub struct FileMetaPerson {
    /// 自定义人物 ID
    #[builder(into)]
    #[serde(rename = "PersonId", skip_serializing_if = "skip_if_none_or_empty")]
    pub person_id: Option<String>,
}

/// 元数据文件信息
#[derive(Debug, Clone, Default, Builder, Deserialize, Serialize)]
pub struct FileMetaIndexFile {
    /// `cos://bucket/key`
    #[builder(into)]
    #[serde(rename = "URI")]
    pub uri: String,
    /// 自定义 ID
    #[builder(into)]
    #[serde(rename = "CustomId", skip_serializing_if = "skip_if_none_or_empty")]
    pub custom_id: Option<String>,
    /// 自定义标签
    #[serde(rename = "CustomLabels", skip_serializing_if = "Option::is_none")]
    pub custom_labels: Option<HashMap<String, String>>,
    /// 媒体类型
    #[builder(into)]
    #[serde(rename = "MediaType", skip_serializing_if = "skip_if_none_or_empty")]
    pub media_type: Option<String>,
    /// MIME
    #[builder(into)]
    #[serde(rename = "ContentType", skip_serializing_if = "skip_if_none_or_empty")]
    pub content_type: Option<String>,
    /// 人脸数量上限
    #[serde(rename = "MaxFaceNum", skip_serializing_if = "Option::is_none")]
    pub max_face_num: Option<i32>,
    /// 人物列表
    #[builder(default)]
    #[serde(rename = "Persons", skip_serializing_if = "Vec::is_empty", default)]
    pub persons: Vec<FileMetaPerson>,
}

/// 创建元数据索引
#[derive(Debug, Clone, Default, Builder, Serialize)]
pub struct CreateFileMetaIndexRequest {
    /// 数据集名称
    #[builder(into)]
    #[serde(rename = "DatasetName")]
    pub dataset_name: String,
    /// 文件信息
    #[serde(rename = "File")]
    pub file: FileMetaIndexFile,
}

/// 更新元数据索引
#[derive(Debug, Clone, Default, Builder, Serialize)]
pub struct UpdateFileMetaIndexRequest {
    /// 数据集名称
    #[builder(into)]
    #[serde(rename = "DatasetName")]
    pub dataset_name: String,
    /// 文件信息
    #[serde(rename = "File")]
    pub file: FileMetaIndexFile,
}

/// 删除元数据索引
#[derive(Debug, Clone, Default, Builder, Serialize)]
pub struct DeleteFileMetaIndexRequest {
    /// 数据集名称
    #[builder(into)]
    #[serde(rename = "DatasetName")]
    pub dataset_name: String,
    /// `cos://bucket/key`
    #[builder(into)]
    #[serde(rename = "URI")]
    pub uri: String,
}

/// 查询元数据索引
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct DescribeFileMetaIndexOptions {
    /// 数据集名称
    #[builder(into)]
    #[cos(query = "datasetname")]
    pub dataset_name: String,
    /// `cos://bucket/key`
    #[builder(into)]
    #[cos(query = "uri")]
    pub uri: String,
}

/// 创建索引响应
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "json")]
pub struct CreateFileMetaIndexResult {
    /// 请求 ID
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,
    /// 异步任务 ID
    #[serde(rename = "EventId", default)]
    pub event_id: Option<String>,
}

/// 仅 RequestId 的 JSON 响应
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "json")]
pub struct MetaInsightRequestIdResult {
    /// 请求 ID
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,
}

/// 查询到的文件元数据
#[derive(Debug, Clone, Default, Deserialize)]
pub struct FileMetaRecord {
    /// URI
    #[serde(rename = "URI", default)]
    pub uri: Option<String>,
    /// 数据集
    #[serde(rename = "DatasetName", default)]
    pub dataset_name: Option<String>,
    /// 文件名
    #[serde(rename = "Filename", default)]
    pub filename: Option<String>,
    /// 大小（字节，接口可能返回数字或字符串）
    #[serde(rename = "Size", default)]
    pub size: Option<serde_json::Value>,
    /// MIME
    #[serde(rename = "ContentType", default)]
    pub content_type: Option<String>,
    /// 媒体类型
    #[serde(rename = "MediaType", default)]
    pub media_type: Option<String>,
    /// 自定义 ID
    #[serde(rename = "CustomId", default)]
    pub custom_id: Option<String>,
    /// 自定义标签
    #[serde(rename = "CustomLabels", default)]
    pub custom_labels: Option<HashMap<String, String>>,
    /// ETag
    #[serde(rename = "ETag", default)]
    pub etag: Option<String>,
    /// 存储类型
    #[serde(rename = "COSStorageClass", default)]
    pub cos_storage_class: Option<String>,
    /// CRC64
    #[serde(rename = "COSCRC64", default)]
    pub cos_crc64: Option<String>,
    /// 对象 ACL
    #[serde(rename = "ObjectACL", default)]
    pub object_acl: Option<String>,
    /// 对象 ID
    #[serde(rename = "ObjectId", default)]
    pub object_id: Option<String>,
    /// 创建时间
    #[serde(rename = "CreateTime", default)]
    pub create_time: Option<String>,
    /// 更新时间
    #[serde(rename = "UpdateTime", default)]
    pub update_time: Option<String>,
    /// 文件修改时间
    #[serde(rename = "FileModifiedTime", default)]
    pub file_modified_time: Option<String>,
    /// COS 自定义头部
    #[serde(rename = "COSUserMeta", default)]
    pub cos_user_meta: Option<HashMap<String, String>>,
    /// COS 标签
    #[serde(rename = "COSTagging", default)]
    pub cos_tagging: Option<HashMap<String, String>>,
    /// COS 标签数量
    #[serde(rename = "COSTaggingCount", default)]
    pub cos_tagging_count: Option<i32>,
}

/// 查询元数据索引响应
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "json")]
pub struct DescribeFileMetaIndexResult {
    /// 请求 ID
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,
    /// 文件列表
    #[serde(rename = "Files", default)]
    pub files: Vec<FileMetaRecord>,
}

/// 标量检索条件
#[derive(Debug, Clone, Default, Builder, Deserialize, Serialize)]
pub struct DatasetQueryCondition {
    /// 操作符
    #[builder(into)]
    #[serde(rename = "Operation")]
    pub operation: String,
    /// 字段
    #[builder(into)]
    #[serde(rename = "Field", skip_serializing_if = "skip_if_none_or_empty")]
    pub field: Option<String>,
    /// 值
    #[builder(into)]
    #[serde(rename = "Value", skip_serializing_if = "skip_if_none_or_empty")]
    pub value: Option<String>,
    /// 子查询
    #[builder(default)]
    #[serde(rename = "SubQueries", skip_serializing_if = "Vec::is_empty", default)]
    pub sub_queries: Vec<DatasetQueryCondition>,
}

/// 聚合
#[derive(Debug, Clone, Default, Builder, Deserialize, Serialize)]
pub struct DatasetAggregation {
    /// 字段
    #[builder(into)]
    #[serde(rename = "Field", skip_serializing_if = "skip_if_none_or_empty")]
    pub field: Option<String>,
    /// 操作符
    #[builder(into)]
    #[serde(rename = "Operation", skip_serializing_if = "skip_if_none_or_empty")]
    pub operation: Option<String>,
    /// 聚合值
    #[serde(rename = "Value", default, skip_serializing_if = "Option::is_none")]
    pub value: Option<f64>,
    /// 分组
    #[builder(default)]
    #[serde(rename = "Groups", default, skip_serializing_if = "Vec::is_empty")]
    pub groups: Vec<DatasetAggregationGroup>,
}

/// 分组聚合
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct DatasetAggregationGroup {
    /// 分组值
    #[serde(rename = "Value", default)]
    pub value: Option<String>,
    /// 计数
    #[serde(rename = "Count", default)]
    pub count: Option<i64>,
}

/// 标量检索
#[derive(Debug, Clone, Default, Builder, Serialize)]
pub struct DatasetSimpleQueryRequest {
    /// 数据集名称
    #[builder(into)]
    #[serde(rename = "DatasetName")]
    pub dataset_name: String,
    /// 查询条件
    #[serde(rename = "Query", skip_serializing_if = "Option::is_none")]
    pub query: Option<DatasetQueryCondition>,
    /// 排序字段
    #[builder(into)]
    #[serde(rename = "Sort", skip_serializing_if = "skip_if_none_or_empty")]
    pub sort: Option<String>,
    /// 排序方向
    #[builder(into)]
    #[serde(rename = "Order", skip_serializing_if = "skip_if_none_or_empty")]
    pub order: Option<String>,
    /// 最大条数
    #[serde(rename = "MaxResults", skip_serializing_if = "Option::is_none")]
    pub max_results: Option<i32>,
    /// 翻页
    #[builder(into)]
    #[serde(rename = "NextToken", skip_serializing_if = "skip_if_none_or_empty")]
    pub next_token: Option<String>,
    /// 聚合
    #[builder(default)]
    #[serde(
        rename = "Aggregations",
        skip_serializing_if = "Vec::is_empty",
        default
    )]
    pub aggregations: Vec<DatasetAggregation>,
    /// 仅返回指定字段
    #[builder(default)]
    #[serde(rename = "WithFields", skip_serializing_if = "Vec::is_empty", default)]
    pub with_fields: Vec<String>,
}

/// 标量检索响应
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "json")]
pub struct DatasetSimpleQueryResult {
    /// 请求 ID
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,
    /// 文件列表
    #[serde(rename = "Files", default)]
    pub files: Vec<FileMetaRecord>,
    /// 聚合
    #[serde(rename = "Aggregations", default)]
    pub aggregations: Vec<DatasetAggregation>,
    /// 翻页
    #[serde(rename = "NextToken", default)]
    pub next_token: Option<String>,
}

/// 人脸比对
#[derive(Debug, Clone, Default, Builder, Serialize)]
pub struct DatasetFaceSearchRequest {
    /// 数据集名称
    #[builder(into)]
    #[serde(rename = "DatasetName")]
    pub dataset_name: String,
    /// 查询图 URI
    #[builder(into)]
    #[serde(rename = "URI")]
    pub uri: String,
    /// 输入图人脸数
    #[serde(rename = "MaxFaceNum", skip_serializing_if = "Option::is_none")]
    pub max_face_num: Option<i32>,
    /// 每人返回条数
    #[serde(rename = "Limit", skip_serializing_if = "Option::is_none")]
    pub limit: Option<i32>,
    /// 最低分数
    #[serde(rename = "MatchThreshold", skip_serializing_if = "Option::is_none")]
    pub match_threshold: Option<i32>,
}

/// 人脸框
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct FaceBoundary {
    /// 高度
    #[serde(rename = "Height", default)]
    pub height: Option<i32>,
    /// 宽度
    #[serde(rename = "Width", default)]
    pub width: Option<i32>,
    /// 左
    #[serde(rename = "Left", default)]
    pub left: Option<i32>,
    /// 上
    #[serde(rename = "Top", default)]
    pub top: Option<i32>,
}

/// 人脸命中
#[derive(Debug, Clone, Default, Deserialize)]
pub struct FaceSearchHit {
    /// 人物 ID
    #[serde(rename = "PersonId", default)]
    pub person_id: Option<String>,
    /// 人脸 ID
    #[serde(rename = "FaceId", default)]
    pub face_id: Option<String>,
    /// 分数
    #[serde(rename = "Score", default)]
    pub score: Option<i32>,
    /// URI
    #[serde(rename = "URI", default)]
    pub uri: Option<String>,
    /// 人脸框
    #[serde(rename = "FaceBoundary", default)]
    pub face_boundary: Option<FaceBoundary>,
}

/// 输入人脸一组结果
#[derive(Debug, Clone, Default, Deserialize)]
pub struct FaceSearchGroup {
    /// 命中
    #[serde(rename = "FaceInfos", default)]
    pub face_infos: Vec<FaceSearchHit>,
    /// 输入人脸框
    #[serde(rename = "InputFaceBoundary", default)]
    pub input_face_boundary: Option<FaceBoundary>,
}

/// 人脸比对响应
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "json")]
pub struct DatasetFaceSearchResult {
    /// 请求 ID
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,
    /// 结果
    #[serde(rename = "FaceResult", default)]
    pub face_result: Vec<FaceSearchGroup>,
}

/// 数据集图像检索（`POST /datasetquery/imagesearch`）
///
/// 与旧版图库 [`crate::ci::SearchImageOptions`] 不是同一接口。
#[derive(Debug, Clone, Default, Builder, Serialize)]
pub struct DatasetSearchImageRequest {
    /// 数据集名称
    #[builder(into)]
    #[serde(rename = "DatasetName")]
    pub dataset_name: String,
    /// `pic`（默认）/ `text`
    #[builder(into)]
    #[serde(rename = "Mode", skip_serializing_if = "skip_if_none_or_empty")]
    pub mode: Option<String>,
    /// 查询图 URI（`Mode` 为 `pic` 时必选）
    #[builder(into)]
    #[serde(rename = "URI", skip_serializing_if = "skip_if_none_or_empty")]
    pub uri: Option<String>,
    /// 检索语句（`Mode` 为 `text` 时必选，最多 60 字符）
    #[builder(into)]
    #[serde(rename = "Text", skip_serializing_if = "skip_if_none_or_empty")]
    pub text: Option<String>,
    /// 返回条数，默认 10，最大 100
    #[serde(rename = "Limit", skip_serializing_if = "Option::is_none")]
    pub limit: Option<i32>,
    /// 最低分数，默认 0，推荐 80
    #[serde(rename = "MatchThreshold", skip_serializing_if = "Option::is_none")]
    pub match_threshold: Option<i32>,
}

/// 数据集图像检索命中
#[derive(Debug, Clone, Default, Deserialize)]
pub struct DatasetSearchImageHit {
    /// URI
    #[serde(rename = "URI", default)]
    pub uri: Option<String>,
    /// 分数
    #[serde(rename = "Score", default)]
    pub score: Option<i32>,
}

/// 数据集图像检索响应
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "json")]
pub struct DatasetSearchImageResult {
    /// 请求 ID
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,
    /// 结果
    #[serde(rename = "ImageResult", default)]
    pub image_result: Vec<DatasetSearchImageHit>,
}

/// 混合检索（图片 / 文档 / 视频）
#[derive(Debug, Clone, Default, Builder, Serialize)]
pub struct DatasetHybridSearchRequest {
    /// 数据集名称
    #[builder(into)]
    #[serde(rename = "DatasetName")]
    pub dataset_name: String,
    /// `pic` / `text`
    #[builder(into)]
    #[serde(rename = "Mode", skip_serializing_if = "skip_if_none_or_empty")]
    pub mode: Option<String>,
    /// `ImageSearch` / `DocSearch` / `VideoSearch` / `FullImageSearch`
    #[builder(into)]
    #[serde(rename = "Templates")]
    pub templates: String,
    /// 以图搜图 URI 列表
    #[builder(default)]
    #[serde(rename = "SearchURIs", skip_serializing_if = "Vec::is_empty", default)]
    pub search_uris: Vec<String>,
    /// 检索文本
    #[builder(into)]
    #[serde(rename = "SearchText", skip_serializing_if = "skip_if_none_or_empty")]
    pub search_text: Option<String>,
    /// 返回条数
    #[serde(rename = "Limit", skip_serializing_if = "Option::is_none")]
    pub limit: Option<i32>,
    /// 最低分数
    #[serde(rename = "MatchThreshold", skip_serializing_if = "Option::is_none")]
    pub match_threshold: Option<i32>,
    /// 标量过滤（JSON）
    #[serde(rename = "Filter", skip_serializing_if = "Option::is_none")]
    pub filter: Option<serde_json::Value>,
}

/// 图片检索命中
#[derive(Debug, Clone, Default, Deserialize)]
pub struct HybridImageHit {
    /// URI
    #[serde(rename = "URI", default)]
    pub uri: Option<String>,
    /// 分数
    #[serde(rename = "Score", default)]
    pub score: Option<i32>,
}

/// 文档检索命中
#[derive(Debug, Clone, Default, Deserialize)]
pub struct HybridDocHit {
    /// URI
    #[serde(rename = "URI", default)]
    pub uri: Option<String>,
    /// 页码
    #[serde(rename = "TextPage", default)]
    pub text_page: Option<i32>,
    /// 分数
    #[serde(rename = "Score", default)]
    pub score: Option<i32>,
    /// 匹配文本
    #[serde(rename = "Text", default)]
    pub text: Option<String>,
    /// 图片占位映射
    #[serde(rename = "ImageUrls", default)]
    pub image_urls: Option<HashMap<String, String>>,
}

/// 视频检索命中
#[derive(Debug, Clone, Default, Deserialize)]
pub struct HybridVideoHit {
    /// URI
    #[serde(rename = "URI", default)]
    pub uri: Option<String>,
    /// 起始秒
    #[serde(rename = "From", default)]
    pub from: Option<f64>,
    /// 结束秒
    #[serde(rename = "To", default)]
    pub to: Option<f64>,
    /// 分数
    #[serde(rename = "Score", default)]
    pub score: Option<i32>,
}

/// 混合检索响应
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "json")]
pub struct DatasetHybridSearchResult {
    /// 请求 ID
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,
    /// 图片结果
    #[serde(rename = "ImageResult", default)]
    pub image_result: Vec<HybridImageHit>,
    /// 文档结果
    #[serde(rename = "DocResult", default)]
    pub doc_result: Vec<HybridDocHit>,
    /// 视频结果
    #[serde(rename = "VideoResult", default)]
    pub video_result: Vec<HybridVideoHit>,
}

/// 导出输出位置
#[derive(Debug, Clone, Default, Builder, Deserialize, Serialize)]
pub struct DatasetExportOutput {
    /// 地域
    #[builder(into)]
    #[serde(rename = "Region")]
    pub region: String,
    /// 存储桶
    #[builder(into)]
    #[serde(rename = "Bucket")]
    pub bucket: String,
    /// 对象键
    #[builder(into)]
    #[serde(rename = "Object")]
    pub object: String,
}

/// 预热配置
#[derive(Debug, Clone, Default, Builder, Deserialize, Serialize)]
pub struct GfsPreHeatConfig {
    /// 集群 ID
    #[builder(into)]
    #[serde(rename = "ClusterId")]
    pub cluster_id: String,
    /// 优先级 1–9999
    #[serde(rename = "Priority", skip_serializing_if = "Option::is_none")]
    pub priority: Option<i32>,
}

/// 创建异步导出
#[derive(Debug, Clone, Default, Builder, Serialize)]
pub struct CreateDatasetExportRequest {
    /// 任务名
    #[builder(into)]
    #[serde(rename = "Name")]
    pub name: String,
    /// 数据集
    #[builder(into)]
    #[serde(rename = "DatasetName")]
    pub dataset_name: String,
    /// 1 导出；2 预热
    #[serde(rename = "ExportJobType", skip_serializing_if = "Option::is_none")]
    pub export_job_type: Option<i32>,
    /// 查询条件
    #[serde(rename = "Query", skip_serializing_if = "Option::is_none")]
    pub query: Option<DatasetQueryCondition>,
    /// 输出位置
    #[serde(rename = "Output", skip_serializing_if = "Option::is_none")]
    pub output: Option<DatasetExportOutput>,
    /// 预热配置
    #[serde(rename = "GfsPreHeatConfig", skip_serializing_if = "Option::is_none")]
    pub gfs_pre_heat_config: Option<GfsPreHeatConfig>,
}

/// 导出任务
#[derive(Debug, Clone, Default, Deserialize)]
pub struct DatasetExportJob {
    /// 任务 ID
    #[serde(rename = "JobId", default)]
    pub job_id: Option<String>,
    /// 名称
    #[serde(rename = "Name", default)]
    pub name: Option<String>,
    /// 类型
    #[serde(rename = "ExportJobType", default)]
    pub export_job_type: Option<i32>,
    /// 状态
    #[serde(rename = "State", default)]
    pub state: Option<String>,
    /// 进度
    #[serde(rename = "Progress", default)]
    pub progress: Option<i32>,
    /// 查询
    #[serde(rename = "Query", default)]
    pub query: Option<DatasetQueryCondition>,
    /// 输出
    #[serde(rename = "Output", default)]
    pub output: Option<DatasetExportOutput>,
    /// 预热
    #[serde(rename = "GfsPreHeatConfig", default)]
    pub gfs_pre_heat_config: Option<GfsPreHeatConfig>,
    /// 创建时间
    #[serde(rename = "CreateTime", default)]
    pub create_time: Option<String>,
    /// 开始时间
    #[serde(rename = "StartTime", default)]
    pub start_time: Option<String>,
    /// 结束时间
    #[serde(rename = "EndTime", default)]
    pub end_time: Option<String>,
}

/// 导出任务响应
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "json")]
pub struct DatasetExportJobResult {
    /// 请求 ID
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,
    /// 任务
    #[serde(rename = "Job", default)]
    pub job: Option<DatasetExportJob>,
}

/// 查询导出任务
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct DescribeDatasetExportOptions {
    /// 数据集
    #[builder(into)]
    #[cos(query = "datasetname")]
    pub dataset_name: String,
    /// 任务 ID
    #[builder(into)]
    #[cos(query = "jobid")]
    pub job_id: String,
}

/// 列出导出任务
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct ListDatasetExportOptions {
    /// 数据集
    #[builder(into)]
    #[cos(query = "datasetname")]
    pub dataset_name: String,
    /// 最大条数
    #[cos(query = "maxresults")]
    pub max_results: Option<i32>,
    /// 翻页
    #[builder(into)]
    #[cos(query = "nexttoken")]
    pub next_token: Option<String>,
}

/// 导出任务列表
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "json")]
pub struct ListDatasetExportResult {
    /// 请求 ID
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,
    /// 任务列表
    #[serde(rename = "Jobs", default)]
    pub jobs: Vec<DatasetExportJob>,
    /// 翻页
    #[serde(rename = "NextToken", default)]
    pub next_token: Option<String>,
}

/// 取消导出
#[derive(Debug, Clone, Default, Builder, Serialize, CosOptions)]
pub struct CancelDatasetExportRequest {
    /// 数据集
    #[builder(into)]
    #[serde(rename = "DatasetName")]
    #[cos(query = "datasetname")]
    pub dataset_name: String,
    /// 任务 ID
    #[builder(into)]
    #[serde(rename = "JobId")]
    #[cos(query = "jobid")]
    pub job_id: String,
}

/// 获取媒资 AI 分析
#[derive(Debug, Clone, Default, Builder, Serialize)]
pub struct GetAiMediaInfoRequest {
    /// 数据集
    #[builder(into)]
    #[serde(rename = "DatasetName")]
    pub dataset_name: String,
    /// URI
    #[builder(into)]
    #[serde(rename = "URI")]
    pub uri: String,
}

/// 坐标框
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct MediaBoxPosition {
    /// 左
    #[serde(rename = "Left", default)]
    pub left: Option<i32>,
    /// 上
    #[serde(rename = "Top", default)]
    pub top: Option<i32>,
    /// 宽
    #[serde(rename = "Width", default)]
    pub width: Option<i32>,
    /// 高
    #[serde(rename = "Height", default)]
    pub height: Option<i32>,
}

/// 人脸轨迹点
#[derive(Debug, Clone, Default, Deserialize)]
pub struct MediaFaceTrack {
    /// 时间戳
    #[serde(rename = "Timestamp", default)]
    pub timestamp: Option<f64>,
    /// 坐标
    #[serde(rename = "BoxPosition", default)]
    pub box_position: Option<MediaBoxPosition>,
}

/// 人脸出现片段
#[derive(Debug, Clone, Default, Deserialize)]
pub struct MediaFaceOccurrence {
    /// 起始秒
    #[serde(rename = "From", default)]
    pub from: Option<f64>,
    /// 结束秒
    #[serde(rename = "To", default)]
    pub to: Option<f64>,
    /// 轨迹
    #[serde(rename = "TrackData", default)]
    pub track_data: Vec<MediaFaceTrack>,
}

/// 人脸信息
#[derive(Debug, Clone, Default, Deserialize)]
pub struct MediaFaceInfo {
    /// 分数
    #[serde(rename = "Score", default)]
    pub score: Option<f64>,
    /// 名称
    #[serde(rename = "LabelName", default)]
    pub label_name: Option<String>,
    /// 分类
    #[serde(rename = "Category", default)]
    pub category: Option<String>,
    /// 片段（视频）
    #[serde(rename = "OccurrencesInfos", default)]
    pub occurrences_infos: Vec<MediaFaceOccurrence>,
    /// 图片轨迹
    #[serde(rename = "TrackData", default)]
    pub track_data: Vec<MediaFaceTrack>,
}

/// 获取媒资 AI 分析响应
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "json")]
pub struct GetAiMediaInfoResult {
    /// 请求 ID
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,
    /// 媒资信息（结构因模板而异，保留原始 JSON）
    #[serde(rename = "MediaInfo", default)]
    pub media_info: Option<serde_json::Value>,
}

/// 人脸查找媒资
#[derive(Debug, Clone, Default, Builder, Serialize)]
pub struct MediaFaceSearchRequest {
    /// 数据集
    #[builder(into)]
    #[serde(rename = "DatasetName")]
    pub dataset_name: String,
    /// 查询图 URI
    #[builder(into)]
    #[serde(rename = "URI")]
    pub uri: String,
}

/// 人脸查找命中
#[derive(Debug, Clone, Default, Deserialize)]
pub struct MediaFaceSearchHit {
    /// 人脸 ID
    #[serde(rename = "FaceId", default)]
    pub face_id: Option<String>,
    /// 媒资 URI 列表
    #[serde(rename = "UriList", default)]
    pub uri_list: Vec<String>,
}

/// 人脸查找响应
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "json")]
pub struct MediaFaceSearchResult {
    /// 请求 ID
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,
    /// 结果
    #[serde(rename = "MediaInfoList", default)]
    pub media_info_list: Vec<MediaFaceSearchHit>,
}

/// 人脸定位片段
#[derive(Debug, Clone, Default, Builder, Serialize)]
pub struct MediaFaceClipSearchRequest {
    /// 数据集
    #[builder(into)]
    #[serde(rename = "DatasetName")]
    pub dataset_name: String,
    /// 媒资 URI
    #[builder(into)]
    #[serde(rename = "URI")]
    pub uri: String,
    /// 人脸 ID
    #[builder(into)]
    #[serde(rename = "FaceId")]
    pub face_id: String,
}

/// 人脸定位响应
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "json")]
pub struct MediaFaceClipSearchResult {
    /// 请求 ID
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,
    /// 片段列表
    #[serde(rename = "MediaClipList", default)]
    pub media_clip_list: Vec<MediaFaceInfo>,
}
