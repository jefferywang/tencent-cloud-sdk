//! 智能语音 API

use http::Method;

use super::super::CiService;
use super::*;
use crate::{CosError, CosRequest, CosResponse, CosResult, RequestParts, ensure_non_empty_str};

impl<'a> CiService<'a> {
    // -----------------------------------------------------------------------
    // 服务 / 队列
    // -----------------------------------------------------------------------

    /// 开通智能语音服务（`POST /asrbucket`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/120969>
    pub async fn create_asr_bucket(&self) -> CosResult<CosResponse<CreateAsrBucketResult>> {
        let url = self.client.make_ci_url("asrbucket")?;
        let request = self.client.simple_request(url, Method::POST);
        self.client.execute(request).await
    }

    /// 查询智能语音服务（`GET /asrbucket`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/120970>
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
    /// 官方文档：<https://cloud.tencent.com/document/product/436/120971>
    pub async fn delete_asr_bucket(&self) -> CosResult<CosResponse<DeleteAsrBucketResult>> {
        let url = self.client.make_ci_url("asrbucket")?;
        let request = self.client.simple_request(url, Method::DELETE);
        self.client.execute(request).await
    }

    /// 查询智能语音队列（`GET /asrqueue`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/120972>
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
    /// 官方文档：<https://cloud.tencent.com/document/product/436/120973>
    pub async fn update_asr_queue(
        &self,
        queue_id: impl Into<String>,
        req: UpdateAsrQueueRequest,
    ) -> CosResult<CosResponse<UpdateAsrQueueResult>> {
        let queue_id = queue_id.into();
        ensure_non_empty_str(&queue_id, "queue_id")?;
        ensure_non_empty_str(&req.name, "Name")?;
        ensure_non_empty_str(&req.state, "State")?;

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
    /// 官方文档：<https://cloud.tencent.com/document/product/436/120975>
    pub async fn create_voice_separate_job(
        &self,
        req: CreateVoiceSeparateJobRequest,
    ) -> CosResult<CosResponse<CreateVoiceSeparateJobResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.input.object, "Input.Object")?;
        if req
            .operation
            .template_id
            .as_ref()
            .is_none_or(|s| s.is_empty())
            && req.operation.voice_separate.is_none()
        {
            return Err(CosError::InvalidParameter(
                "Operation.TemplateId or Operation.VoiceSeparate is required".into(),
            ));
        }
        let out = req
            .operation
            .output
            .as_ref()
            .ok_or_else(|| CosError::InvalidParameter("Operation.Output is required".into()))?;
        let has_out = out.object.as_ref().is_some_and(|s| !s.is_empty())
            || out.au_object.as_ref().is_some_and(|s| !s.is_empty())
            || out.bass_object.as_ref().is_some_and(|s| !s.is_empty())
            || out.drum_object.as_ref().is_some_and(|s| !s.is_empty());
        if !has_out {
            return Err(CosError::InvalidParameter(
                "Output.Object/AuObject/BassObject/DrumObject is required".into(),
            ));
        }
        self.post_jobs(req).await
    }

    /// 创建人声分离模板（`POST /template`，Tag=`VoiceSeparate`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/120977>
    pub async fn create_voice_separate_template(
        &self,
        req: CreateVoiceSeparateTemplateRequest,
    ) -> CosResult<CosResponse<CreateVoiceSeparateTemplateResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.name, "Name")?;
        ensure_non_empty_str(&req.audio_mode, "AudioMode")?;
        self.post_template(req).await
    }

    /// 更新人声分离模板（`PUT /template/{id}`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/120978>
    pub async fn update_voice_separate_template(
        &self,
        template_id: impl Into<String>,
        req: CreateVoiceSeparateTemplateRequest,
    ) -> CosResult<CosResponse<CreateVoiceSeparateTemplateResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.name, "Name")?;
        ensure_non_empty_str(&req.audio_mode, "AudioMode")?;
        self.put_template(template_id, req).await
    }

    // -----------------------------------------------------------------------
    // 音频降噪
    // -----------------------------------------------------------------------

    /// 提交音频降噪任务（Tag=`NoiseReduction`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/120980>
    pub async fn create_noise_reduction_job(
        &self,
        req: CreateNoiseReductionJobRequest,
    ) -> CosResult<CosResponse<CreateNoiseReductionJobResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.input.object, "Input.Object")?;
        if req
            .operation
            .template_id
            .as_ref()
            .is_none_or(|s| s.is_empty())
            && req.operation.noise_reduction.is_none()
        {
            return Err(CosError::InvalidParameter(
                "Operation.TemplateId or Operation.NoiseReduction is required".into(),
            ));
        }
        if req.operation.output.is_none() {
            return Err(CosError::InvalidParameter(
                "Operation.Output is required".into(),
            ));
        }
        self.post_jobs(req).await
    }

    /// 创建音频降噪模板（`POST /template`，Tag=`NoiseReduction`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/120982>
    pub async fn create_noise_reduction_template(
        &self,
        req: CreateNoiseReductionTemplateRequest,
    ) -> CosResult<CosResponse<CreateNoiseReductionTemplateResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.name, "Name")?;
        self.post_template(req).await
    }

    /// 更新音频降噪模板（`PUT /template/{id}`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/120983>
    pub async fn update_noise_reduction_template(
        &self,
        template_id: impl Into<String>,
        req: CreateNoiseReductionTemplateRequest,
    ) -> CosResult<CosResponse<CreateNoiseReductionTemplateResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.name, "Name")?;
        self.put_template(template_id, req).await
    }

    // -----------------------------------------------------------------------
    // 语音合成
    // -----------------------------------------------------------------------

    /// 提交语音合成任务（Tag=`Tts`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/120985>
    pub async fn create_tts_job(
        &self,
        req: CreateTtsJobRequest,
    ) -> CosResult<CosResponse<CreateTtsJobResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.operation.tts_config.input_type, "TtsConfig.InputType")?;
        ensure_non_empty_str(&req.operation.tts_config.input, "TtsConfig.Input")?;
        if req
            .operation
            .template_id
            .as_ref()
            .is_none_or(|s| s.is_empty())
            && req.operation.tts_tpl.is_none()
        {
            return Err(CosError::InvalidParameter(
                "Operation.TemplateId or Operation.TtsTpl is required".into(),
            ));
        }
        ensure_non_empty_str(
            req.operation.output.region.as_deref().unwrap_or(""),
            "Output.Region",
        )?;
        ensure_non_empty_str(
            req.operation.output.bucket.as_deref().unwrap_or(""),
            "Output.Bucket",
        )?;
        ensure_non_empty_str(
            req.operation.output.object.as_deref().unwrap_or(""),
            "Output.Object",
        )?;
        self.post_jobs(req).await
    }

    /// 创建语音合成模板（`POST /template`，Tag=`Tts`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/120987>
    pub async fn create_tts_template(
        &self,
        req: CreateTtsTemplateRequest,
    ) -> CosResult<CosResponse<CreateTtsTemplateResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.name, "Name")?;
        self.post_template(req).await
    }

    /// 更新语音合成模板（`PUT /template/{id}`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/120988>
    pub async fn update_tts_template(
        &self,
        template_id: impl Into<String>,
        req: CreateTtsTemplateRequest,
    ) -> CosResult<CosResponse<CreateTtsTemplateResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.name, "Name")?;
        self.put_template(template_id, req).await
    }

    // -----------------------------------------------------------------------
    // 语音识别
    // -----------------------------------------------------------------------

    /// 提交语音识别任务（Tag=`SpeechRecognition`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/120990>
    pub async fn create_speech_recognition_job(
        &self,
        req: CreateSpeechRecognitionJobRequest,
    ) -> CosResult<CosResponse<CreateSpeechRecognitionJobResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        if req
            .operation
            .template_id
            .as_ref()
            .is_none_or(|s| s.is_empty())
            && req.operation.speech_recognition.is_none()
        {
            return Err(CosError::InvalidParameter(
                "Operation.TemplateId or Operation.SpeechRecognition is required".into(),
            ));
        }
        if req.operation.output.is_none() {
            return Err(CosError::InvalidParameter(
                "Operation.Output is required".into(),
            ));
        }
        self.post_jobs(req).await
    }

    /// 创建语音识别模板（`POST /template`，Tag=`SpeechRecognition`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/120992>
    pub async fn create_speech_recognition_template(
        &self,
        req: CreateSpeechRecognitionTemplateRequest,
    ) -> CosResult<CosResponse<CreateSpeechRecognitionTemplateResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.name, "Name")?;
        ensure_non_empty_str(&req.speech_recognition.engine_model_type, "EngineModelType")?;
        self.post_template(req).await
    }

    /// 更新语音识别模板（`PUT /template/{id}`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/120993>
    pub async fn update_speech_recognition_template(
        &self,
        template_id: impl Into<String>,
        req: CreateSpeechRecognitionTemplateRequest,
    ) -> CosResult<CosResponse<CreateSpeechRecognitionTemplateResult>> {
        ensure_non_empty_str(&req.tag, "Tag")?;
        ensure_non_empty_str(&req.name, "Name")?;
        ensure_non_empty_str(&req.speech_recognition.engine_model_type, "EngineModelType")?;
        self.put_template(template_id, req).await
    }
}
