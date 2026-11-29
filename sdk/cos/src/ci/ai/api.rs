//! AI 内容识别 API

use http::Method;

use super::super::CiService;
use super::*;
use crate::{
    CosRequest, CosResponse, CosResult, RequestOptions, RequestParts, Validate,
    ci::{PicOperationRule, PicOperations},
    ensure_non_empty_str, ensure_success,
    object::ObjectGetResponse,
};

impl<'a> CiService<'a> {
    // -----------------------------------------------------------------------
    // AI 服务 / 队列
    // -----------------------------------------------------------------------

    /// 开通 AI 内容识别服务（`POST /ai_bucket`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/116674>
    /// - CI：<https://cloud.tencent.com/document/product/460/79593>
    pub async fn create_ai_bucket(&self) -> CosResult<CosResponse<CreateAiBucketResult>> {
        let url = self.client.make_ci_url("ai_bucket")?;
        let request = self.client.simple_request(url, Method::POST);
        self.client.execute(request).await
    }

    /// 查询 AI 内容识别服务（`GET /ai_bucket`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/116675>
    /// - CI：<https://cloud.tencent.com/document/product/460/79594>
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
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/121105>
    /// - CI：<https://cloud.tencent.com/document/product/460/95752>
    pub async fn delete_ai_bucket(&self) -> CosResult<CosResponse<DeleteAiBucketResult>> {
        let url = self.client.make_ci_url("ai_bucket")?;
        let request = self.client.simple_request(url, Method::DELETE);
        self.client.execute(request).await
    }

    /// 查询 AI 内容识别队列（`GET /ai_queue`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/121106>
    /// - CI：<https://cloud.tencent.com/document/product/460/79394>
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
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/116676>
    /// - CI：<https://cloud.tencent.com/document/product/460/79397>
    pub async fn update_ai_queue(
        &self,
        queue_id: impl Into<String>,
        req: UpdateAiQueueRequest,
    ) -> CosResult<CosResponse<UpdateAiQueueResult>> {
        let queue_id = queue_id.into();
        ensure_non_empty_str(&queue_id, "queue_id")?;
        req.validate()?;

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
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/138401>
    /// - CI：<https://cloud.tencent.com/document/product/460/134575>
    pub async fn ai_image_analysis(
        &self,
        req: AiAnalysisRequest,
    ) -> CosResult<CosResponse<AiImageAnalysisResult>> {
        req.validate()?;
        self.post_ci_process_xml("AIImageAnalysis", &req).await
    }

    /// 视频多模态分析（`POST /?ci-process=AIMediaAnalysis`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/138402>
    /// - CI：<https://cloud.tencent.com/document/product/460/136880>
    pub async fn ai_media_analysis(
        &self,
        req: AiAnalysisRequest,
    ) -> CosResult<CosResponse<AiMediaAnalysisResult>> {
        req.validate()?;
        self.post_ci_process_xml("AIMediaAnalysis", &req).await
    }

    // -----------------------------------------------------------------------
    // 同步图像处理（返回图片二进制）
    // -----------------------------------------------------------------------

    /// 图片上色（`ci-process=AIImageColoring`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/115832>
    /// - CI：<https://cloud.tencent.com/document/product/460/83794>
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
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/117793>
    /// - CI：<https://cloud.tencent.com/document/product/460/83793>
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
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/118340>
    /// - CI：<https://cloud.tencent.com/document/product/460/83792>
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
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/118341>
    /// - CI：<https://cloud.tencent.com/document/product/460/83791>
    pub async fn ai_image_crop(
        &self,
        key: impl Into<String>,
        opt: AiImageCropOptions,
    ) -> CosResult<ObjectGetResponse> {
        opt.validate()?;
        self.get_ci_process_binary(key, "AIImageCrop", Some(&opt))
            .await
    }

    /// 图像修复（`ci-process=ImageRepair`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/118342>
    /// - CI：<https://cloud.tencent.com/document/product/460/79042>
    pub async fn ai_image_repair(
        &self,
        key: impl Into<String>,
        opt: AiImageRepairOptions,
    ) -> CosResult<ObjectGetResponse> {
        opt.validate()?;
        self.get_ci_process_binary(key, "ImageRepair", Some(&opt))
            .await
    }

    /// 通用抠图（`ci-process=AIPicMatting`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/121122>
    /// - CI：<https://cloud.tencent.com/document/product/460/63227>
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
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/117352>
    /// - CI：<https://cloud.tencent.com/document/product/460/79735>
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
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/121123>
    /// - CI：<https://cloud.tencent.com/document/product/460/106751>
    pub async fn ai_portrait_matting(
        &self,
        key: impl Into<String>,
        opt: Option<AiMattingOptions>,
    ) -> CosResult<ObjectGetResponse> {
        self.get_ci_process_binary(key, "AIPortraitMatting", opt.as_ref())
            .await
    }

    /// 人脸智能美颜（`ci-process=AIFaceBeauty`）
    ///
    /// 返回处理后的图片二进制。上传时 / 云上持久化可对 `Pic-Operations` 使用
    /// `ci-process=AIFaceBeauty`（见 [`image_process`](CiService::image_process)）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/460/102258>
    pub async fn ai_face_beauty(
        &self,
        key: impl Into<String>,
        opt: Option<AiFaceBeautyOptions>,
    ) -> CosResult<ObjectGetResponse> {
        if let Some(opt) = opt.as_ref() {
            opt.validate()?;
        }
        self.get_ci_process_binary(key, "AIFaceBeauty", opt.as_ref())
            .await
    }

    /// 图片智能打码（云上数据处理，`POST /{key}?image_process` + `ImageTargetRec`）
    ///
    /// 仅支持上传时 / 云上 `Pic-Operations`，不支持下载时 GET。上传时处理可将
    /// [`ImageTargetRecOptions::rule_string`] 写入 `Pic-Operations.rules[].rule`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/460/118934>
    pub async fn image_target_rec(
        &self,
        key: impl Into<String>,
        opt: ImageTargetRecOptions,
    ) -> CosResult<CosResponse<ImageTargetRecUploadResult>> {
        let key = key.into();
        ensure_non_empty_str(&key, "key")?;
        opt.validate()?;

        let ops = PicOperations {
            is_pic_info: opt.is_pic_info,
            rules: vec![PicOperationRule {
                bucket: opt.bucket.clone(),
                fileid: opt.fileid.clone(),
                rule: opt.rule_string(),
            }],
        };

        let url = self.client.make_bucket_url(&key)?;
        let mut parts = RequestParts::default();
        parts.insert_query("image_process", "");
        parts.insert_header("pic-operations", &ops.to_json()?)?;

        let request = CosRequest::builder()
            .url(url)
            .method(Method::POST)
            .headers(parts.headers)
            .query(parts.query)
            .build();

        self.client.execute(request).await
    }

    // -----------------------------------------------------------------------
    // 同步识别（返回 XML）
    // -----------------------------------------------------------------------

    /// 二维码识别（`ci-process=QRcode`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/116534>
    /// - CI：<https://cloud.tencent.com/document/product/460/37513>
    pub async fn detect_qrcode(
        &self,
        key: impl Into<String>,
        opt: Option<DetectQrcodeOptions>,
    ) -> CosResult<CosResponse<DetectQrcodeResult>> {
        self.get_ci_process_xml(key, "QRcode", opt.as_ref()).await
    }

    /// 二维码生成（`ci-process=qrcode-generate`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/121107>
    /// - CI：<https://cloud.tencent.com/document/product/460/53491>
    pub async fn generate_qrcode(
        &self,
        opt: GenerateQrcodeOptions,
    ) -> CosResult<CosResponse<GenerateQrcodeResult>> {
        opt.validate()?;
        self.get_ci_process_xml("", "qrcode-generate", Some(&opt))
            .await
    }

    /// 图片标签（`ci-process=detect-label`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/117371>
    /// - CI：<https://cloud.tencent.com/document/product/460/39082>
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
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/116450>
    /// - CI：<https://cloud.tencent.com/document/product/460/63228>
    pub async fn assess_quality(
        &self,
        key: impl Into<String>,
    ) -> CosResult<CosResponse<AssessQualityResult>> {
        self.get_ci_process_xml(key, "AssessQuality", None::<&AiDetectUrlOptions>)
            .await
    }

    /// 人脸检测（`ci-process=DetectFace`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/115972>
    /// - CI：<https://cloud.tencent.com/document/product/460/63223>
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
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/121109>
    /// - CI：<https://cloud.tencent.com/document/product/460/47197>
    pub async fn face_effect(
        &self,
        key: impl Into<String>,
        opt: FaceEffectOptions,
    ) -> CosResult<CosResponse<FaceEffectResult>> {
        opt.validate()?;
        self.get_ci_process_xml(key, "face-effect", Some(&opt))
            .await
    }

    /// 人体识别（`ci-process=AIBodyRecognition`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/115967>
    /// - CI：<https://cloud.tencent.com/document/product/460/83196>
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
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/121116>
    /// - CI：<https://cloud.tencent.com/document/product/460/63225>
    pub async fn detect_car(
        &self,
        key: impl Into<String>,
    ) -> CosResult<CosResponse<DetectCarResult>> {
        self.get_ci_process_xml(key, "DetectCar", None::<&AiDetectUrlOptions>)
            .await
    }

    /// 宠物识别（`ci-process=detect-pet`）
    ///
    /// 与 Go SDK 的 `DetectPet` 对应；`EffectPet` 为同一 REST、无 `detect-url` 的旧封装。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/460/95753>
    pub async fn detect_pet(
        &self,
        key: impl Into<String>,
        opt: Option<AiDetectUrlOptions>,
    ) -> CosResult<CosResponse<DetectPetResult>> {
        self.get_ci_process_xml(key, "detect-pet", opt.as_ref())
            .await
    }

    /// 图像主体检测（`ci-process=AIObjectDetect`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/460/97979>
    pub async fn ai_object_detect(
        &self,
        key: impl Into<String>,
        opt: Option<AiDetectUrlOptions>,
    ) -> CosResult<CosResponse<AiObjectDetectResult>> {
        self.get_ci_process_xml(key, "AIObjectDetect", opt.as_ref())
            .await
    }

    /// 游戏场景识别（`ci-process=AIGameRec`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/460/93153>
    pub async fn ai_game_rec(
        &self,
        key: impl Into<String>,
        opt: Option<AiDetectUrlOptions>,
    ) -> CosResult<CosResponse<AiGameRecResult>> {
        self.get_ci_process_xml(key, "AIGameRec", opt.as_ref())
            .await
    }

    /// 开通以图搜图（旧版，`POST /ImageSearchBucket`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/460/63899>
    pub async fn create_image_search_bucket(
        &self,
        req: CreateImageSearchBucketRequest,
    ) -> CosResult<CosResponse<()>> {
        req.validate()?;
        let url = self.client.make_ci_url("ImageSearchBucket")?;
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

    /// 添加图库图片（`POST /{key}?ci-process=ImageSearch&action=AddImage`）
    ///
    /// `key` 为桶内待入库对象。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/460/63900>
    pub async fn add_search_image(
        &self,
        key: impl Into<String>,
        req: AddSearchImageRequest,
    ) -> CosResult<CosResponse<()>> {
        let key = key.into();
        ensure_non_empty_str(&key, "key")?;
        req.validate()?;
        let url = self.client.make_bucket_url(&key)?;
        let mut parts = RequestParts::default();
        parts.insert_query("ci-process", "ImageSearch");
        parts.insert_query("action", "AddImage");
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

    /// 以图搜图检索（`GET /{key}?ci-process=ImageSearch&action=SearchImage`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/460/63901>
    pub async fn search_image(
        &self,
        key: impl Into<String>,
        opt: Option<SearchImageOptions>,
    ) -> CosResult<CosResponse<SearchImageResult>> {
        let key = key.into();
        ensure_non_empty_str(&key, "key")?;
        if let Some(opt) = opt.as_ref() {
            opt.validate()?;
        }
        let url = self.client.make_bucket_url(&key)?;
        let mut parts = RequestParts::from_options(opt.as_ref())?;
        parts.insert_query("ci-process", "ImageSearch");
        parts.insert_query("action", "SearchImage");
        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(parts.headers)
            .query(parts.query)
            .build();
        self.client.execute(request).await
    }

    /// 删除图库图片（`POST /?ci-process=ImageSearch&action=DeleteImage`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/460/63902>
    pub async fn delete_search_image(
        &self,
        req: DeleteSearchImageRequest,
    ) -> CosResult<CosResponse<()>> {
        req.validate()?;
        let url = self.client.make_bucket_url("")?;
        let mut parts = RequestParts::default();
        parts.insert_query("ci-process", "ImageSearch");
        parts.insert_query("action", "DeleteImage");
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

    /// 同步 OCR（`ci-process=OCR`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/115974>
    /// - CI：<https://cloud.tencent.com/document/product/460/48638>
    pub async fn ocr(
        &self,
        key: impl Into<String>,
        opt: Option<OcrOptions>,
    ) -> CosResult<CosResponse<OcrResult>> {
        self.get_ci_process_xml(key, "OCR", opt.as_ref()).await
    }

    /// 身份证 OCR（`ci-process=IDCardOCR`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/121112>
    /// - CI：<https://cloud.tencent.com/document/product/460/96767>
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
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/121118>
    /// - CI：<https://cloud.tencent.com/document/product/460/117369>
    pub async fn ai_license_rec(
        &self,
        key: impl Into<String>,
        opt: AiLicenseRecOptions,
    ) -> CosResult<CosResponse<AiLicenseRecResult>> {
        opt.validate()?;
        self.get_ci_process_xml(key, "AILicenseRec", Some(&opt))
            .await
    }

    // -----------------------------------------------------------------------
    // OCR / 卡证异步
    // -----------------------------------------------------------------------

    /// 创建 OCR 模板（`POST /template`，Tag=`ImageOCR`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/115978>
    /// - CI：<https://cloud.tencent.com/document/product/460/102056>
    pub async fn create_image_ocr_template(
        &self,
        req: CreateImageOcrTemplateRequest,
    ) -> CosResult<CosResponse<CreateImageOcrTemplateResult>> {
        req.validate()?;
        self.post_template(req).await
    }

    /// 更新 OCR 模板（`PUT /template/{id}`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/115979>
    /// - CI：<https://cloud.tencent.com/document/product/460/102175>
    pub async fn update_image_ocr_template(
        &self,
        template_id: impl Into<String>,
        req: CreateImageOcrTemplateRequest,
    ) -> CosResult<CosResponse<CreateImageOcrTemplateResult>> {
        req.validate()?;
        self.put_template(template_id, req).await
    }

    /// 提交 OCR 异步任务（Tag=`ImageOCR`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/115976>
    /// - CI：<https://cloud.tencent.com/document/product/460/102257>
    pub async fn create_image_ocr_job(
        &self,
        req: CreateImageOcrJobRequest,
    ) -> CosResult<CosResponse<CreateImageOcrJobResult>> {
        req.validate()?;
        self.post_jobs(req).await
    }

    /// 提交卡证识别异步任务（Tag=`ImageLicenseRec`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/121120>
    /// - CI：<https://cloud.tencent.com/document/product/460/106750>
    pub async fn create_image_license_rec_job(
        &self,
        req: CreateImageLicenseRecJobRequest,
    ) -> CosResult<CosResponse<CreateImageLicenseRecJobResult>> {
        req.validate()?;
        self.post_jobs(req).await
    }

    /// 创建视频目标检测模板（`POST /template`，Tag=`VideoTargetRec`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/121130>
    /// - CI：<https://cloud.tencent.com/document/product/460/84736>
    pub async fn create_video_target_rec_template(
        &self,
        req: CreateVideoTargetRecTemplateRequest,
    ) -> CosResult<CosResponse<CreateVideoTargetRecTemplateResult>> {
        req.validate()?;
        self.post_template(req).await
    }

    /// 更新视频目标检测模板（`PUT /template/{id}`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/121131>
    /// - CI：<https://cloud.tencent.com/document/product/460/84760>
    pub async fn update_video_target_rec_template(
        &self,
        template_id: impl Into<String>,
        req: CreateVideoTargetRecTemplateRequest,
    ) -> CosResult<CosResponse<CreateVideoTargetRecTemplateResult>> {
        req.validate()?;
        self.put_template(template_id, req).await
    }

    /// 提交视频目标检测任务（Tag=`VideoTargetRec`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/121128>
    /// - CI：<https://cloud.tencent.com/document/product/460/84801>
    pub async fn create_video_target_rec_job(
        &self,
        req: CreateVideoTargetRecJobRequest,
    ) -> CosResult<CosResponse<CreateVideoTargetRecJobResult>> {
        req.validate()?;
        self.post_jobs(req).await
    }

    /// 提交视频人像抠图任务（Tag=`SegmentVideoBody`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/121133>
    /// - CI：<https://cloud.tencent.com/document/product/460/83973>
    pub async fn create_segment_video_body_job(
        &self,
        req: CreateSegmentVideoBodyJobRequest,
    ) -> CosResult<CosResponse<CreateSegmentVideoBodyJobResult>> {
        req.validate()?;
        self.post_jobs(req).await
    }

    // -----------------------------------------------------------------------
    // 类型化查询
    // -----------------------------------------------------------------------

    /// 查询 OCR 任务（类型化 [`ImageOcrJobDetail`]）
    pub async fn describe_image_ocr_job(
        &self,
        job_ids: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeImageOcrJobResult>> {
        self.describe_media_job_as(job_ids).await
    }

    /// 查询卡证识别任务（类型化 [`ImageLicenseRecJobDetail`]）
    pub async fn describe_image_license_rec_job(
        &self,
        job_ids: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeImageLicenseRecJobResult>> {
        self.describe_media_job_as(job_ids).await
    }

    /// 查询视频目标检测任务（类型化 [`VideoTargetRecJobDetail`]）
    pub async fn describe_video_target_rec_job(
        &self,
        job_ids: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeVideoTargetRecJobResult>> {
        self.describe_media_job_as(job_ids).await
    }

    /// 查询视频人像抠图任务（类型化 [`SegmentVideoBodyJobDetail`]）
    pub async fn describe_segment_video_body_job(
        &self,
        job_ids: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeSegmentVideoBodyJobResult>> {
        self.describe_media_job_as(job_ids).await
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
