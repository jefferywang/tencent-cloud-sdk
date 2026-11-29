//! 文本审核 API 类型
//!
//! 官方文档：
//! - 同步审核：COS <https://cloud.tencent.com/document/product/436/121170> · CI <https://cloud.tencent.com/document/product/460/56285>
//! - 提交任务：COS <https://cloud.tencent.com/document/product/436/121171> · CI <https://cloud.tencent.com/document/product/460/88135>
//! - 查询任务：COS <https://cloud.tencent.com/document/product/436/121172> · CI <https://cloud.tencent.com/document/product/460/56284>
//! - 回调内容：COS <https://cloud.tencent.com/document/product/436/116557> · CI <https://cloud.tencent.com/document/product/460/62384>
//! - 结果反馈：COS <https://cloud.tencent.com/document/product/436/121173> · CI <https://cloud.tencent.com/document/product/460/75497>
//!
//! # 回调结构
//!
//! 异步任务可通过 `Conf.CallbackVersion` 选择（`X-Ci-Content-Version: Simple|Detail`）。
//! 使用 `Input.Content` 的同步审核不走回调。
//!
//! | 形态 | 类型 | 说明 |
//! |------|------|------|
//! | Simple | [`TextAuditingSimpleCallback`] → [`TextAuditingSimpleCallbackData`] | 简洁 JSON，`event` 为 `ReviewText` |
//! | Detail | [`TextAuditingDetailCallback`] → [`TextAuditingDetailCallbackJob`] | 详细 JSON，内含 [`TextAuditingJobDetail`] |
//!
//! ```ignore
//! let cb: TextAuditingDetailCallback = serde_json::from_slice(body)?;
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
    fn test_audit_text_request_xml() -> Result<()> {
        let req = AuditTextRequest::builder()
            .input(
                AuditTextInput::builder()
                    .content("aGVsbG8=")
                    .data_id("id-1")
                    .user_info(CiAuditingUserInfo::builder().token_id("u1").build())
                    .build(),
            )
            .conf(TextAuditingConf::builder().biz_type("biz").build())
            .build();
        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.starts_with("<Request>"));
        assert!(xml.contains("<Content>aGVsbG8=</Content>"));
        assert!(xml.contains("<BizType>biz</BizType>"));
        assert!(xml.contains("<TokenId>u1</TokenId>"));
        Ok(())
    }

    #[test]
    fn test_create_text_auditing_job_request_xml() -> Result<()> {
        let req = CreateTextAuditingJobRequest::builder()
            .input(
                TextAuditingInput::builder()
                    .object("test/a.txt")
                    .data_id("id-1")
                    .build(),
            )
            .conf(
                TextAuditingJobConf::builder()
                    .callback("https://callback.example.com/")
                    .callback_version("Detail")
                    .freeze(
                        TextAuditingFreeze::builder()
                            .porn_score(90)
                            .illegal_score(80)
                            .build(),
                    )
                    .build(),
            )
            .build();
        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.contains("<Object>test/a.txt</Object>"));
        assert!(xml.contains("<CallbackVersion>Detail</CallbackVersion>"));
        assert!(xml.contains("<IllegalScore>80</IllegalScore>"));
        Ok(())
    }

    #[test]
    fn test_audit_text_result_xml() -> Result<()> {
        let xml = concat!(
            "<Response><RequestId>req</RequestId><JobsDetail>",
            "<JobId>job-1</JobId>",
            "<State>Success</State>",
            "<Content>aGVsbG8=</Content>",
            "<Label>Normal</Label>",
            "<Result>0</Result>",
            "<SectionCount>1</SectionCount>",
            "<Score>0</Score>",
            "<PornInfo><HitFlag>0</HitFlag><Count>0</Count></PornInfo>",
            "<Section>",
            "<StartByte>0</StartByte>",
            "<Label>Normal</Label>",
            "<Result>0</Result>",
            "<PornInfo><HitFlag>0</HitFlag><Score>0</Score>",
            "<HitInfos><Keywords>bad</Keywords><Type>Keyword</Type>",
            "<Positions><Start>1</Start><End>3</End></Positions></HitInfos>",
            "</PornInfo></Section>",
            "<ForbidState>0</ForbidState>",
            "</JobsDetail></Response>",
        );
        let resp = AuditTextResult::from_http(200, &http::HeaderMap::new(), xml.into())?;
        let job = &resp.jobs_detail;
        assert_eq!(job.job_id.as_deref(), Some("job-1"));
        assert_eq!(job.result, Some(0));
        assert_eq!(job.section_count, Some(1));
        assert_eq!(job.section[0].start_byte, Some(0));
        assert_eq!(
            job.section[0].porn_info.as_ref().unwrap().hit_infos[0]
                .keywords
                .as_deref(),
            Some("bad")
        );
        Ok(())
    }

    #[test]
    fn test_create_text_auditing_accepted_xml() -> Result<()> {
        let xml = concat!(
            "<Response><RequestId>req</RequestId><JobsDetail>",
            "<DataId>id-1</DataId>",
            "<JobId>job-2</JobId>",
            "<State>Submitted</State>",
            "<Object>a.txt</Object>",
            "</JobsDetail></Response>",
        );
        let resp =
            CreateTextAuditingJobResult::from_http(200, &http::HeaderMap::new(), xml.into())?;
        assert_eq!(resp.jobs_detail.job_id.as_deref(), Some("job-2"));
        assert_eq!(resp.jobs_detail.state.as_deref(), Some("Submitted"));
        Ok(())
    }

    #[test]
    fn test_describe_text_auditing_job_xml() -> Result<()> {
        let xml = concat!(
            "<Response><RequestId>req</RequestId><JobsDetail>",
            "<JobId>job-3</JobId>",
            "<State>Success</State>",
            "<Object>a.txt</Object>",
            "<SectionCount>1</SectionCount>",
            "<Result>0</Result>",
            "<Section><StartByte>0</StartByte><Result>0</Result>",
            "<AdsInfo><HitFlag>0</HitFlag><Score>0</Score><Keywords></Keywords>",
            "<LibResults><LibType>2</LibType><LibName>custom</LibName>",
            "<Keywords>k1</Keywords></LibResults></AdsInfo>",
            "</Section></JobsDetail></Response>",
        );
        let resp: DescribeTextAuditingJobResult = quick_xml::de::from_str(xml)?;
        assert_eq!(resp.jobs_detail.job_id.as_deref(), Some("job-3"));
        assert_eq!(
            resp.jobs_detail.section[0]
                .ads_info
                .as_ref()
                .unwrap()
                .lib_results[0]
                .lib_name
                .as_deref(),
            Some("custom")
        );
        Ok(())
    }

    #[test]
    fn test_text_callbacks_json() -> Result<()> {
        let simple = r#"{
            "code": 0,
            "message": "success",
            "data": {
                "event": "ReviewText",
                "result": 0,
                "trace_id": "job-1",
                "url": "https://example.com/a.txt",
                "forbidden_status": 0,
                "porn_info": {"hit_flag": 0, "count": 0, "score": 9}
            }
        }"#;
        let parsed: TextAuditingSimpleCallback = serde_json::from_str(simple)?;
        assert_eq!(
            parsed.data.as_ref().unwrap().event.as_deref(),
            Some("ReviewText")
        );

        let detail = r#"{
            "EventName": "ReviewText",
            "JobsDetail": {
                "JobId": "job",
                "State": "Success",
                "Label": "Normal",
                "Result": 0,
                "SectionCount": 1,
                "BucketId": "examplebucket-1250000000",
                "Region": "ap-chongqing",
                "ForbidState": 0,
                "Section": [{"StartByte": 0, "Result": 0}]
            }
        }"#;
        let parsed: TextAuditingDetailCallback = serde_json::from_str(detail)?;
        assert_eq!(parsed.event_name, "ReviewText");
        assert_eq!(parsed.jobs_detail.job.section_count, Some(1));
        assert_eq!(
            parsed.jobs_detail.bucket_id.as_deref(),
            Some("examplebucket-1250000000")
        );
        Ok(())
    }

    #[test]
    fn test_report_text_bad_case_xml() -> Result<()> {
        let req = ReportTextAuditingBadCaseRequest::builder()
            .content_type(1)
            .text("aGVsbG8=")
            .label("Porn")
            .suggested_label("Normal")
            .job_id("job-1")
            .build();
        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.contains("<ContentType>1</ContentType>"));
        assert!(xml.contains("<Text>aGVsbG8=</Text>"));
        assert!(xml.contains("<SuggestedLabel>Normal</SuggestedLabel>"));
        Ok(())
    }
}
