//! 智能语音（开通 / 队列 / 人声分离 / 降噪 / TTS / 语音识别）
//!
//! 官方文档索引：
//! - 开通服务：
//!   - COS：<https://cloud.tencent.com/document/product/436/120969>
//!   - CI：<https://cloud.tencent.com/document/product/460/95754>
//! - 人声分离：
//!   - COS：<https://cloud.tencent.com/document/product/436/120975>
//!   - CI：<https://cloud.tencent.com/document/product/460/84794>
//! - 音频降噪：
//!   - COS：<https://cloud.tencent.com/document/product/436/120980>
//!   - CI：<https://cloud.tencent.com/document/product/460/84796>
//! - 语音合成：
//!   - COS：<https://cloud.tencent.com/document/product/436/120985>
//!   - CI：<https://cloud.tencent.com/document/product/460/84797>
//! - 语音识别：
//!   - COS：<https://cloud.tencent.com/document/product/436/120990>
//!   - CI：<https://cloud.tencent.com/document/product/460/84798>

mod api;
mod bucket;
mod noise_reduction;
mod queue;
mod speech;
mod tts;
mod voice_separate;

pub use bucket::*;
pub use noise_reduction::*;
pub use queue::*;
pub use speech::*;
pub use tts::*;
pub use voice_separate::*;

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::Result;

    #[test]
    fn test_voice_separate_job_xml() -> Result<()> {
        use crate::ci::CiMediaOutput;
        let req = CreateVoiceSeparateJobRequest {
            tag: "VoiceSeparate".into(),
            input: VoiceSeparateJobInput {
                object: "input/demo.mp4".into(),
            },
            operation: VoiceSeparateOperation {
                voice_separate: Some(VoiceSeparateParams {
                    audio_mode: "AudioAndBackground".into(),
                    audio_config: VoiceSeparateAudioConfig::builder()
                        .codec("mp3")
                        .samplerate("44100")
                        .bitrate("128")
                        .channels("2")
                        .build(),
                }),
                output: Some(
                    CiMediaOutput::builder()
                        .region("ap-chongqing")
                        .bucket("test-123456789")
                        .object("output/background.${ext}")
                        .au_object("output/audio.${ext}")
                        .build(),
                ),
                ..Default::default()
            },
            ..Default::default()
        };
        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.contains("<Tag>VoiceSeparate</Tag>"));
        assert!(xml.contains("<AudioMode>AudioAndBackground</AudioMode>"));
        assert!(xml.contains("<AuObject>output/audio.${ext}</AuObject>"));
        Ok(())
    }

    #[test]
    fn test_noise_reduction_template_xml() -> Result<()> {
        let req = CreateNoiseReductionTemplateRequest {
            tag: "NoiseReduction".into(),
            name: "nr-tpl".into(),
            noise_reduction: NoiseReductionParams::builder()
                .format("wav")
                .samplerate("16000")
                .build(),
        };
        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.contains("<Tag>NoiseReduction</Tag>"));
        assert!(xml.contains("<Format>wav</Format>"));
        Ok(())
    }

    #[test]
    fn test_tts_job_xml() -> Result<()> {
        use crate::ci::CiMediaOutput;
        let req = CreateTtsJobRequest {
            tag: "Tts".into(),
            operation: TtsOperation {
                tts_tpl: Some(
                    TtsTplParams::builder()
                        .mode("Sync")
                        .codec("mp3")
                        .voice_type("ruxue")
                        .build(),
                ),
                tts_config: TtsConfig::builder()
                    .input_type("Text")
                    .input("床前明月光")
                    .build(),
                output: CiMediaOutput::builder()
                    .region("ap-chongqing")
                    .bucket("test-123456789")
                    .object("demo.mp3")
                    .build(),
                ..Default::default()
            },
            ..Default::default()
        };
        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.contains("<Tag>Tts</Tag>"));
        assert!(xml.contains("<InputType>Text</InputType>"));
        assert!(xml.contains("<VoiceType>ruxue</VoiceType>"));
        Ok(())
    }

    #[test]
    fn test_speech_recognition_job_xml() -> Result<()> {
        use crate::ci::CiMediaOutput;
        let req = CreateSpeechRecognitionJobRequest {
            tag: "SpeechRecognition".into(),
            input: SpeechRecognitionJobInput {
                object: Some("input/test.mp3".into()),
            },
            operation: SpeechRecognitionOperation {
                speech_recognition: Some(
                    SpeechRecognitionParams::builder()
                        .engine_model_type("16k_zh_video")
                        .channel_num("1")
                        .res_text_format("1")
                        .build(),
                ),
                output: Some(
                    CiMediaOutput::builder()
                        .region("ap-chongqing")
                        .bucket("test-123456789")
                        .object("output/asr.txt")
                        .build(),
                ),
                ..Default::default()
            },
            ..Default::default()
        };
        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.contains("<Tag>SpeechRecognition</Tag>"));
        assert!(xml.contains("<EngineModelType>16k_zh_video</EngineModelType>"));
        Ok(())
    }

    #[test]
    fn test_update_asr_queue_xml() -> Result<()> {
        use crate::ci::NotifyConfig;
        let req = UpdateAsrQueueRequest::builder()
            .name("My-Queue-asr")
            .state("Active")
            .notify_config(
                NotifyConfig::builder()
                    .state("On")
                    .url("http://callback.demo.com")
                    .r#type("Url")
                    .event("TaskFinish,WorkflowFinish")
                    .result_format("JSON")
                    .build(),
            )
            .build();
        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.contains("<Name>My-Queue-asr</Name>"));
        Ok(())
    }
}
