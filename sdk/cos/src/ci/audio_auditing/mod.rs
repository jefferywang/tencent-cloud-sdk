//! 音频审核 API 类型
//!
//! 官方文档：
//! - 提交任务：COS <https://cloud.tencent.com/document/product/436/119488> · CI <https://cloud.tencent.com/document/product/460/53395>
//! - 查询任务：COS <https://cloud.tencent.com/document/product/436/119489> · CI <https://cloud.tencent.com/document/product/460/53396>
//! - 回调内容：COS <https://cloud.tencent.com/document/product/436/116555> · CI <https://cloud.tencent.com/document/product/460/60767>
//!
//! # 回调结构
//!
//! 通过 `Conf.CallbackVersion` 选择（`X-Ci-Content-Version: Simple|Detail`）：
//!
//! | 形态 | 类型 | 说明 |
//! |------|------|------|
//! | Simple | [`AudioAuditingSimpleCallback`] → [`AudioAuditingSimpleCallbackData`] | 简洁 JSON，`event` 为 `ReviewAudio` |
//! | Detail | [`AudioAuditingDetailCallback`] → [`AudioAuditingDetailCallbackJob`] | 详细 JSON，内含 [`AudioAuditingJobDetail`] |
//!
//! ```ignore
//! let cb: AudioAuditingSimpleCallback = serde_json::from_slice(body)?;
//! ```

mod api;
mod types;

pub use types::*;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::FromHttpResponse;
    use crate::ci::CiAuditingUserInfo;
    use anyhow::Result;

    #[test]
    fn test_create_audio_auditing_request_xml() -> Result<()> {
        let req = CreateAudioAuditingJobRequest::builder()
            .input(
                AudioAuditingInput::builder()
                    .object("test/a.mp3")
                    .data_id("id-1")
                    .user_info(CiAuditingUserInfo::builder().token_id("u1").build())
                    .build(),
            )
            .conf(
                AudioAuditingConf::builder()
                    .biz_type("biz")
                    .callback("https://callback.example.com/")
                    .callback_version("Detail")
                    .callback_type(2)
                    .freeze(AudioAuditingFreeze::builder().porn_score(90).build())
                    .build(),
            )
            .build();
        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.starts_with("<Request>"));
        assert!(xml.contains("<Object>test/a.mp3</Object>"));
        assert!(xml.contains("<DataId>id-1</DataId>"));
        assert!(xml.contains("<BizType>biz</BizType>"));
        assert!(xml.contains("<CallbackVersion>Detail</CallbackVersion>"));
        assert!(xml.contains("<CallbackType>2</CallbackType>"));
        assert!(xml.contains("<PornScore>90</PornScore>"));
        assert!(xml.contains("<TokenId>u1</TokenId>"));
        Ok(())
    }

    #[test]
    fn test_create_audio_auditing_url_request_xml() -> Result<()> {
        let req = CreateAudioAuditingJobRequest::builder()
            .input(
                AudioAuditingInput::builder()
                    .url("https://example.com/a.mp3")
                    .data_id("url-1")
                    .build(),
            )
            .conf(AudioAuditingConf::builder().biz_type("biz").build())
            .build();
        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.contains("<Url>https://example.com/a.mp3</Url>"));
        assert!(xml.contains("<DataId>url-1</DataId>"));
        assert!(!xml.contains("<Object>"));
        Ok(())
    }

    #[test]
    fn test_create_audio_auditing_result_xml() -> Result<()> {
        let xml = concat!(
            "<Response><RequestId>req</RequestId><JobsDetail>",
            "<DataId>id-1</DataId>",
            "<JobId>job-1</JobId>",
            "<State>Submitted</State>",
            "<Object>a.mp3</Object>",
            "</JobsDetail></Response>",
        );
        let resp =
            CreateAudioAuditingJobResult::from_http(200, &http::HeaderMap::new(), xml.into())?;
        assert_eq!(resp.jobs_detail.job_id.as_deref(), Some("job-1"));
        assert_eq!(resp.jobs_detail.state.as_deref(), Some("Submitted"));
        assert_eq!(resp.jobs_detail.object.as_deref(), Some("a.mp3"));
        Ok(())
    }

    #[test]
    fn test_describe_audio_auditing_job_xml() -> Result<()> {
        let xml = concat!(
            "<Response><RequestId>req</RequestId><JobsDetail>",
            "<JobId>job-2</JobId>",
            "<State>Success</State>",
            "<Object>a.mp3</Object>",
            "<Label>Normal</Label>",
            "<Result>0</Result>",
            "<AudioText>hello</AudioText>",
            "<PornInfo><HitFlag>0</HitFlag><Score>0</Score><Label></Label></PornInfo>",
            "<Section>",
            "<Url>https://example.com/0.mp3</Url>",
            "<Text>hello</Text>",
            "<OffsetTime>0</OffsetTime>",
            "<Duration>30000</Duration>",
            "<Result>0</Result>",
            "<PornInfo><HitFlag>0</HitFlag><Score>0</Score><Keywords>wc</Keywords>",
            "<LibResults><LibType>1</LibType><LibName>preset</LibName>",
            "<Keywords>k1</Keywords></LibResults></PornInfo>",
            "</Section>",
            "<ForbidState>0</ForbidState>",
            "</JobsDetail></Response>",
        );
        let resp: DescribeAudioAuditingJobResult = quick_xml::de::from_str(xml)?;
        let job = &resp.jobs_detail;
        assert_eq!(job.job_id.as_deref(), Some("job-2"));
        assert_eq!(job.result, Some(0));
        assert_eq!(job.audio_text.as_deref(), Some("hello"));
        assert_eq!(job.section.len(), 1);
        assert_eq!(job.section[0].duration, Some(30000));
        assert_eq!(
            job.section[0].porn_info.as_ref().unwrap().keywords,
            vec!["wc"]
        );
        assert_eq!(
            job.section[0].porn_info.as_ref().unwrap().lib_results[0]
                .lib_name
                .as_deref(),
            Some("preset")
        );
        Ok(())
    }

    #[test]
    fn test_audio_callbacks_json() -> Result<()> {
        let simple = r#"{
            "code": 0,
            "message": "success",
            "data": {
                "event": "ReviewAudio",
                "result": 0,
                "trace_id": "job-1",
                "url": "https://example.com/a.mp3",
                "forbidden_status": 0,
                "porn_info": {"hit_flag": 0, "score": 9, "label": ""}
            }
        }"#;
        let parsed: AudioAuditingSimpleCallback = serde_json::from_str(simple)?;
        assert_eq!(parsed.code, 0);
        assert_eq!(
            parsed.data.as_ref().unwrap().event.as_deref(),
            Some("ReviewAudio")
        );
        assert_eq!(
            parsed
                .data
                .as_ref()
                .unwrap()
                .porn_info
                .as_ref()
                .unwrap()
                .score,
            Some(9)
        );

        let detail = r#"{
            "EventName": "ReviewAudio",
            "JobsDetail": {
                "JobId": "job",
                "State": "Success",
                "Label": "Normal",
                "Result": 0,
                "AudioText": " ",
                "ForbidState": 0,
                "BucketId": "examplebucket-1250000000",
                "Region": "ap-chongqing",
                "CosHeaders": {"x-cos-meta-id": "test"},
                "PornInfo": {"HitFlag": 0, "Score": 0, "Label": ""},
                "Section": [{
                    "Url": "https://example.com/0.mp3",
                    "OffsetTime": 0,
                    "Duration": 30000,
                    "Result": 0,
                    "PornInfo": {"HitFlag": 0, "Score": 0}
                }]
            }
        }"#;
        let parsed: AudioAuditingDetailCallback = serde_json::from_str(detail)?;
        assert_eq!(parsed.event_name, "ReviewAudio");
        assert_eq!(parsed.jobs_detail.job.job_id.as_deref(), Some("job"));
        assert_eq!(parsed.jobs_detail.job.section[0].duration, Some(30000));
        assert_eq!(
            parsed.jobs_detail.bucket_id.as_deref(),
            Some("examplebucket-1250000000")
        );
        assert_eq!(
            parsed
                .jobs_detail
                .cos_headers
                .as_ref()
                .unwrap()
                .get("x-cos-meta-id")
                .map(String::as_str),
            Some("test")
        );
        Ok(())
    }
}
