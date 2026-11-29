//! 文档审核 API 类型
//!
//! 官方文档：
//! - 提交任务：COS <https://cloud.tencent.com/document/product/436/121175> · CI <https://cloud.tencent.com/document/product/460/59380>
//! - 查询任务：COS <https://cloud.tencent.com/document/product/436/121176> · CI <https://cloud.tencent.com/document/product/460/59383>
//! - 回调内容：COS <https://cloud.tencent.com/document/product/436/116558> · CI <https://cloud.tencent.com/document/product/460/62385>
//!
//! # 回调结构
//!
//! 文档审核**无** `CallbackVersion`，回调固定为详细 JSON（`EventName = ReviewDocument`）：
//!
//! | 类型 | 说明 |
//! |------|------|
//! | [`DocumentAuditingCallback`] | 回调根对象 |
//! | [`DocumentAuditingCallbackJob`] | `JobsDetail`，flatten 含 [`DocumentAuditingJobDetail`] |
//!
//! ```ignore
//! let cb: DocumentAuditingCallback = serde_json::from_slice(body)?;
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
    fn test_create_document_auditing_request_xml() -> Result<()> {
        let req = CreateDocumentAuditingJobRequest::builder()
            .input(
                DocumentAuditingInput::builder()
                    .url("http://www.example.com/doctest.doc")
                    .r#type("doc")
                    .data_id("id-1")
                    .user_info(CiAuditingUserInfo::builder().token_id("u1").build())
                    .build(),
            )
            .conf(
                DocumentAuditingConf::builder()
                    .biz_type("biz")
                    .callback("https://callback.example.com/")
                    .callback_type(2)
                    .freeze(DocumentAuditingFreeze::builder().porn_score(90).build())
                    .build(),
            )
            .build();
        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.starts_with("<Request>"));
        assert!(xml.contains("<Url>http://www.example.com/doctest.doc</Url>"));
        assert!(xml.contains("<Type>doc</Type>"));
        assert!(xml.contains("<DataId>id-1</DataId>"));
        assert!(xml.contains("<BizType>biz</BizType>"));
        assert!(xml.contains("<CallbackType>2</CallbackType>"));
        assert!(xml.contains("<PornScore>90</PornScore>"));
        assert!(xml.contains("<TokenId>u1</TokenId>"));
        Ok(())
    }

    #[test]
    fn test_create_document_auditing_accepted_xml() -> Result<()> {
        let xml = concat!(
            "<Response><RequestId>req</RequestId><JobsDetail>",
            "<DataId>id-1</DataId>",
            "<JobId>job-1</JobId>",
            "<State>Submitted</State>",
            "<CreationTime>2019-07-07T12:12:12+0800</CreationTime>",
            "<Url>http://www.example.com/doctest.doc</Url>",
            "</JobsDetail></Response>",
        );
        let resp =
            CreateDocumentAuditingJobResult::from_http(200, &http::HeaderMap::new(), xml.into())?;
        assert_eq!(resp.jobs_detail.job_id.as_deref(), Some("job-1"));
        assert_eq!(resp.jobs_detail.state.as_deref(), Some("Submitted"));
        assert_eq!(
            resp.jobs_detail.url.as_deref(),
            Some("http://www.example.com/doctest.doc")
        );
        Ok(())
    }

    #[test]
    fn test_describe_document_auditing_job_xml() -> Result<()> {
        let xml = concat!(
            "<Response><RequestId>req</RequestId><JobsDetail>",
            "<JobId>job-1</JobId>",
            "<State>Success</State>",
            "<Suggestion>1</Suggestion>",
            "<Label>Porn</Label>",
            "<Url>http://www.test.com/123.doc</Url>",
            "<PageCount>3</PageCount>",
            "<Score>96</Score>",
            "<Labels>",
            "<PornInfo><HitFlag>1</HitFlag><Score>96</Score></PornInfo>",
            "<AdsInfo><HitFlag>0</HitFlag><Score>0</Score></AdsInfo>",
            "</Labels>",
            "<PageSegment><Results>",
            "<Url>https://example.com/audit-1.jpg</Url>",
            "<Text>hello</Text>",
            "<PageNumber>1</PageNumber>",
            "<SheetNumber>0</SheetNumber>",
            "<Label>Porn</Label>",
            "<Suggestion>1</Suggestion>",
            "<PornInfo><HitFlag>1</HitFlag><Category>Sexy</Category>",
            "<SubLabel>SexBehavior</SubLabel><Score>96</Score>",
            "<OcrResults><Text>hello</Text><Keywords>foo</Keywords>",
            "<Location><X>1</X><Y>2</Y><Width>3</Width><Height>4</Height><Rotate>0</Rotate></Location>",
            "</OcrResults>",
            "<LibResults><ImageId>img-1</ImageId><Score>90</Score></LibResults>",
            "</PornInfo>",
            "</Results></PageSegment>",
            "<ForbidState>0</ForbidState>",
            "</JobsDetail></Response>",
        );
        let resp =
            DescribeDocumentAuditingJobResult::from_http(200, &http::HeaderMap::new(), xml.into())?;
        let detail = &resp.jobs_detail;
        assert_eq!(detail.job_id.as_deref(), Some("job-1"));
        assert_eq!(detail.suggestion, Some(1));
        assert_eq!(detail.page_count, Some(3));
        assert_eq!(detail.score, Some(96));
        let labels = detail.labels.as_ref().unwrap();
        assert_eq!(labels.porn_info.as_ref().unwrap().hit_flag, Some(1));
        let page = &detail.page_segment.as_ref().unwrap().results[0];
        assert_eq!(page.page_number, Some(1));
        assert_eq!(page.text.as_deref(), Some("hello"));
        let porn = page.porn_info.as_ref().unwrap();
        assert_eq!(porn.sub_label.as_deref(), Some("SexBehavior"));
        assert_eq!(porn.ocr_results[0].keywords, vec!["foo".to_string()]);
        assert_eq!(porn.lib_results[0].image_id.as_deref(), Some("img-1"));
        Ok(())
    }

    #[test]
    fn test_document_auditing_callback_json() -> Result<()> {
        let json = r#"{
            "EventName": "ReviewDocument",
            "JobsDetail": {
                "JobId": "job-1",
                "State": "Success",
                "CreationTime": "2021-08-10T21:01:10+08:00",
                "Url": "http://test.com/test.doc",
                "Label": "Normal",
                "Suggestion": 0,
                "PageCount": 1,
                "Labels": {
                    "PornInfo": {"HitFlag": 0, "Score": 0},
                    "AdsInfo": {"HitFlag": 0, "Score": 0}
                },
                "PageSegment": {
                    "Results": [{
                        "Url": "http://example.com/1.jpg",
                        "PageNumber": 1,
                        "SheetNumber": 0,
                        "Label": "Normal",
                        "Suggestion": 0,
                        "PornInfo": {"HitFlag": 0, "Score": 0, "SubLabel": ""},
                        "AdsInfo": {"HitFlag": 0, "Score": 0}
                    }]
                },
                "BucketId": "examplebucket-1250000000",
                "Region": "ap-chongqing",
                "ForbidState": 0,
                "CosHeaders": {"x-cos-meta-id": "666"}
            }
        }"#;
        let cb: DocumentAuditingCallback = serde_json::from_str(json)?;
        assert_eq!(cb.event_name, "ReviewDocument");
        assert_eq!(cb.jobs_detail.job.job_id.as_deref(), Some("job-1"));
        assert_eq!(cb.jobs_detail.job.suggestion, Some(0));
        assert_eq!(
            cb.jobs_detail.bucket_id.as_deref(),
            Some("examplebucket-1250000000")
        );
        assert_eq!(
            cb.jobs_detail
                .cos_headers
                .as_ref()
                .unwrap()
                .get("x-cos-meta-id")
                .map(String::as_str),
            Some("666")
        );
        Ok(())
    }
}
