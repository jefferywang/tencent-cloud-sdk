//! 图片审核 API 类型
//!
//! 官方文档：
//! - 单次审核：COS <https://cloud.tencent.com/document/product/436/119478> · CI <https://cloud.tencent.com/document/product/460/37318>
//! - 批量审核：COS <https://cloud.tencent.com/document/product/436/119479> · CI <https://cloud.tencent.com/document/product/460/63594>
//! - 查询任务：COS <https://cloud.tencent.com/document/product/436/119480> · CI <https://cloud.tencent.com/document/product/460/68905>
//! - 回调内容：COS <https://cloud.tencent.com/document/product/436/116575> · CI <https://cloud.tencent.com/document/product/460/62383>
//! - 结果反馈：COS <https://cloud.tencent.com/document/product/436/119481> · CI <https://cloud.tencent.com/document/product/460/75498>
//!
//! # 回调结构
//!
//! 通过请求中的 `Conf.CallbackVersion` 选择回调形态（请求头
//! `X-Ci-Content-Version` 对应 `Simple` / `Detail`）：
//!
//! | 形态 | 类型 | 说明 |
//! |------|------|------|
//! | Simple | [`ImageAuditingSimpleCallback`] → [`ImageAuditingSimpleCallbackData`] | 简洁 JSON |
//! | Detail | [`ImageAuditingDetailCallback`] → [`ImageAuditingDetailCallbackJob`] | 详细 JSON，内含 [`ImageAuditingJobDetail`] |
//!
//! ```ignore
//! let cb: ImageAuditingSimpleCallback = serde_json::from_slice(body)?;
//! ```

mod api;
mod types;

pub use types::*;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{FromHttpResponse, RequestParts};
    use anyhow::Result;

    #[test]
    fn test_audit_image_options_query() -> Result<()> {
        // 单图审核走 query（非 XML body），补齐与批量 XML 对称的请求序列化覆盖。
        let opt = AuditImageOptions::builder()
            .object_key("test/image.jpg")
            .biz_type("biz")
            .detect_url("https://example.com/a.jpg")
            .interval(5)
            .max_frames(10)
            .large_image_detect(1)
            .data_id("id-1")
            .async_mode(1)
            .callback("https://callback.example.com/")
            .build();
        let parts = RequestParts::from_options(Some(&opt))?;
        assert_eq!(parts.query.get("biz-type").map(String::as_str), Some("biz"));
        assert_eq!(
            parts.query.get("detect-url").map(String::as_str),
            Some("https://example.com/a.jpg")
        );
        assert_eq!(parts.query.get("interval").map(String::as_str), Some("5"));
        assert_eq!(
            parts.query.get("max-frames").map(String::as_str),
            Some("10")
        );
        assert_eq!(
            parts.query.get("large-image-detect").map(String::as_str),
            Some("1")
        );
        assert_eq!(parts.query.get("dataid").map(String::as_str), Some("id-1"));
        assert_eq!(parts.query.get("async").map(String::as_str), Some("1"));
        assert_eq!(
            parts.query.get("callback").map(String::as_str),
            Some("https://callback.example.com/")
        );
        // object_key 仅用于拼 URL，不进入 query
        assert!(!parts.query.contains_key("object_key"));
        assert!(!parts.query.contains_key("object"));
        Ok(())
    }

    #[test]
    fn test_audit_images_request_xml() -> Result<()> {
        let req = AuditImagesRequest::builder()
            .input(vec![
                ImageAuditingInput::builder()
                    .object("test/image.jpg")
                    .data_id("id-1")
                    .interval(5)
                    .max_frames(5)
                    .user_info(CiAuditingUserInfo::builder().token_id("user-1").build())
                    .build(),
            ])
            .conf(
                ImageAuditingConf::builder()
                    .biz_type("biz")
                    .async_mode(0)
                    .freeze(ImageAuditingFreeze::builder().porn_score(90).build())
                    .build(),
            )
            .build();
        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.starts_with("<Request>"));
        assert!(xml.contains("<Object>test/image.jpg</Object>"));
        assert!(xml.contains("<DataId>id-1</DataId>"));
        assert!(xml.contains("<BizType>biz</BizType>"));
        assert!(xml.contains("<PornScore>90</PornScore>"));
        assert!(xml.contains("<TokenId>user-1</TokenId>"));
        Ok(())
    }

    #[test]
    fn test_audit_image_result_xml() -> Result<()> {
        let xml = concat!(
            "<RecognitionResult>",
            "<JobId>job-1</JobId>",
            "<State>Success</State>",
            "<Object>picture.jpg</Object>",
            "<Result>1</Result>",
            "<Label>Porn</Label>",
            "<Category>SexBehavior</Category>",
            "<Score>95</Score>",
            "<PornInfo><Code>0</Code><Msg>OK</Msg><HitFlag>1</HitFlag>",
            "<Score>95</Score><SubLabel>SexBehavior</SubLabel>",
            "<OcrResults><Text>abc</Text><Keywords>foo</Keywords><Keywords>bar</Keywords>",
            "<Location><X>1</X><Y>2</Y><Width>3</Width><Height>4</Height><Rotate>0</Rotate></Location>",
            "</OcrResults></PornInfo>",
            "</RecognitionResult>",
        );
        let resp = AuditImageResult::from_http(200, &http::HeaderMap::new(), xml.into())?;
        assert_eq!(resp.job_id.as_deref(), Some("job-1"));
        assert_eq!(resp.result, Some(1));
        assert_eq!(resp.label.as_deref(), Some("Porn"));
        let porn = resp.porn_info.as_ref().unwrap();
        assert_eq!(porn.hit_flag, Some(1));
        let ocr = &porn.ocr_results.as_ref().unwrap()[0];
        assert_eq!(
            ocr.keywords.as_ref().unwrap(),
            &vec!["foo".to_string(), "bar".to_string()]
        );
        assert_eq!(ocr.location.as_ref().unwrap().x, Some(1.0));
        Ok(())
    }

    #[test]
    fn test_audit_image_accepted_xml() -> Result<()> {
        let xml = concat!(
            "<RecognitionResult>",
            "<JobId>job-async</JobId>",
            "<State>Submitted</State>",
            "<Object>picture.jpg</Object>",
            "</RecognitionResult>",
        );
        let resp = AuditImageResult::from_http(200, &http::HeaderMap::new(), xml.into())?;
        assert_eq!(resp.job_id.as_deref(), Some("job-async"));
        assert_eq!(resp.state.as_deref(), Some("Submitted"));
        assert_eq!(resp.object.as_deref(), Some("picture.jpg"));
        assert!(resp.result.is_none());
        assert!(resp.porn_info.is_none());
        Ok(())
    }

    #[test]
    fn test_audit_images_mixed_jobs_xml() -> Result<()> {
        let xml = concat!(
            "<Response><RequestId>req</RequestId>",
            "<JobsDetail>",
            "<JobId>ok</JobId><State>Success</State><Result>0</Result><Label>Normal</Label>",
            "</JobsDetail>",
            "<JobsDetail>",
            "<Code>400</Code><Message>bad</Message>",
            "<JobId>bad</JobId><State>Failed</State>",
            "</JobsDetail>",
            "</Response>",
        );
        let resp: AuditImagesResult = quick_xml::de::from_str(xml)?;
        assert_eq!(resp.jobs_detail.len(), 2);
        assert_eq!(resp.jobs_detail[0].job_id.as_deref(), Some("ok"));
        assert_eq!(resp.jobs_detail[0].result, Some(0));
        assert_eq!(resp.jobs_detail[0].label.as_deref(), Some("Normal"));
        assert_eq!(resp.jobs_detail[1].code.as_deref(), Some("400"));
        assert_eq!(resp.jobs_detail[1].message.as_deref(), Some("bad"));
        assert_eq!(resp.jobs_detail[1].state.as_deref(), Some("Failed"));
        Ok(())
    }

    #[test]
    fn test_describe_image_auditing_job_xml() -> Result<()> {
        let xml = concat!(
            "<Response><RequestId>req</RequestId><JobsDetail>",
            "<JobId>job-2</JobId><State>Success</State><Label>Ads</Label><Result>1</Result>",
            "<ForbidState>0</ForbidState>",
            "<ListInfo><ListResults><ListType>1</ListType><ListName>block</ListName><Entity>u1</Entity></ListResults></ListInfo>",
            "</JobsDetail></Response>",
        );
        let resp: DescribeImageAuditingJobResult = quick_xml::de::from_str(xml)?;
        let job = &resp.jobs_detail;
        assert_eq!(job.job_id.as_deref(), Some("job-2"));
        assert_eq!(job.forbid_state, Some(0));
        assert_eq!(
            job.list_info.as_ref().unwrap().list_results[0].list_type,
            Some(1)
        );
        Ok(())
    }

    #[test]
    fn test_describe_image_auditing_pending_xml() -> Result<()> {
        let xml = concat!(
            "<Response><RequestId>req</RequestId><JobsDetail>",
            "<JobId>job-3</JobId><State>Auditing</State>",
            "<CreationTime>2021-08-10T21:01:10+08:00</CreationTime>",
            "<Object>example.jpg</Object>",
            "</JobsDetail></Response>",
        );
        let resp: DescribeImageAuditingJobResult = quick_xml::de::from_str(xml)?;
        let job = &resp.jobs_detail;
        assert_eq!(job.state.as_deref(), Some("Auditing"));
        assert_eq!(
            job.creation_time.as_deref(),
            Some("2021-08-10T21:01:10+08:00")
        );
        assert!(job.result.is_none());
        Ok(())
    }

    #[test]
    fn test_callbacks_json() -> Result<()> {
        let simple = r#"{
            "code": 0,
            "message": "success",
            "data": {
                "event": "ReviewImage",
                "result": 0,
                "trace_id": "trace",
                "url": "https://example.com/a.jpg",
                "forbidden_status": 0,
                "porn_info": {"hit_flag": 0, "score": 9, "label": ""}
            }
        }"#;
        let parsed: ImageAuditingSimpleCallback = serde_json::from_str(simple)?;
        assert_eq!(parsed.code, 0);
        assert_eq!(
            parsed.data.as_ref().unwrap().event.as_deref(),
            Some("ReviewImage")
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
            "EventName": "ReviewImage",
            "JobsDetail": {
                "JobId": "job",
                "State": "Success",
                "Label": "Normal",
                "Result": 0,
                "ForbidState": 0,
                "BucketId": "examplebucket-1250000000",
                "Region": "ap-chongqing",
                "CosHeaders": {"x-cos-meta-id": "xxxx"},
                "PornInfo": {
                    "HitFlag": 0,
                    "Score": 0
                }
            }
        }"#;
        let parsed: ImageAuditingDetailCallback = serde_json::from_str(detail)?;
        assert_eq!(parsed.event_name, "ReviewImage");
        assert_eq!(parsed.jobs_detail.job.job_id.as_deref(), Some("job"));
        assert_eq!(parsed.jobs_detail.job.label.as_deref(), Some("Normal"));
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
            Some("xxxx")
        );
        assert_eq!(
            parsed.jobs_detail.job.porn_info.as_ref().unwrap().hit_flag,
            Some(0)
        );
        Ok(())
    }

    #[test]
    fn test_report_bad_case_xml() -> Result<()> {
        let req = ReportImageAuditingBadCaseRequest::builder()
            .content_type(2)
            .url("https://example.com/a.jpg")
            .label("Porn")
            .suggested_label("Normal")
            .job_id("job-1")
            .build();
        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.contains("<ContentType>2</ContentType>"));
        assert!(xml.contains("<SuggestedLabel>Normal</SuggestedLabel>"));
        assert!(xml.contains("<JobId>job-1</JobId>"));
        Ok(())
    }
}
