//! 智能语音 API

use http::Method;

use super::super::CiService;
use super::*;
use crate::{CosRequest, CosResponse, CosResult, RequestParts, Validate, ensure_non_empty_str};

impl<'a> CiService<'a> {
    // -----------------------------------------------------------------------
    // 服务 / 队列
    // -----------------------------------------------------------------------

    /// 开通智能语音服务（`POST /asrbucket`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/120969>
    /// - CI：<https://cloud.tencent.com/document/product/460/95754>
    pub async fn create_asr_bucket(&self) -> CosResult<CosResponse<CreateAsrBucketResult>> {
        let url = self.client.make_ci_url("asrbucket")?;
        let request = self.client.simple_request(url, Method::POST);
        self.client.execute(request).await
    }

    /// 查询智能语音服务（`GET /asrbucket`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/120970>
    /// - CI：<https://cloud.tencent.com/document/product/460/46232>
    pub async fn describe_asr_buckets(
        &self,
        opt: Option<DescribeAsrBucketsOptions>,
    ) -> CosResult<CosResponse<DescribeAsrBucketsResult>> {
        let url = self.client.make_ci_url("asrbucket")?;
        let parts = RequestParts::from_options(opt.as_ref())?;
        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(parts.headers)
            .query(parts.query)
            .build();
        self.client.execute(request).await
    }

    /// 关闭智能语音服务（`DELETE /asrbucket`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/120971>
    /// - CI：<https://cloud.tencent.com/document/product/460/95755>
    pub async fn delete_asr_bucket(&self) -> CosResult<CosResponse<DeleteAsrBucketResult>> {
        let url = self.client.make_ci_url("asrbucket")?;
        let request = self.client.simple_request(url, Method::DELETE);
        self.client.execute(request).await
    }

    /// 查询智能语音队列（`GET /asrqueue`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/120972>
    /// - CI：<https://cloud.tencent.com/document/product/460/46234>
    pub async fn describe_asr_queues(
        &self,
        opt: Option<DescribeAsrQueuesOptions>,
    ) -> CosResult<CosResponse<DescribeAsrQueuesResult>> {
        let url = self.client.make_ci_url("asrqueue")?;
        let parts = RequestParts::from_options(opt.as_ref())?;
        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(parts.headers)
            .query(parts.query)
            .build();
        self.client.execute(request).await
    }

    /// 更新智能语音队列（`PUT /asrqueue/{queueId}`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/120973>
    /// - CI：<https://cloud.tencent.com/document/product/460/46235>
    pub async fn update_asr_queue(
        &self,
        queue_id: impl Into<String>,
        req: UpdateAsrQueueRequest,
    ) -> CosResult<CosResponse<UpdateAsrQueueResult>> {
        let queue_id = queue_id.into();
        ensure_non_empty_str(&queue_id, "queue_id")?;
        req.validate()?;

        let url = self.client.make_ci_url(&format!("asrqueue/{queue_id}"))?;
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
    // 人声分离
    // -----------------------------------------------------------------------

    /// 提交人声分离任务（Tag=`VoiceSeparate`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/120975>
    /// - CI：<https://cloud.tencent.com/document/product/460/84794>
    pub async fn create_voice_separate_job(
        &self,
        req: CreateVoiceSeparateJobRequest,
    ) -> CosResult<CosResponse<CreateVoiceSeparateJobResult>> {
        req.validate()?;
        self.post_jobs(req).await
    }

    /// 创建人声分离模板（`POST /template`，Tag=`VoiceSeparate`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/120977>
    /// - CI：<https://cloud.tencent.com/document/product/460/84500>
    pub async fn create_voice_separate_template(
        &self,
        req: CreateVoiceSeparateTemplateRequest,
    ) -> CosResult<CosResponse<CreateVoiceSeparateTemplateResult>> {
        req.validate()?;
        self.post_template(req).await
    }

    /// 更新人声分离模板（`PUT /template/{id}`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/120978>
    /// - CI：<https://cloud.tencent.com/document/product/460/84757>
    pub async fn update_voice_separate_template(
        &self,
        template_id: impl Into<String>,
        req: CreateVoiceSeparateTemplateRequest,
    ) -> CosResult<CosResponse<CreateVoiceSeparateTemplateResult>> {
        req.validate()?;
        self.put_template(template_id, req).await
    }

    // -----------------------------------------------------------------------
    // 音频降噪
    // -----------------------------------------------------------------------

    /// 提交音频降噪任务（Tag=`NoiseReduction`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/120980>
    /// - CI：<https://cloud.tencent.com/document/product/460/84796>
    pub async fn create_noise_reduction_job(
        &self,
        req: CreateNoiseReductionJobRequest,
    ) -> CosResult<CosResponse<CreateNoiseReductionJobResult>> {
        req.validate()?;
        self.post_jobs(req).await
    }

    /// 创建音频降噪模板（`POST /template`，Tag=`NoiseReduction`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/120982>
    /// - CI：<https://cloud.tencent.com/document/product/460/94315>
    pub async fn create_noise_reduction_template(
        &self,
        req: CreateNoiseReductionTemplateRequest,
    ) -> CosResult<CosResponse<CreateNoiseReductionTemplateResult>> {
        req.validate()?;
        self.post_template(req).await
    }

    /// 更新音频降噪模板（`PUT /template/{id}`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/120983>
    /// - CI：<https://cloud.tencent.com/document/product/460/94394>
    pub async fn update_noise_reduction_template(
        &self,
        template_id: impl Into<String>,
        req: CreateNoiseReductionTemplateRequest,
    ) -> CosResult<CosResponse<CreateNoiseReductionTemplateResult>> {
        req.validate()?;
        self.put_template(template_id, req).await
    }

    // -----------------------------------------------------------------------
    // 语音合成
    // -----------------------------------------------------------------------

    /// 提交语音合成任务（Tag=`Tts`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/120985>
    /// - CI：<https://cloud.tencent.com/document/product/460/84797>
    pub async fn create_tts_job(
        &self,
        req: CreateTtsJobRequest,
    ) -> CosResult<CosResponse<CreateTtsJobResult>> {
        req.validate()?;
        self.post_jobs(req).await
    }

    /// 创建语音合成模板（`POST /template`，Tag=`Tts`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/120987>
    /// - CI：<https://cloud.tencent.com/document/product/460/84499>
    pub async fn create_tts_template(
        &self,
        req: CreateTtsTemplateRequest,
    ) -> CosResult<CosResponse<CreateTtsTemplateResult>> {
        req.validate()?;
        self.post_template(req).await
    }

    /// 更新语音合成模板（`PUT /template/{id}`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/120988>
    /// - CI：<https://cloud.tencent.com/document/product/460/84758>
    pub async fn update_tts_template(
        &self,
        template_id: impl Into<String>,
        req: CreateTtsTemplateRequest,
    ) -> CosResult<CosResponse<CreateTtsTemplateResult>> {
        req.validate()?;
        self.put_template(template_id, req).await
    }

    // -----------------------------------------------------------------------
    // 语音识别
    // -----------------------------------------------------------------------

    /// 提交语音识别任务（Tag=`SpeechRecognition`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/120990>
    /// - CI：<https://cloud.tencent.com/document/product/460/84798>
    pub async fn create_speech_recognition_job(
        &self,
        req: CreateSpeechRecognitionJobRequest,
    ) -> CosResult<CosResponse<CreateSpeechRecognitionJobResult>> {
        req.validate()?;
        self.post_jobs(req).await
    }

    /// 创建语音识别模板（`POST /template`，Tag=`SpeechRecognition`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/120992>
    /// - CI：<https://cloud.tencent.com/document/product/460/84498>
    pub async fn create_speech_recognition_template(
        &self,
        req: CreateSpeechRecognitionTemplateRequest,
    ) -> CosResult<CosResponse<CreateSpeechRecognitionTemplateResult>> {
        req.validate()?;
        self.post_template(req).await
    }

    /// 更新语音识别模板（`PUT /template/{id}`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/120993>
    /// - CI：<https://cloud.tencent.com/document/product/460/84759>
    pub async fn update_speech_recognition_template(
        &self,
        template_id: impl Into<String>,
        req: CreateSpeechRecognitionTemplateRequest,
    ) -> CosResult<CosResponse<CreateSpeechRecognitionTemplateResult>> {
        req.validate()?;
        self.put_template(template_id, req).await
    }

    // -----------------------------------------------------------------------
    // 类型化查询（完整 Operation）
    // -----------------------------------------------------------------------

    /// 查询人声分离任务（类型化 [`VoiceSeparateJobDetail`]）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/120621>
    pub async fn describe_voice_separate_job(
        &self,
        job_ids: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeVoiceSeparateJobResult>> {
        self.describe_media_job_as(job_ids).await
    }

    /// 查询音频降噪任务（类型化 [`NoiseReductionJobDetail`]）
    pub async fn describe_noise_reduction_job(
        &self,
        job_ids: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeNoiseReductionJobResult>> {
        self.describe_media_job_as(job_ids).await
    }

    /// 查询语音合成任务（类型化 [`TtsJobDetail`]）
    pub async fn describe_tts_job(
        &self,
        job_ids: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeTtsJobResult>> {
        self.describe_media_job_as(job_ids).await
    }

    /// 查询语音识别任务（类型化 [`SpeechRecognitionJobDetail`]）
    pub async fn describe_speech_recognition_job(
        &self,
        job_ids: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeSpeechRecognitionJobResult>> {
        self.describe_media_job_as(job_ids).await
    }
}
