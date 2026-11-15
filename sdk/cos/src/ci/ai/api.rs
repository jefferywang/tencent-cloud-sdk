//! AI 内容识别 API

use http::Method;

use super::super::CiService;
use super::*;
use crate::{
    CosError, CosRequest, CosResponse, CosResult, RequestOptions, RequestParts,
    ensure_non_empty_str, ensure_success, object::ObjectGetResponse,
};

impl<'a> CiService<'a> {
    // -----------------------------------------------------------------------
    // AI 服务 / 队列
    // -----------------------------------------------------------------------

    /// 开通 AI 内容识别服务（`POST /ai_bucket`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/116674>
    pub async fn create_ai_bucket(&self) -> CosResult<CosResponse<CreateAiBucketResult>> {
        let url = self.client.make_ci_url("ai_bucket")?;
        let request = self.client.simple_request(url, Method::POST);
        self.client.execute(request).await
    }

    /// 查询 AI 内容识别服务（`GET /ai_bucket`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/116675>
    pub async fn describe_ai_buckets(
        &self,
        opt: Option<DescribeAiBucketsOptions>,
    ) -> CosResult<CosResponse<DescribeAiBucketsResult>> {
        let url = self.client.make_ci_url("ai_bucket")?;
        let parts = RequestParts::from_options(opt.as_ref())?;
        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(parts.headers)
            .query(parts.query)
            .build();
        self.client.execute(request).await
    }

    /// 关闭 AI 内容识别服务（`DELETE /ai_bucket`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/121105>
    pub async fn delete_ai_bucket(&self) -> CosResult<CosResponse<DeleteAiBucketResult>> {
        let url = self.client.make_ci_url("ai_bucket")?;
        let request = self.client.simple_request(url, Method::DELETE);
        self.client.execute(request).await
    }

    /// 查询 AI 内容识别队列（`GET /ai_queue`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/121106>
    pub async fn describe_ai_queues(
        &self,
        opt: Option<DescribeAiQueuesOptions>,
    ) -> CosResult<CosResponse<DescribeAiQueuesResult>> {
        let url = self.client.make_ci_url("ai_queue")?;
        let parts = RequestParts::from_options(opt.as_ref())?;
        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(parts.headers)
            .query(parts.query)
            .build();
        self.client.execute(request).await
    }

    /// 更新 AI 内容识别队列（`PUT /ai_queue/{queueId}`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/116676>
    pub async fn update_ai_queue(
        &self,
        queue_id: impl Into<String>,
        req: UpdateAiQueueRequest,
    ) -> CosResult<CosResponse<UpdateAiQueueResult>> {
        let queue_id = queue_id.into();
        ensure_non_empty_str(&queue_id, "queue_id")?;
        ensure_non_empty_str(&req.name, "Name")?;
        ensure_non_empty_str(&req.state, "State")?;

        let url = self.client.make_ci_url(&format!("ai_queue/{queue_id}"))?;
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
    // 多模态分析
    // -----------------------------------------------------------------------

    /// 图片多模态分析（`POST /?ci-process=AIImageAnalysis`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/138401>
    pub async fn ai_image_analysis(
        &self,
        req: AiAnalysisRequest,
    ) -> CosResult<CosResponse<AiImageAnalysisResult>> {
        ensure_non_empty_str(&req.conf.r#type, "Conf.Type")?;
        if req.input.message.content.part.is_empty() {
            return Err(CosError::InvalidParameter(
                "Input.Message.Content.Part is required".into(),
            ));
        }
        self.post_ci_process_xml("AIImageAnalysis", &req).await
    }

    /// 视频多模态分析（`POST /?ci-process=AIMediaAnalysis`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/138402>
    pub async fn ai_media_analysis(
        &self,
        req: AiAnalysisRequest,
    ) -> CosResult<CosResponse<AiMediaAnalysisResult>> {
        ensure_non_empty_str(&req.conf.r#type, "Conf.Type")?;
        if req.input.message.content.part.is_empty() {
            return Err(CosError::InvalidParameter(
                "Input.Message.Content.Part is required".into(),
            ));
        }
        self.post_ci_process_xml("AIMediaAnalysis", &req).await
    }

    // -----------------------------------------------------------------------
    // 同步图像处理（返回图片二进制）
    // -----------------------------------------------------------------------

    /// 图片上色（`ci-process=AIImageColoring`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/115832>
    pub async fn ai_image_coloring(
        &self,
        key: impl Into<String>,
        opt: Option<AiDetectUrlOptions>,
    ) -> CosResult<ObjectGetResponse> {
        self.get_ci_process_binary(key, "AIImageColoring", opt.as_ref())
            .await
    }

    /// 图像超分（`ci-process=AISuperResolution`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/117793>
    pub async fn ai_super_resolution(
        &self,
        key: impl Into<String>,
        opt: Option<AiSuperResolutionOptions>,
    ) -> CosResult<ObjectGetResponse> {
        self.get_ci_process_binary(key, "AISuperResolution", opt.as_ref())
            .await
    }

    /// 图像增强（`ci-process=AIEnhanceImage`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/118340>
    pub async fn ai_enhance_image(
        &self,
        key: impl Into<String>,
        opt: Option<AiEnhanceImageOptions>,
    ) -> CosResult<ObjectGetResponse> {
        self.get_ci_process_binary(key, "AIEnhanceImage", opt.as_ref())
            .await
    }

    /// 图像智能裁剪（`ci-process=AIImageCrop`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/118341>
    pub async fn ai_image_crop(
        &self,
        key: impl Into<String>,
        opt: AiImageCropOptions,
    ) -> CosResult<ObjectGetResponse> {
        if opt.width <= 0 || opt.height <= 0 {
            return Err(CosError::InvalidParameter(
                "width and height must be positive".into(),
            ));
        }
        self.get_ci_process_binary(key, "AIImageCrop", Some(&opt))
            .await
    }

    /// 图像修复（`ci-process=ImageRepair`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/118342>
    pub async fn ai_image_repair(
        &self,
        key: impl Into<String>,
        opt: AiImageRepairOptions,
    ) -> CosResult<ObjectGetResponse> {
        let has_mask = opt.mask_pic.as_ref().is_some_and(|s| !s.is_empty())
            || opt.mask_poly.as_ref().is_some_and(|s| !s.is_empty());
        if !has_mask {
            return Err(CosError::InvalidParameter(
                "MaskPic or MaskPoly is required".into(),
            ));
        }
        self.get_ci_process_binary(key, "ImageRepair", Some(&opt))
            .await
    }

    /// 通用抠图（`ci-process=AIPicMatting`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/121122>
    pub async fn ai_pic_matting(
        &self,
        key: impl Into<String>,
        opt: Option<AiMattingOptions>,
    ) -> CosResult<ObjectGetResponse> {
        self.get_ci_process_binary(key, "AIPicMatting", opt.as_ref())
            .await
    }

    /// 商品抠图（`ci-process=GoodsMatting`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/117352>
    pub async fn goods_matting(
        &self,
        key: impl Into<String>,
        opt: Option<AiMattingOptions>,
    ) -> CosResult<ObjectGetResponse> {
        self.get_ci_process_binary(key, "GoodsMatting", opt.as_ref())
            .await
    }

    /// 人像抠图（`ci-process=AIPortraitMatting`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/121123>
    pub async fn ai_portrait_matting(
        &self,
        key: impl Into<String>,
        opt: Option<AiMattingOptions>,
    ) -> CosResult<ObjectGetResponse> {
        self.get_ci_process_binary(key, "AIPortraitMatting", opt.as_ref())
            .await
    }

    // -----------------------------------------------------------------------
    // 同步识别（返回 XML）
    // -----------------------------------------------------------------------

    /// 二维码识别（`ci-process=QRcode`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/116534>
    pub async fn detect_qrcode(
        &self,
        key: impl Into<String>,
        opt: Option<DetectQrcodeOptions>,
    ) -> CosResult<CosResponse<DetectQrcodeResult>> {
        self.get_ci_process_xml(key, "QRcode", opt.as_ref()).await
    }

    /// 二维码生成（`ci-process=qrcode-generate`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/121107>
    pub async fn generate_qrcode(
        &self,
        opt: GenerateQrcodeOptions,
    ) -> CosResult<CosResponse<GenerateQrcodeResult>> {
        ensure_non_empty_str(&opt.qrcode_content, "qrcode-content")?;
        self.get_ci_process_xml("", "qrcode-generate", Some(&opt))
            .await
    }

    /// 图片标签（`ci-process=detect-label`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/117371>
    pub async fn detect_label(
        &self,
        key: impl Into<String>,
        opt: Option<DetectLabelOptions>,
    ) -> CosResult<CosResponse<DetectLabelResult>> {
        self.get_ci_process_xml(key, "detect-label", opt.as_ref())
            .await
    }

    /// 图片质量评分（`ci-process=AssessQuality`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/116450>
    pub async fn assess_quality(
        &self,
        key: impl Into<String>,
    ) -> CosResult<CosResponse<AssessQualityResult>> {
        self.get_ci_process_xml(key, "AssessQuality", None::<&AiDetectUrlOptions>)
            .await
    }

    /// 人脸检测（`ci-process=DetectFace`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/115972>
    pub async fn detect_face(
        &self,
        key: impl Into<String>,
        opt: Option<DetectFaceOptions>,
    ) -> CosResult<CosResponse<DetectFaceResult>> {
        self.get_ci_process_xml(key, "DetectFace", opt.as_ref())
            .await
    }

    /// 人脸特效（`ci-process=face-effect`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/121109>
    pub async fn face_effect(
        &self,
        key: impl Into<String>,
        opt: FaceEffectOptions,
    ) -> CosResult<CosResponse<FaceEffectResult>> {
        ensure_non_empty_str(&opt.r#type, "type")?;
        self.get_ci_process_xml(key, "face-effect", Some(&opt))
            .await
    }

    /// 人体识别（`ci-process=AIBodyRecognition`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/115967>
    pub async fn ai_body_recognition(
        &self,
        key: impl Into<String>,
        opt: Option<AiBodyRecognitionOptions>,
    ) -> CosResult<CosResponse<AiBodyRecognitionResult>> {
        self.get_ci_process_xml(key, "AIBodyRecognition", opt.as_ref())
            .await
    }

    /// 车辆车牌识别（`ci-process=DetectCar`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/121116>
    pub async fn detect_car(
        &self,
        key: impl Into<String>,
    ) -> CosResult<CosResponse<DetectCarResult>> {
        self.get_ci_process_xml(key, "DetectCar", None::<&AiDetectUrlOptions>)
            .await
    }

    /// 同步 OCR（`ci-process=OCR`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/115974>
    pub async fn ocr(
        &self,
        key: impl Into<String>,
        opt: Option<OcrOptions>,
    ) -> CosResult<CosResponse<OcrResult>> {
        self.get_ci_process_xml(key, "OCR", opt.as_ref()).await
    }

    /// 身份证 OCR（`ci-process=IDCardOCR`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/121112>
    pub async fn id_card_ocr(
        &self,
        key: impl Into<String>,
        opt: Option<IdCardOcrOptions>,
    ) -> CosResult<CosResponse<IdCardOcrResult>> {
        self.get_ci_process_xml(key, "IDCardOCR", opt.as_ref())
            .await
    }

    /// 卡证字段定位（`ci-process=AILicenseRec`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/121118>
    pub async fn ai_license_rec(
        &self,
        key: impl Into<String>,
        opt: AiLicenseRecOptions,
    ) -> CosResult<CosResponse<AiLicenseRecResult>> {
        ensure_non_empty_str(&opt.card_type, "CardType")?;
        self.get_ci_process_xml(key, "AILicenseRec", Some(&opt))
            .await
    }

    // -----------------------------------------------------------------------
    // OCR / 卡证异步
    // -----------------------------------------------------------------------

    /// 创建 OCR 模板（`POST /template`，Tag=`ImageOCR`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/115978>
    pub async fn create_image_ocr_template(
        &self,
        req: CreateImageOcrTemplateRequest,
    ) -> CosResult<CosResponse<CreateImageOcrTemplateResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.name, "Name")?;
        self.post_template(req).await
    }

    /// 更新 OCR 模板（`PUT /template/{id}`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/115979>
    pub async fn update_image_ocr_template(
        &self,
        template_id: impl Into<String>,
        req: CreateImageOcrTemplateRequest,
    ) -> CosResult<CosResponse<CreateImageOcrTemplateResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.name, "Name")?;
        self.put_template(template_id, req).await
    }

    /// 提交 OCR 异步任务（Tag=`ImageOCR`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/115976>
    pub async fn create_image_ocr_job(
        &self,
        req: CreateImageOcrJobRequest,
    ) -> CosResult<CosResponse<CreateImageOcrJobResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.input.object, "Input.Object")?;
        if req
            .operation
            .template_id
            .as_ref()
            .is_none_or(|s| s.is_empty())
            && req.operation.image_ocr.is_none()
        {
            return Err(CosError::InvalidParameter(
                "Operation.TemplateId or Operation.ImageOCR is required".into(),
            ));
        }
        self.post_jobs(req).await
    }

    /// 提交卡证识别异步任务（Tag=`ImageLicenseRec`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/121120>
    pub async fn create_image_license_rec_job(
        &self,
        req: CreateImageLicenseRecJobRequest,
    ) -> CosResult<CosResponse<CreateImageLicenseRecJobResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.input.object, "Input.Object")?;
        ensure_non_empty_str(
            &req.operation.image_license_rec.card_type,
            "ImageLicenseRec.CardType",
        )?;
        self.post_jobs(req).await
    }

    /// 创建视频目标检测模板（`POST /template`，Tag=`VideoTargetRec`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/121130>
    pub async fn create_video_target_rec_template(
        &self,
        req: CreateVideoTargetRecTemplateRequest,
    ) -> CosResult<CosResponse<CreateVideoTargetRecTemplateResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.name, "Name")?;
        self.post_template(req).await
    }

    /// 更新视频目标检测模板（`PUT /template/{id}`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/121131>
    pub async fn update_video_target_rec_template(
        &self,
        template_id: impl Into<String>,
        req: CreateVideoTargetRecTemplateRequest,
    ) -> CosResult<CosResponse<CreateVideoTargetRecTemplateResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.name, "Name")?;
        self.put_template(template_id, req).await
    }

    /// 提交视频目标检测任务（Tag=`VideoTargetRec`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/121128>
    pub async fn create_video_target_rec_job(
        &self,
        req: CreateVideoTargetRecJobRequest,
    ) -> CosResult<CosResponse<CreateVideoTargetRecJobResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.input.object, "Input.Object")?;
        if req
            .operation
            .template_id
            .as_ref()
            .is_none_or(|s| s.is_empty())
            && req.operation.video_target_rec.is_none()
        {
            return Err(CosError::InvalidParameter(
                "Operation.TemplateId or Operation.VideoTargetRec is required".into(),
            ));
        }
        if req.operation.output.is_none() {
            return Err(CosError::InvalidParameter(
                "Operation.Output is required".into(),
            ));
        }
        self.post_jobs(req).await
    }

    /// 提交视频人像抠图任务（Tag=`SegmentVideoBody`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/121133>
    pub async fn create_segment_video_body_job(
        &self,
        req: CreateSegmentVideoBodyJobRequest,
    ) -> CosResult<CosResponse<CreateSegmentVideoBodyJobResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.input.object, "Input.Object")?;
        if req.operation.output.is_none() {
            return Err(CosError::InvalidParameter(
                "Operation.Output is required".into(),
            ));
        }
        self.post_jobs(req).await
    }

    // -----------------------------------------------------------------------
    // helpers
    // -----------------------------------------------------------------------

    async fn get_ci_process_binary(
        &self,
        key: impl Into<String>,
        process: &str,
        opt: Option<&impl RequestOptions>,
    ) -> CosResult<ObjectGetResponse> {
        let key = key.into();
        let url = self.client.make_bucket_url(&key)?;
        let mut parts = RequestParts::from_options(opt)?;
        parts.insert_query("ci-process", process);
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

    async fn get_ci_process_xml<T>(
        &self,
        key: impl Into<String>,
        process: &str,
        opt: Option<&impl RequestOptions>,
    ) -> CosResult<CosResponse<T>>
    where
        T: crate::FromHttpResponse,
    {
        let key = key.into();
        let url = self.client.make_bucket_url(&key)?;
        let mut parts = RequestParts::from_options(opt)?;
        parts.insert_query("ci-process", process);
        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(parts.headers)
            .query(parts.query)
            .build();
        self.client.execute(request).await
    }

    async fn post_ci_process_xml<Req, Res>(
        &self,
        process: &str,
        req: &Req,
    ) -> CosResult<CosResponse<Res>>
    where
        Req: serde::Serialize,
        Res: crate::FromHttpResponse,
    {
        let url = self.client.make_ci_url("")?;
        let mut parts = RequestParts::default();
        parts.insert_query("ci-process", process);
        parts.set_xml_body(req)?;
        let request = CosRequest::builder()
            .url(url)
            .method(Method::POST)
            .headers(parts.headers)
            .query(parts.query)
            .maybe_body(parts.body)
            .build();
        self.client.execute(request).await
    }
}
