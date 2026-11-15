//! 媒体处理 API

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
    // MediaBucket / PlayKey
    // -----------------------------------------------------------------------

    /// 开通媒体处理服务（`POST /mediabucket`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/115297>
    pub async fn create_media_bucket(&self) -> CosResult<CosResponse<CreateMediaBucketResult>> {
        let url = self.client.make_ci_url("mediabucket")?;
        let request = self.client.simple_request(url, Method::POST);
        self.client.execute(request).await
    }

    /// 查询媒体处理服务（`GET /mediabucket`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/115298>
    pub async fn describe_media_buckets(
        &self,
        opt: Option<DescribeMediaBucketsOptions>,
    ) -> CosResult<CosResponse<DescribeMediaBucketsResult>> {
        let url = self.client.make_ci_url("mediabucket")?;
        let parts = RequestParts::from_options(opt.as_ref())?;
        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(parts.headers)
            .query(parts.query)
            .build();
        self.client.execute(request).await
    }

    /// 关闭媒体处理服务（`DELETE /mediabucket`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/115299>
    pub async fn delete_media_bucket(&self) -> CosResult<CosResponse<DeleteMediaBucketResult>> {
        let url = self.client.make_ci_url("mediabucket")?;
        let request = self.client.simple_request(url, Method::DELETE);
        self.client.execute(request).await
    }

    /// 查询 HLS 播放密钥（`GET /playKey`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/115309>
    pub async fn describe_media_play_key(&self) -> CosResult<CosResponse<MediaPlayKeyResult>> {
        let url = self.client.make_ci_url("playKey")?;
        let request = self.client.simple_request(url, Method::GET);
        self.client.execute(request).await
    }

    /// 更新 HLS 播放密钥（`PUT /playKey`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/115308>
    pub async fn update_media_play_key(
        &self,
        opt: UpdateMediaPlayKeyOptions,
    ) -> CosResult<CosResponse<MediaPlayKeyResult>> {
        if opt.master_play_key.as_ref().is_none_or(|s| s.is_empty())
            && opt.backup_play_key.as_ref().is_none_or(|s| s.is_empty())
        {
            return Err(CosError::InvalidParameter(
                "masterPlayKey or backupPlayKey is required".into(),
            ));
        }
        let url = self.client.make_ci_url("playKey")?;
        let parts = RequestParts::from_options(Some(&opt))?;
        let request = CosRequest::builder()
            .url(url)
            .method(Method::PUT)
            .headers(parts.headers)
            .query(parts.query)
            .build();
        self.client.execute(request).await
    }

    // -----------------------------------------------------------------------
    // 队列
    // -----------------------------------------------------------------------

    /// 查询媒体处理队列（`GET /queue`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/115300>
    pub async fn describe_media_queues(
        &self,
        opt: Option<DescribeMediaQueuesOptions>,
    ) -> CosResult<CosResponse<DescribeMediaQueuesResult>> {
        let url = self.client.make_ci_url("queue")?;
        let parts = RequestParts::from_options(opt.as_ref())?;
        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(parts.headers)
            .query(parts.query)
            .build();
        self.client.execute(request).await
    }

    /// 更新媒体处理队列（`PUT /queue/{queueId}`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/115301>
    pub async fn update_media_queue(
        &self,
        queue_id: impl Into<String>,
        req: UpdateMediaQueueRequest,
    ) -> CosResult<CosResponse<UpdateMediaQueueResult>> {
        let queue_id = queue_id.into();
        ensure_non_empty_str(&queue_id, "queue_id")?;
        ensure_non_empty_str(&req.name, "Name")?;
        ensure_non_empty_str(&req.state, "State")?;

        let url = self.client.make_ci_url(&format!("queue/{queue_id}"))?;
        let mut parts = RequestParts::default();
        parts.set_xml_body(&req)?;
        let request = CosRequest::builder()
            .url(url)
            .method(Method::PUT)
            .headers(parts.headers)
            .query(parts.query)
            .maybe_body(parts.body)
            .build();
        self.client.execute(request).await
    }

    // -----------------------------------------------------------------------
    // 同步处理
    // -----------------------------------------------------------------------

    /// 获取媒体信息（同步，`ci-process=videoinfo`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/115303>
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
    /// 官方文档：<https://cloud.tencent.com/document/product/436/124611>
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
        let body = resp.bytes().await?;
        let data: Value = serde_json::from_slice(&body)?;
        Ok(CosResponse {
            data,
            status_code,
            headers: ResponseMeta::from_headers(&headers)?,
        })
    }

    /// 查询 AIGC 音视频元数据（`ci-process=MediaAIGCMetadata`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/124902>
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
    /// 官方文档：<https://cloud.tencent.com/document/product/436/119459>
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
    /// 官方文档：<https://cloud.tencent.com/document/product/436/120952>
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
    /// 官方文档：<https://cloud.tencent.com/document/product/436/119469>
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
    /// 官方文档：<https://cloud.tencent.com/document/product/436/121040>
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

    // -----------------------------------------------------------------------
    // 模板
    // -----------------------------------------------------------------------

    /// 创建转码 / 极速高清 / Pro 模板（`POST /template`）
    ///
    /// Tag 默认 `Transcode`；可用 [`CreateMediaTranscodeTemplateRequest::high_speed_hd`] /
    /// [`CreateMediaTranscodeTemplateRequest::transcode_pro`] 切换。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/119463>
    pub async fn create_media_transcode_template(
        &self,
        req: CreateMediaTranscodeTemplateRequest,
    ) -> CosResult<CosResponse<CreateMediaTranscodeTemplateResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.name, "Name")?;
        ensure_non_empty_str(&req.container.format, "Container.Format")?;

        let url = self.client.make_ci_url("template")?;
        let mut parts = RequestParts::default();
        parts.set_xml_body(&req)?;
        let request = CosRequest::builder()
            .url(url)
            .method(Method::POST)
            .headers(parts.headers)
            .query(parts.query)
            .maybe_body(parts.body)
            .build();
        self.client.execute(request).await
    }

    /// 更新转码 / 极速高清 / Pro 模板（`PUT /template/{id}`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/119465>
    pub async fn update_media_transcode_template(
        &self,
        template_id: impl Into<String>,
        req: CreateMediaTranscodeTemplateRequest,
    ) -> CosResult<CosResponse<CreateMediaTranscodeTemplateResult>> {
        let template_id = template_id.into();
        ensure_non_empty_str(&template_id, "template_id")?;
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.name, "Name")?;
        ensure_non_empty_str(&req.container.format, "Container.Format")?;

        let url = self
            .client
            .make_ci_url(&format!("template/{template_id}"))?;
        let mut parts = RequestParts::default();
        parts.set_xml_body(&req)?;
        let request = CosRequest::builder()
            .url(url)
            .method(Method::PUT)
            .headers(parts.headers)
            .query(parts.query)
            .maybe_body(parts.body)
            .build();
        self.client.execute(request).await
    }

    /// 创建拼接模板（`POST /template`，Tag=`Concat`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/120961>
    pub async fn create_media_concat_template(
        &self,
        req: CreateMediaConcatTemplateRequest,
    ) -> CosResult<CosResponse<CreateMediaConcatTemplateResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.name, "Name")?;
        ensure_non_empty_str(&req.concat_template.container.format, "Container.Format")?;
        self.post_template(req).await
    }

    /// 更新拼接模板（`PUT /template/{id}`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/120962>
    pub async fn update_media_concat_template(
        &self,
        template_id: impl Into<String>,
        req: CreateMediaConcatTemplateRequest,
    ) -> CosResult<CosResponse<CreateMediaConcatTemplateResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.name, "Name")?;
        ensure_non_empty_str(&req.concat_template.container.format, "Container.Format")?;
        self.put_template(template_id, req).await
    }

    /// 创建精彩集锦模板（`POST /template`，Tag=`VideoMontage`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/115947>
    pub async fn create_media_video_montage_template(
        &self,
        req: CreateMediaVideoMontageTemplateRequest,
    ) -> CosResult<CosResponse<CreateMediaVideoMontageTemplateResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.name, "Name")?;
        ensure_non_empty_str(&req.container.format, "Container.Format")?;
        self.post_template(req).await
    }

    /// 更新精彩集锦模板（`PUT /template/{id}`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/120966>
    pub async fn update_media_video_montage_template(
        &self,
        template_id: impl Into<String>,
        req: CreateMediaVideoMontageTemplateRequest,
    ) -> CosResult<CosResponse<CreateMediaVideoMontageTemplateResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.name, "Name")?;
        ensure_non_empty_str(&req.container.format, "Container.Format")?;
        self.put_template(template_id, req).await
    }

    /// 创建截帧模板（`POST /template`，Tag=`Snapshot`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/121038>
    pub async fn create_media_snapshot_template(
        &self,
        req: CreateMediaSnapshotTemplateRequest,
    ) -> CosResult<CosResponse<CreateMediaSnapshotTemplateResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.name, "Name")?;
        ensure_non_empty_str(&req.snapshot.mode, "Snapshot.Mode")?;
        self.post_template(req).await
    }

    /// 更新截帧模板（`PUT /template/{id}`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/121039>
    pub async fn update_media_snapshot_template(
        &self,
        template_id: impl Into<String>,
        req: CreateMediaSnapshotTemplateRequest,
    ) -> CosResult<CosResponse<CreateMediaSnapshotTemplateResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.name, "Name")?;
        ensure_non_empty_str(&req.snapshot.mode, "Snapshot.Mode")?;
        self.put_template(template_id, req).await
    }

    /// 创建画质增强模板（`POST /template`，Tag=`VideoEnhance`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/121043>
    pub async fn create_media_video_enhance_template(
        &self,
        req: CreateMediaVideoEnhanceTemplateRequest,
    ) -> CosResult<CosResponse<CreateMediaVideoEnhanceTemplateResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.name, "Name")?;
        self.post_template(req).await
    }

    /// 更新画质增强模板（`PUT /template/{id}`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/121044>
    pub async fn update_media_video_enhance_template(
        &self,
        template_id: impl Into<String>,
        req: CreateMediaVideoEnhanceTemplateRequest,
    ) -> CosResult<CosResponse<CreateMediaVideoEnhanceTemplateResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.name, "Name")?;
        self.put_template(template_id, req).await
    }

    /// 创建明水印模板（`POST /template`，Tag=`Watermark`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/115921>
    pub async fn create_media_watermark_template(
        &self,
        req: CreateMediaWatermarkTemplateRequest,
    ) -> CosResult<CosResponse<CreateMediaWatermarkTemplateResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.name, "Name")?;
        ensure_non_empty_str(&req.watermark.r#type, "Watermark.Type")?;
        self.post_template(req).await
    }

    /// 更新明水印模板（`PUT /template/{id}`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/121047>
    pub async fn update_media_watermark_template(
        &self,
        template_id: impl Into<String>,
        req: CreateMediaWatermarkTemplateRequest,
    ) -> CosResult<CosResponse<CreateMediaWatermarkTemplateResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.name, "Name")?;
        ensure_non_empty_str(&req.watermark.r#type, "Watermark.Type")?;
        self.put_template(template_id, req).await
    }

    /// 创建动图模板（`POST /template`，Tag=`Animation`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/121057>
    pub async fn create_media_animation_template(
        &self,
        req: CreateMediaAnimationTemplateRequest,
    ) -> CosResult<CosResponse<CreateMediaAnimationTemplateResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.name, "Name")?;
        ensure_non_empty_str(&req.container.format, "Container.Format")?;
        self.post_template(req).await
    }

    /// 更新动图模板（`PUT /template/{id}`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/115923>
    pub async fn update_media_animation_template(
        &self,
        template_id: impl Into<String>,
        req: CreateMediaAnimationTemplateRequest,
    ) -> CosResult<CosResponse<CreateMediaAnimationTemplateResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.name, "Name")?;
        ensure_non_empty_str(&req.container.format, "Container.Format")?;
        self.put_template(template_id, req).await
    }

    /// 创建智能封面模板（`POST /template`，Tag=`SmartCover`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/121077>
    pub async fn create_media_smart_cover_template(
        &self,
        req: CreateMediaSmartCoverTemplateRequest,
    ) -> CosResult<CosResponse<CreateMediaSmartCoverTemplateResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.name, "Name")?;
        self.post_template(req).await
    }

    /// 更新智能封面模板（`PUT /template/{id}`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/121078>
    pub async fn update_media_smart_cover_template(
        &self,
        template_id: impl Into<String>,
        req: CreateMediaSmartCoverTemplateRequest,
    ) -> CosResult<CosResponse<CreateMediaSmartCoverTemplateResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.name, "Name")?;
        self.put_template(template_id, req).await
    }

    // -----------------------------------------------------------------------
    // 异步任务
    // -----------------------------------------------------------------------

    /// 提交音视频转码任务（Tag=`Transcode`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/119461>
    ///
    /// 闲时转码：设置 `Operation.FreeTranscode=true`（见
    /// <https://cloud.tencent.com/document/product/436/119476>）。
    /// 极速高清：传入极速高清模板 ID（见
    /// <https://cloud.tencent.com/document/product/436/119471>）。
    pub async fn create_media_transcode_job(
        &self,
        req: CreateMediaTranscodeJobRequest,
    ) -> CosResult<CosResponse<CreateMediaTranscodeJobResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.input.object, "Input.Object")?;
        if req
            .operation
            .template_id
            .as_ref()
            .is_none_or(|s| s.is_empty())
            && req.operation.transcode.is_none()
        {
            return Err(CosError::InvalidParameter(
                "Operation.TemplateId or Operation.Transcode is required".into(),
            ));
        }
        if req.operation.output.is_none() {
            return Err(CosError::InvalidParameter(
                "Operation.Output is required".into(),
            ));
        }
        self.post_jobs(req).await
    }

    /// 提交获取媒体信息任务（Tag=`MediaInfo`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/115305>
    pub async fn create_media_info_job(
        &self,
        req: CreateMediaInfoJobRequest,
    ) -> CosResult<CosResponse<CreateMediaInfoJobResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.input.object, "Input.Object")?;
        self.post_jobs(req).await
    }

    /// 生成边转边播播放列表（Tag=`GeneratePlayList`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/119468>
    pub async fn create_generate_play_list_job(
        &self,
        req: CreateGeneratePlayListJobRequest,
    ) -> CosResult<CosResponse<CreateGeneratePlayListJobResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.input.object, "Input.Object")?;
        ensure_non_empty_str(
            req.operation.output.object.as_deref().unwrap_or(""),
            "Operation.Output.Object",
        )?;
        self.post_jobs(req).await
    }

    /// 提交转封装 / 分段任务（Tag=`Segment`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/120954>
    pub async fn create_media_segment_job(
        &self,
        req: CreateMediaSegmentJobRequest,
    ) -> CosResult<CosResponse<CreateMediaSegmentJobResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.input.object, "Input.Object")?;
        if req
            .operation
            .segment
            .format
            .as_ref()
            .is_none_or(|s| s.is_empty())
            && req
                .operation
                .segment
                .duration
                .as_ref()
                .is_none_or(|s| s.is_empty())
            && req.operation.segment.aigc_metadata.is_none()
        {
            return Err(CosError::InvalidParameter(
                "Segment.Format, Duration or AIGCMetadata is required".into(),
            ));
        }
        self.post_jobs(req).await
    }

    /// 提交视频 DNA 任务（Tag=`DNA`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/115311>
    pub async fn create_media_dna_job(
        &self,
        req: CreateMediaDnaJobRequest,
    ) -> CosResult<CosResponse<CreateMediaDnaJobResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.input.object, "Input.Object")?;
        ensure_non_empty_str(&req.operation.dna_config.rule_type, "DnaConfig.RuleType")?;
        ensure_non_empty_str(&req.operation.dna_config.dna_db_id, "DnaConfig.DnaDbId")?;
        self.post_jobs(req).await
    }

    /// 提交音视频拼接任务（Tag=`Concat`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/120959>
    pub async fn create_media_concat_job(
        &self,
        req: CreateMediaConcatJobRequest,
    ) -> CosResult<CosResponse<CreateMediaConcatJobResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.input.object, "Input.Object")?;
        if req
            .operation
            .template_id
            .as_ref()
            .is_none_or(|s| s.is_empty())
            && req.operation.concat_template.is_none()
        {
            return Err(CosError::InvalidParameter(
                "Operation.TemplateId or Operation.ConcatTemplate is required".into(),
            ));
        }
        if req.operation.output.is_none() {
            return Err(CosError::InvalidParameter(
                "Operation.Output is required".into(),
            ));
        }
        self.post_jobs(req).await
    }

    /// 提交精彩集锦任务（Tag=`VideoMontage`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/120964>
    pub async fn create_media_video_montage_job(
        &self,
        req: CreateMediaVideoMontageJobRequest,
    ) -> CosResult<CosResponse<CreateMediaVideoMontageJobResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        let has_object = req.input.object.as_ref().is_some_and(|s| !s.is_empty());
        let has_url = req.input.url.as_ref().is_some_and(|s| !s.is_empty());
        if !has_object && !has_url {
            return Err(CosError::InvalidParameter(
                "Input.Object or Input.Url is required".into(),
            ));
        }
        if req
            .operation
            .template_id
            .as_ref()
            .is_none_or(|s| s.is_empty())
            && req.operation.video_montage.is_none()
        {
            return Err(CosError::InvalidParameter(
                "Operation.TemplateId or Operation.VideoMontage is required".into(),
            ));
        }
        if req.operation.output.is_none() {
            return Err(CosError::InvalidParameter(
                "Operation.Output is required".into(),
            ));
        }
        self.post_jobs(req).await
    }

    /// 提交截帧任务（Tag=`Snapshot`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/121036>
    pub async fn create_media_snapshot_job(
        &self,
        req: CreateMediaSnapshotJobRequest,
    ) -> CosResult<CosResponse<CreateMediaSnapshotJobResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.input.object, "Input.Object")?;
        if req
            .operation
            .template_id
            .as_ref()
            .is_none_or(|s| s.is_empty())
            && req.operation.snapshot.is_none()
        {
            return Err(CosError::InvalidParameter(
                "Operation.TemplateId or Operation.Snapshot is required".into(),
            ));
        }
        if req.operation.output.is_none() {
            return Err(CosError::InvalidParameter(
                "Operation.Output is required".into(),
            ));
        }
        self.post_jobs(req).await
    }

    /// 提交画质增强任务（Tag=`VideoEnhance`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/115918>
    pub async fn create_media_video_enhance_job(
        &self,
        req: CreateMediaVideoEnhanceJobRequest,
    ) -> CosResult<CosResponse<CreateMediaVideoEnhanceJobResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.input.object, "Input.Object")?;
        if req
            .operation
            .template_id
            .as_ref()
            .is_none_or(|s| s.is_empty())
            && req.operation.video_enhance.is_none()
        {
            return Err(CosError::InvalidParameter(
                "Operation.TemplateId or Operation.VideoEnhance is required".into(),
            ));
        }
        if req.operation.output.is_none() {
            return Err(CosError::InvalidParameter(
                "Operation.Output is required".into(),
            ));
        }
        self.post_jobs(req).await
    }

    /// 提交明水印任务（Tag=`Watermark`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/115919>
    pub async fn create_media_watermark_job(
        &self,
        req: CreateMediaWatermarkJobRequest,
    ) -> CosResult<CosResponse<CreateMediaWatermarkJobResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.input.object, "Input.Object")?;
        if req.operation.watermark_template_id.is_empty() && req.operation.watermark.is_empty() {
            return Err(CosError::InvalidParameter(
                "Operation.WatermarkTemplateId or Operation.Watermark is required".into(),
            ));
        }
        if req.operation.output.is_none() {
            return Err(CosError::InvalidParameter(
                "Operation.Output is required".into(),
            ));
        }
        self.post_jobs(req).await
    }

    /// 提交视频标签任务（Tag=`VideoTag`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/115920>
    pub async fn create_media_video_tag_job(
        &self,
        req: CreateMediaVideoTagJobRequest,
    ) -> CosResult<CosResponse<CreateMediaVideoTagJobResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.input.object, "Input.Object")?;
        ensure_non_empty_str(&req.operation.video_tag.scenario, "VideoTag.Scenario")?;
        self.post_jobs(req).await
    }

    /// 提交视频质量分析任务（Tag=`QualityEstimate`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/115922>
    pub async fn create_media_quality_estimate_job(
        &self,
        req: CreateMediaQualityEstimateJobRequest,
    ) -> CosResult<CosResponse<CreateMediaQualityEstimateJobResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.input.object, "Input.Object")?;
        self.post_jobs(req).await
    }

    /// 提交动图任务（Tag=`Animation`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/116104>
    pub async fn create_media_animation_job(
        &self,
        req: CreateMediaAnimationJobRequest,
    ) -> CosResult<CosResponse<CreateMediaAnimationJobResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.input.object, "Input.Object")?;
        if req
            .operation
            .template_id
            .as_ref()
            .is_none_or(|s| s.is_empty())
            && req.operation.animation.is_none()
        {
            return Err(CosError::InvalidParameter(
                "Operation.TemplateId or Operation.Animation is required".into(),
            ));
        }
        if req.operation.output.is_none() {
            return Err(CosError::InvalidParameter(
                "Operation.Output is required".into(),
            ));
        }
        self.post_jobs(req).await
    }

    /// 提交添加数字水印任务（Tag=`DigitalWatermark`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/115938>
    pub async fn create_media_digital_watermark_job(
        &self,
        req: CreateMediaDigitalWatermarkJobRequest,
    ) -> CosResult<CosResponse<CreateMediaDigitalWatermarkJobResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.input.object, "Input.Object")?;
        ensure_non_empty_str(
            &req.operation.digital_watermark.message,
            "DigitalWatermark.Message",
        )?;
        if req
            .operation
            .digital_watermark
            .r#type
            .as_ref()
            .is_none_or(|s| s.is_empty())
        {
            return Err(CosError::InvalidParameter(
                "DigitalWatermark.Type is required".into(),
            ));
        }
        if req
            .operation
            .digital_watermark
            .version
            .as_ref()
            .is_none_or(|s| s.is_empty())
        {
            return Err(CosError::InvalidParameter(
                "DigitalWatermark.Version is required".into(),
            ));
        }
        if req.operation.output.is_none() {
            return Err(CosError::InvalidParameter(
                "Operation.Output is required".into(),
            ));
        }
        self.post_jobs(req).await
    }

    /// 提交提取数字水印任务（Tag=`ExtractDigitalWatermark`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/115943>
    pub async fn create_media_extract_digital_watermark_job(
        &self,
        req: CreateMediaExtractDigitalWatermarkJobRequest,
    ) -> CosResult<CosResponse<CreateMediaExtractDigitalWatermarkJobResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.input.object, "Input.Object")?;
        ensure_non_empty_str(
            &req.operation.extract_digital_watermark.r#type,
            "ExtractDigitalWatermark.Type",
        )?;
        ensure_non_empty_str(
            &req.operation.extract_digital_watermark.version,
            "ExtractDigitalWatermark.Version",
        )?;
        self.post_jobs(req).await
    }

    /// 提交视频拆条任务（Tag=`SplitVideoParts`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/115933>
    pub async fn create_media_split_video_parts_job(
        &self,
        req: CreateMediaSplitVideoPartsJobRequest,
    ) -> CosResult<CosResponse<CreateMediaSplitVideoPartsJobResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.input.object, "Input.Object")?;
        ensure_non_empty_str(
            &req.operation.split_video_parts.mode,
            "SplitVideoParts.Mode",
        )?;
        self.post_jobs(req).await
    }

    /// 提交智能封面任务（Tag=`SmartCover`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/115944>
    pub async fn create_media_smart_cover_job(
        &self,
        req: CreateMediaSmartCoverJobRequest,
    ) -> CosResult<CosResponse<CreateMediaSmartCoverJobResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.input.object, "Input.Object")?;
        if req
            .operation
            .template_id
            .as_ref()
            .is_none_or(|s| s.is_empty())
            && req.operation.smart_cover.is_none()
        {
            return Err(CosError::InvalidParameter(
                "Operation.TemplateId or Operation.SmartCover is required".into(),
            ));
        }
        if req.operation.output.is_none() {
            return Err(CosError::InvalidParameter(
                "Operation.Output is required".into(),
            ));
        }
        self.post_jobs(req).await
    }

    /// 提交视频合成任务（Tag=`VideoSynthesis`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/115924>
    pub async fn create_media_video_synthesis_job(
        &self,
        req: CreateMediaVideoSynthesisJobRequest,
    ) -> CosResult<CosResponse<CreateMediaVideoSynthesisJobResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        if req.operation.video_synthesis.splice_info.is_empty() {
            return Err(CosError::InvalidParameter(
                "Operation.VideoSynthesis.SpliceInfo is required".into(),
            ));
        }
        if req
            .operation
            .transcode_template_id
            .as_ref()
            .is_none_or(|s| s.is_empty())
            && req.operation.transcode.is_none()
        {
            return Err(CosError::InvalidParameter(
                "Operation.TranscodeTemplateId or Operation.Transcode is required".into(),
            ));
        }
        if req.operation.output.is_none() {
            return Err(CosError::InvalidParameter(
                "Operation.Output is required".into(),
            ));
        }
        self.post_jobs(req).await
    }

    // -----------------------------------------------------------------------
    // DNA 库
    // -----------------------------------------------------------------------

    /// 查询 DNA 库列表（`GET /dnadb`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/115313>
    pub async fn describe_dna_dbs(
        &self,
        opt: Option<DescribeDnaDbsOptions>,
    ) -> CosResult<CosResponse<DescribeDnaDbsResult>> {
        let url = self.client.make_ci_url("dnadb")?;
        let parts = RequestParts::from_options(opt.as_ref())?;
        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(parts.headers)
            .query(parts.query)
            .build();
        self.client.execute(request).await
    }

    /// 查询 DNA 库文件列表（`GET /dnadb_files`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/115312>
    pub async fn describe_dna_db_files(
        &self,
        opt: DescribeDnaDbFilesOptions,
    ) -> CosResult<CosResponse<DescribeDnaDbFilesResult>> {
        ensure_non_empty_str(&opt.dna_db_id, "dnaDbId")?;
        let url = self.client.make_ci_url("dnadb_files")?;
        let parts = RequestParts::from_options(Some(&opt))?;
        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(parts.headers)
            .query(parts.query)
            .build();
        self.client.execute(request).await
    }

    pub(crate) async fn post_jobs<Req, Res>(&self, req: Req) -> CosResult<CosResponse<Res>>
    where
        Req: serde::Serialize,
        Res: crate::FromHttpResponse,
    {
        let url = self.client.make_ci_url("jobs")?;
        let mut parts = RequestParts::default();
        parts.set_xml_body(&req)?;
        let request = CosRequest::builder()
            .url(url)
            .method(Method::POST)
            .headers(parts.headers)
            .query(parts.query)
            .maybe_body(parts.body)
            .build();
        self.client.execute(request).await
    }

    pub(crate) async fn post_template<Req, Res>(&self, req: Req) -> CosResult<CosResponse<Res>>
    where
        Req: serde::Serialize,
        Res: crate::FromHttpResponse,
    {
        let url = self.client.make_ci_url("template")?;
        let mut parts = RequestParts::default();
        parts.set_xml_body(&req)?;
        let request = CosRequest::builder()
            .url(url)
            .method(Method::POST)
            .headers(parts.headers)
            .query(parts.query)
            .maybe_body(parts.body)
            .build();
        self.client.execute(request).await
    }

    pub(crate) async fn put_template<Req, Res>(
        &self,
        template_id: impl Into<String>,
        req: Req,
    ) -> CosResult<CosResponse<Res>>
    where
        Req: serde::Serialize,
        Res: crate::FromHttpResponse,
    {
        let template_id = template_id.into();
        ensure_non_empty_str(&template_id, "template_id")?;
        let url = self
            .client
            .make_ci_url(&format!("template/{template_id}"))?;
        let mut parts = RequestParts::default();
        parts.set_xml_body(&req)?;
        let request = CosRequest::builder()
            .url(url)
            .method(Method::PUT)
            .headers(parts.headers)
            .query(parts.query)
            .maybe_body(parts.body)
            .build();
        self.client.execute(request).await
    }
}
