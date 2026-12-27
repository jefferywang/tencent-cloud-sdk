//! 媒体处理同步接口类型
//!
//! 官方文档：
//! - videoinfo：COS <https://cloud.tencent.com/document/product/436/115303> · CI <https://cloud.tencent.com/document/product/460/49284>
//! - avinfo：COS <https://cloud.tencent.com/document/product/436/124611> · CI <https://cloud.tencent.com/document/product/460/124610>
//! - AIGC 元数据：COS <https://cloud.tencent.com/document/product/436/124902> · CI <https://cloud.tencent.com/document/product/460/122418>
//! - 私有 m3u8：COS <https://cloud.tencent.com/document/product/436/119459> · CI <https://cloud.tencent.com/document/product/460/63738>
//! - 同步转码：COS <https://cloud.tencent.com/document/product/436/120952> · CI <https://cloud.tencent.com/document/product/460/111765>
//! - 播放列表授权：COS <https://cloud.tencent.com/document/product/436/119469> · CI <https://cloud.tencent.com/document/product/460/113151>
//! - 同步截帧：COS <https://cloud.tencent.com/document/product/436/121040> · CI <https://cloud.tencent.com/document/product/460/49283>
//! - 更新 HLS Token：<https://cloud.tencent.com/document/product/460/81153>

use bon::Builder;
use tencent_cloud_cos_derive::CosOptions;

use super::params::{MediaAigcMetadata, MediaInfo};
use crate::FromHttpResponse;

/// 同步获取媒体信息响应（`ci-process=videoinfo`）
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeMediaInfoResult {
    #[serde(rename = "MediaInfo", default)]
    /// 媒体信息
    pub media_info: Option<MediaInfo>,
}

/// 查询 AIGC 元数据响应（JSON）
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "json")]
pub struct DescribeMediaAigcMetadataResult {
    #[serde(rename = "AIGC", default)]
    /// AIGC 元数据
    pub aigc: Option<MediaAigcMetadata>,
}

/// 私有 m3u8 选项
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct GetPrivateM3u8Options {
    /// 凭证有效期（秒），[3600, 43200]
    #[cos(query = "expires")]
    pub expires: i32,
    #[builder(into)]
    #[cos(query = "StartTimeOffset")]
    /// 起始时间偏移（秒）
    pub start_time_offset: Option<String>,
    #[builder(into)]
    #[cos(query = "EndTimeOffset")]
    /// 结束时间偏移（秒）
    pub end_time_offset: Option<String>,
    #[builder(into)]
    #[cos(query = "user-data")]
    /// 透传用户信息
    pub user_data: Option<String>,
}

/// 更新 HLS 解密 Token 选项（`ci-process=modifym3u8token`）
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct ModifyM3u8TokenOptions {
    /// 嵌入 key URI 的 token，长度小于 2048 个 UTF-8 字符
    #[builder(into)]
    #[cos(query = "token")]
    pub token: String,
    /// 对象版本 ID
    #[builder(into)]
    #[cos(query = "versionId")]
    pub version_id: Option<String>,
}

/// 同步转码选项（Gif/Live → mp4）
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct SyncConvertOptions {
    /// 输出格式，当前仅 `mp4`
    #[builder(into)]
    #[cos(query = "format")]
    pub format: String,
    #[cos(query = "width")]
    /// 宽度
    pub width: Option<i32>,
    #[cos(query = "height")]
    /// 高度
    pub height: Option<i32>,
}

/// 获取播放列表下载权限选项
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct GetPlayListOptions {
    #[cos(query = "expires")]
    /// 凭证有效期（秒）
    pub expires: i32,
    #[cos(query = "exper")]
    /// 试看时长
    pub exper: Option<i32>,
    #[builder(into)]
    #[cos(query = "user-data")]
    /// 透传用户信息
    pub user_data: Option<String>,
}

/// avinfo 选项
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct DescribeAvInfoOptions {
    /// 设为 `1` 时按 video/audio 拆分
    #[builder(into)]
    #[cos(query = "magicvar")]
    pub magicvar: Option<String>,
}

use http::Method;
use serde_json::Value;

use super::super::CiService;
use super::*;
use crate::{
    CosError, CosRequest, CosResponse, CosResult, FromResponseHeaders, RequestParts, ResponseMeta,
    ensure_non_empty_str, ensure_success, object::ObjectGetResponse,
};

impl<'a> CiService<'a> {
    // -----------------------------------------------------------------------
    // 同步处理
    // -----------------------------------------------------------------------

    /// 获取媒体信息（同步，`ci-process=videoinfo`）
    ///
    /// - COS：<https://cloud.tencent.com/document/product/436/115303>
    /// - CI：<https://cloud.tencent.com/document/product/460/49284>
    pub async fn describe_media_info(
        &self,
        key: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeMediaInfoResult>> {
        let key = key.into();
        ensure_non_empty_str(&key, "key")?;
        let url = self.client.make_bucket_url(&key)?;
        let mut parts = RequestParts::default();
        parts.insert_query("ci-process", "videoinfo");
        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(parts.headers)
            .query(parts.query)
            .build();
        self.client.execute(request).await
    }

    /// 获取媒体信息 avinfo（同步 JSON，`ci-process=avinfo`）
    ///
    /// - COS：<https://cloud.tencent.com/document/product/436/124611>
    /// - CI：<https://cloud.tencent.com/document/product/460/124610>
    pub async fn describe_av_info(
        &self,
        key: impl Into<String>,
        opt: Option<DescribeAvInfoOptions>,
    ) -> CosResult<CosResponse<Value>> {
        let key = key.into();
        ensure_non_empty_str(&key, "key")?;
        let url = self.client.make_bucket_url(&key)?;
        let mut parts = RequestParts::from_options(opt.as_ref())?;
        parts.insert_query("ci-process", "avinfo");
        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(parts.headers)
            .query(parts.query)
            .build();

        let resp = self.client.send(&request).await?;
        let resp = ensure_success(resp).await?;
        let status_code = resp.status().as_u16();
        let headers = resp.headers().clone();
        let body = resp.bytes().await.map_err(crate::CosError::http)?;
        let data: Value = serde_json::from_slice(&body)?;
        Ok(CosResponse {
            data,
            status_code,
            headers: ResponseMeta::from_headers(&headers)?,
        })
    }

    /// 查询 AIGC 音视频元数据（`ci-process=MediaAIGCMetadata`）
    ///
    /// - COS：<https://cloud.tencent.com/document/product/436/124902>
    /// - CI：<https://cloud.tencent.com/document/product/460/122418>
    pub async fn describe_media_aigc_metadata(
        &self,
        key: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeMediaAigcMetadataResult>> {
        let key = key.into();
        ensure_non_empty_str(&key, "key")?;
        let url = self.client.make_bucket_url(&key)?;
        let mut parts = RequestParts::default();
        parts.insert_query("ci-process", "MediaAIGCMetadata");
        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(parts.headers)
            .query(parts.query)
            .build();
        self.client.execute(request).await
    }

    /// 获取私有 m3u8（`ci-process=pm3u8`）
    ///
    /// - COS：<https://cloud.tencent.com/document/product/436/119459>
    /// - CI：<https://cloud.tencent.com/document/product/460/63738>
    pub async fn get_private_m3u8(
        &self,
        key: impl Into<String>,
        opt: GetPrivateM3u8Options,
    ) -> CosResult<ObjectGetResponse> {
        let key = key.into();
        ensure_non_empty_str(&key, "key")?;
        if !(3600..=43200).contains(&opt.expires) {
            return Err(CosError::InvalidParameter(
                "expires must be in [3600, 43200]".into(),
            ));
        }
        let url = self.client.make_bucket_url(&key)?;
        let mut parts = RequestParts::from_options(Some(&opt))?;
        parts.insert_query("ci-process", "pm3u8");
        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(parts.headers)
            .query(parts.query)
            .build();
        let resp = self.client.send(&request).await?;
        let resp = ensure_success(resp).await?;
        Ok(ObjectGetResponse::new(resp, false))
    }

    /// 同步转码（Gif/Live → mp4，`ci-process=convert`）
    ///
    /// - COS：<https://cloud.tencent.com/document/product/436/120952>
    /// - CI：<https://cloud.tencent.com/document/product/460/111765>
    pub async fn sync_convert(
        &self,
        key: impl Into<String>,
        opt: SyncConvertOptions,
    ) -> CosResult<ObjectGetResponse> {
        let key = key.into();
        ensure_non_empty_str(&key, "key")?;
        ensure_non_empty_str(&opt.format, "format")?;
        let url = self.client.make_bucket_url(&key)?;
        let mut parts = RequestParts::from_options(Some(&opt))?;
        parts.insert_query("ci-process", "convert");
        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(parts.headers)
            .query(parts.query)
            .build();
        let resp = self.client.send(&request).await?;
        let resp = ensure_success(resp).await?;
        Ok(ObjectGetResponse::new(resp, false))
    }

    /// 获取播放列表下载权限（`ci-process=getplaylist`）
    ///
    /// - COS：<https://cloud.tencent.com/document/product/436/119469>
    /// - CI：<https://cloud.tencent.com/document/product/460/113151>
    pub async fn get_play_list(
        &self,
        key: impl Into<String>,
        opt: GetPlayListOptions,
    ) -> CosResult<ObjectGetResponse> {
        let key = key.into();
        ensure_non_empty_str(&key, "key")?;
        if !(3600..=43200).contains(&opt.expires) {
            return Err(CosError::InvalidParameter(
                "expires must be in [3600, 43200]".into(),
            ));
        }
        let url = self.client.make_bucket_url(&key)?;
        let mut parts = RequestParts::from_options(Some(&opt))?;
        parts.insert_query("ci-process", "getplaylist");
        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(parts.headers)
            .query(parts.query)
            .build();
        let resp = self.client.send(&request).await?;
        let resp = ensure_success(resp).await?;
        Ok(ObjectGetResponse::new(resp, false))
    }

    /// 同步截帧（`ci-process=snapshot`）
    ///
    /// - COS：<https://cloud.tencent.com/document/product/436/121040>
    /// - CI：<https://cloud.tencent.com/document/product/460/49283>
    pub async fn get_snapshot(
        &self,
        key: impl Into<String>,
        opt: GetSnapshotOptions,
    ) -> CosResult<ObjectGetResponse> {
        let key = key.into();
        ensure_non_empty_str(&key, "key")?;
        let url = self.client.make_bucket_url(&key)?;
        let mut parts = RequestParts::from_options(Some(&opt))?;
        parts.insert_query("ci-process", "snapshot");
        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(parts.headers)
            .query(parts.query)
            .build();
        let resp = self.client.send(&request).await?;
        let resp = ensure_success(resp).await?;
        Ok(ObjectGetResponse::new(resp, false))
    }

    /// 更新加密 M3U8 的解密 Token（`ci-process=modifym3u8token`）
    ///
    /// 响应体为改写后的 m3u8 文本。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/460/81153>
    pub async fn modify_m3u8_token(
        &self,
        key: impl Into<String>,
        opt: ModifyM3u8TokenOptions,
    ) -> CosResult<ObjectGetResponse> {
        let key = key.into();
        ensure_non_empty_str(&key, "key")?;
        ensure_non_empty_str(&opt.token, "token")?;
        if opt.token.chars().count() >= 2048 {
            return Err(CosError::InvalidParameter(
                "token must be shorter than 2048 UTF-8 characters".into(),
            ));
        }
        let url = self.client.make_bucket_url(&key)?;
        let mut parts = RequestParts::from_options(Some(&opt))?;
        parts.insert_query("ci-process", "modifym3u8token");
        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(parts.headers)
            .query(parts.query)
            .build();
        let resp = self.client.send(&request).await?;
        let resp = ensure_success(resp).await?;
        Ok(ObjectGetResponse::new(resp, false))
    }
}
