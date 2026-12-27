//! 媒体上传相关接口 — 请求 / 响应与相关数据类型。

use bon::Builder;
use serde::{Deserialize, Serialize};

use super::common::TempCertificate;

/// `ApplyUploadRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31767>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ApplyUploadRequest {
    /// 媒体类型，可选值请参考上传能力综述。示例值：`mp4`
    #[builder(into)]
    pub media_type: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`123456`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 媒体名称。示例值：`vod.mp4`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub media_name: Option<String>,
    /// 封面类型，可选值请参考上传能力综述。示例值：`jpg`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cover_type: Option<String>,
    /// 媒体后续任务处理操作，即完成媒体上传后，可自动发起任务流操作。参数值为任务流模板名。示例值：`LongVideoPreset`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub procedure: Option<String>,
    /// 媒体文件过期时间，格式按照 ISO 8601 标准表示。示例值：`2024-01-01T18:00:00Z`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub expire_time: Option<String>,
    /// 指定上传园区，仅适用于对上传地域有特殊需求的用户。示例值：`ap-chongqing`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub storage_region: Option<String>,
    /// 分类ID，用于对媒体进行分类管理。默认值：0，表示其他分类。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub class_id: Option<u64>,
    /// 来源上下文，用于透传用户请求信息，上传完成回调将返回该字段值，最长 250 个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub source_context: Option<String>,
    /// 会话上下文，用于透传用户请求信息，当指定 Procedure 参数后，任务流状态变更回调将返回该字段值，最长 1000 个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_context: Option<String>,
    /// 保留字段，特殊用途时使用。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ext_info: Option<String>,
    /// 媒体存储路径，以/开头。只有 FileID + Path 模式的子应用可以指定存储路径。示例值：`/dir1/video.mp4`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub media_storage_path: Option<String>,
}

/// `ApplyUploadResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31767>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ApplyUploadResponse {
    /// 存储桶，用于上传接口 URL 的 bucket_name。示例值：`xadacq111211-100922`
    pub storage_bucket: Option<String>,
    /// 存储园区，用于上传接口 Host 的 Region。示例值：`ap-chongqing`
    pub storage_region: Option<String>,
    /// 点播会话，用于确认上传接口的参数 VodSessionKey。
    pub vod_session_key: Option<String>,
    /// 媒体存储路径，用于上传接口存储媒体的对象键（Key）。示例值：`/dir/name.xx`
    pub media_storage_path: Option<String>,
    /// 封面存储路径，用于上传接口存储封面的对象键（Key）。示例值：`/dir/cover.xx`
    pub cover_storage_path: Option<String>,
    /// 临时凭证，用于上传接口的权限验证。
    pub temp_certificate: Option<TempCertificate>,
}

/// `CommitUploadRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31766>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CommitUploadRequest {
    /// 点播会话，取申请上传接口的返回值 VodSessionKey。
    #[builder(into)]
    pub vod_session_key: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}

/// `CommitUploadResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31766>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CommitUploadResponse {
    /// 媒体文件的唯一标识。示例值：`24820810452266399`
    pub file_id: Option<String>,
    /// 媒体播放地址。
    pub media_url: Option<String>,
    /// 媒体封面地址。
    pub cover_url: Option<String>,
}

/// `ParseStreamingManifestRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/41399>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ParseStreamingManifestRequest {
    /// 待解析的索引文件内容。
    #[builder(into)]
    pub media_manifest_content: String,
    /// 视频索引文件格式。默认 m3u8 格式。取值：`m3u8`、`mpd`。示例值：`m3u8`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub manifest_type: Option<String>,
}

/// `ParseStreamingManifestResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/41399>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ParseStreamingManifestResponse {
    /// 分片文件列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub media_segment_set: Vec<String>,
}

/// `PullUploadRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/35575>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct PullUploadRequest {
    /// 要拉取的媒体 URL，暂不支持拉取 Dash 格式（可以支持 HLS）。请确保媒体 URL 可以访问。示例值：`http://www.abc.com/abc.mp4`
    #[builder(into)]
    pub media_url: String,
    /// 媒体文件类型（扩展名）。如果 MediaType 不填或取值为空字符串，将根据 MediaUrl 自动获取文件类型。示例值：`mp4`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub media_type: Option<String>,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`220000`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 媒体名称。示例值：`media.mp4`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub media_name: Option<String>,
    /// 要拉取的视频封面 URL。支持的文件格式：gif、jpeg（jpg）、png。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cover_url: Option<String>,
    /// 媒体后续任务操作，详见上传指定任务流。示例值：`MyProcedure`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub procedure: Option<String>,
    /// 媒体文件过期时间，格式按照 ISO 8601 标准表示。示例值：`2020-09-07T00:00:00+08:00`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub expire_time: Option<String>,
    /// 指定上传园区。不填默认上传至您的默认地域。示例值：`ap-beijing`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub storage_region: Option<String>,
    /// 分类ID，用于对媒体进行分类管理。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub class_id: Option<u64>,
    /// 任务的优先级，数值越大优先级越高，取值范围是 -10 到 10，不填代表 0。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tasks_priority: Option<i64>,
    /// 来源上下文，用于透传用户请求信息，当指定 Procedure 任务后，任务流状态变更回调将返回该字段值，最长 1000 个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_context: Option<String>,
    /// 用于去重的识别码，如果三天内曾有过相同的识别码的请求，则本次的请求会返回错误。最长 50 个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub session_id: Option<String>,
    /// 保留字段，特殊用途时使用。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ext_info: Option<String>,
    /// 来源上下文，用于透传用户请求信息，上传完成回调将返回该字段值，最长 250 个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub source_context: Option<String>,
    /// 媒体存储路径，以/开头。只有 FileID + Path 模式的子应用可以指定存储路径。示例值：`/dir1/a.mp4`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub media_storage_path: Option<String>,
    /// 标签。示例值：`["tag1"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tags: Option<Vec<String>>,
}

/// `PullUploadResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/35575>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PullUploadResponse {
    /// 拉取上传视频的任务 ID，可以通过该 ID 查询拉取上传任务的状态。
    pub task_id: Option<String>,
}
