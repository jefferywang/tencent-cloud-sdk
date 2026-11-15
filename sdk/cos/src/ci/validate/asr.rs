//! 智能语音请求校验

use crate::{
    CosError, CosResult, Validate,
    ci::{
        CreateNoiseReductionJobRequest, CreateNoiseReductionTemplateRequest,
        CreateSpeechRecognitionJobRequest, CreateSpeechRecognitionTemplateRequest,
        CreateTtsJobRequest, CreateTtsTemplateRequest, CreateVoiceSeparateJobRequest,
        CreateVoiceSeparateTemplateRequest, UpdateAsrQueueRequest,
    },
    ensure_non_empty_str,
};

impl Validate for UpdateAsrQueueRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.name, "Name")?;
        ensure_non_empty_str(&self.state, "State")?;
        Ok(())
    }
}

impl Validate for CreateVoiceSeparateJobRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.tag, "Tag")?;
        ensure_non_empty_str(&self.input.object, "Input.Object")?;
        if self
            .operation
            .template_id
            .as_ref()
            .is_none_or(|s| s.is_empty())
            && self.operation.voice_separate.is_none()
        {
            return Err(CosError::InvalidParameter(
                "Operation.TemplateId or Operation.VoiceSeparate is required".into(),
            ));
        }
        let out = self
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
        Ok(())
    }
}

impl Validate for CreateVoiceSeparateTemplateRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.tag, "Tag")?;
        ensure_non_empty_str(&self.name, "Name")?;
        ensure_non_empty_str(&self.audio_mode, "AudioMode")?;
        Ok(())
    }
}

impl Validate for CreateNoiseReductionJobRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.tag, "Tag")?;
        ensure_non_empty_str(&self.input.object, "Input.Object")?;
        if self
            .operation
            .template_id
            .as_ref()
            .is_none_or(|s| s.is_empty())
            && self.operation.noise_reduction.is_none()
        {
            return Err(CosError::InvalidParameter(
                "Operation.TemplateId or Operation.NoiseReduction is required".into(),
            ));
        }
        if self.operation.output.is_none() {
            return Err(CosError::InvalidParameter(
                "Operation.Output is required".into(),
            ));
        }
        Ok(())
    }
}

impl Validate for CreateNoiseReductionTemplateRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.tag, "Tag")?;
        ensure_non_empty_str(&self.name, "Name")?;
        Ok(())
    }
}

impl Validate for CreateTtsJobRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.tag, "Tag")?;
        ensure_non_empty_str(&self.operation.tts_config.input_type, "TtsConfig.InputType")?;
        ensure_non_empty_str(&self.operation.tts_config.input, "TtsConfig.Input")?;
        if self
            .operation
            .template_id
            .as_ref()
            .is_none_or(|s| s.is_empty())
            && self.operation.tts_tpl.is_none()
        {
            return Err(CosError::InvalidParameter(
                "Operation.TemplateId or Operation.TtsTpl is required".into(),
            ));
        }
        ensure_non_empty_str(
            self.operation.output.region.as_deref().unwrap_or(""),
            "Output.Region",
        )?;
        ensure_non_empty_str(
            self.operation.output.bucket.as_deref().unwrap_or(""),
            "Output.Bucket",
        )?;
        ensure_non_empty_str(
            self.operation.output.object.as_deref().unwrap_or(""),
            "Output.Object",
        )?;
        Ok(())
    }
}

impl Validate for CreateTtsTemplateRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.tag, "Tag")?;
        ensure_non_empty_str(&self.name, "Name")?;
        Ok(())
    }
}

impl Validate for CreateSpeechRecognitionJobRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.tag, "Tag")?;
        if self
            .operation
            .template_id
            .as_ref()
            .is_none_or(|s| s.is_empty())
            && self.operation.speech_recognition.is_none()
        {
            return Err(CosError::InvalidParameter(
                "Operation.TemplateId or Operation.SpeechRecognition is required".into(),
            ));
        }
        if self.operation.output.is_none() {
            return Err(CosError::InvalidParameter(
                "Operation.Output is required".into(),
            ));
        }
        Ok(())
    }
}

impl Validate for CreateSpeechRecognitionTemplateRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.tag, "Tag")?;
        ensure_non_empty_str(&self.name, "Name")?;
        ensure_non_empty_str(
            &self.speech_recognition.engine_model_type,
            "EngineModelType",
        )?;
        Ok(())
    }
}
