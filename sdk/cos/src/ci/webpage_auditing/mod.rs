//! 网页审核 API 类型
//!
//! 官方文档：
//! - 提交任务：COS <https://cloud.tencent.com/document/product/436/121178> · CI <https://cloud.tencent.com/document/product/460/63968>
//! - 查询任务：COS <https://cloud.tencent.com/document/product/436/121179> · CI <https://cloud.tencent.com/document/product/460/63970>
//! - 回调内容：COS <https://cloud.tencent.com/document/product/436/116572> · CI <https://cloud.tencent.com/document/product/460/65808>
//!
//! # 回调结构
//!
//! 网页审核**无** `CallbackVersion`，回调固定为详细 JSON（`EventName = ReviewHtml`）：
//!
//! | 类型 | 说明 |
//! |------|------|
//! | [`WebpageAuditingCallback`] | 回调根对象 |
//! | [`WebpageAuditingCallbackJob`] | `JobsDetail`，flatten 含 [`WebpageAuditingJobDetail`] |
//!
//! ```ignore
//! let cb: WebpageAuditingCallback = serde_json::from_slice(body)?;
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
    fn test_create_webpage_auditing_request_xml() -> Result<()> {
        let req = CreateWebpageAuditingJobRequest::builder()
            .input(
                WebpageAuditingInput::builder()
                    .url("http://www.test.com")
                    .data_id("id-1")
                    .user_info(CiAuditingUserInfo::builder().token_id("u1").build())
                    .build(),
            )
            .conf(
                WebpageAuditingConf::builder()
                    .biz_type("biz")
                    .callback("https://callback.example.com/")
                    .return_highlight_html(true)
                    .build(),
            )
            .build();
        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.starts_with("<Request>"));
        assert!(xml.contains("<Url>http://www.test.com</Url>"));
        assert!(xml.contains("<DataId>id-1</DataId>"));
        assert!(xml.contains("<BizType>biz</BizType>"));
        assert!(xml.contains("<ReturnHighlightHtml>true</ReturnHighlightHtml>"));
        assert!(xml.contains("<TokenId>u1</TokenId>"));
        Ok(())
    }

    #[test]
    fn test_create_webpage_auditing_accepted_xml() -> Result<()> {
        let xml = concat!(
            "<Response><JobsDetail>",
            "<DataId>id-1</DataId>",
            "<JobId>job-1</JobId>",
            "<State>Submitted</State>",
            "<CreationTime>2019-07-07T12:12:12+0800</CreationTime>",
            "<Url>http://www.test.com</Url>",
            "</JobsDetail></Response>",
        );
        let resp =
            CreateWebpageAuditingJobResult::from_http(200, &http::HeaderMap::new(), xml.into())?;
        assert_eq!(resp.jobs_detail.job_id.as_deref(), Some("job-1"));
        assert_eq!(resp.jobs_detail.state.as_deref(), Some("Submitted"));
        assert_eq!(resp.jobs_detail.url.as_deref(), Some("http://www.test.com"));
        Ok(())
    }

    #[test]
    fn test_describe_webpage_auditing_job_xml() -> Result<()> {
        let xml = concat!(
            "<Response><RequestId>req</RequestId><JobsDetail>",
            "<JobId>job-1</JobId>",
            "<State>Success</State>",
            "<Suggestion>1</Suggestion>",
            "<Label>Porn</Label>",
            "<Url>http://www.test.com</Url>",
            "<PageCount>3</PageCount>",
            "<Score>96</Score>",
            "<Labels>",
            "<PornInfo><HitFlag>1</HitFlag><Score>96</Score></PornInfo>",
            "<AdsInfo><HitFlag>0</HitFlag><Score>0</Score></AdsInfo>",
            "</Labels>",
            "<ImageResults><Results>",
            "<Url>http://test.com/a.jpg</Url>",
            "<Text>ocr</Text>",
            "<Label>Porn</Label>",
            "<Suggestion>1</Suggestion>",
            "<PornInfo><HitFlag>1</HitFlag><Category>Sexy</Category>",
            "<SubLabel>SexBehavior</SubLabel><Score>96</Score>",
            "<OcrResults><Text>ocr</Text><Keywords>foo</Keywords>",
            "<Location><X>1</X><Y>2</Y><Width>3</Width><Height>4</Height><Rotate>0</Rotate></Location>",
            "</OcrResults>",
            "<LibResults><ImageId>img-1</ImageId><Score>90</Score></LibResults>",
            "</PornInfo>",
            "</Results></ImageResults>",
            "<TextResults><Results>",
            "<Text>hello world</Text>",
            "<Label>Ads</Label>",
            "<Suggestion>2</Suggestion>",
            "<AdsInfo><HitFlag>2</HitFlag><Score>70</Score><Keywords>ad,promo</Keywords>",
            "<LibResults><LibType>2</LibType><LibName>custom</LibName>",
            "<Keywords>ad</Keywords></LibResults>",
            "</AdsInfo>",
            "</Results></TextResults>",
            "<HighlightHtml>&lt;b&gt;bad&lt;/b&gt;</HighlightHtml>",
            "<ForbidState>0</ForbidState>",
            "</JobsDetail></Response>",
        );
        let resp =
            DescribeWebpageAuditingJobResult::from_http(200, &http::HeaderMap::new(), xml.into())?;
        let detail = &resp.jobs_detail;
        assert_eq!(detail.job_id.as_deref(), Some("job-1"));
        assert_eq!(detail.suggestion, Some(1));
        assert_eq!(detail.page_count, Some(3));
        assert_eq!(
            detail
                .labels
                .as_ref()
                .unwrap()
                .porn_info
                .as_ref()
                .unwrap()
                .hit_flag,
            Some(1)
        );
        let image = &detail.image_results.as_ref().unwrap().results[0];
        assert_eq!(image.url.as_deref(), Some("http://test.com/a.jpg"));
        let porn = image.porn_info.as_ref().unwrap();
        assert_eq!(porn.ocr_results[0].keywords, vec!["foo".to_string()]);
        assert_eq!(porn.lib_results[0].image_id.as_deref(), Some("img-1"));
        let text = &detail.text_results.as_ref().unwrap().results[0];
        assert_eq!(text.suggestion, Some(2));
        assert_eq!(
            text.ads_info.as_ref().unwrap().keywords.as_deref(),
            Some("ad,promo")
        );
        assert_eq!(
            text.ads_info.as_ref().unwrap().lib_results[0].keywords,
            vec!["ad".to_string()]
        );
        assert_eq!(detail.highlight_html.as_deref(), Some("<b>bad</b>"));
        Ok(())
    }

    #[test]
    fn test_webpage_auditing_callback_json() -> Result<()> {
        let json = r#"{
            "EventName": "ReviewHtml",
            "JobsDetail": {
                "JobId": "job-1",
                "State": "Success",
                "CreationTime": "2021-08-10T21:01:10+08:00",
                "Url": "http://test.com/test.html",
                "Label": "Normal",
                "Suggestion": 0,
                "PageCount": 2,
                "Labels": {
                    "PornInfo": {"HitFlag": 0, "Score": 0},
                    "AdsInfo": {"HitFlag": 0, "Score": 0}
                },
                "ImageResults": {
                    "Results": [{
                        "Url": "http://test.com/a.jpg",
                        "Label": "Normal",
                        "Suggestion": 0,
                        "PornInfo": {"HitFlag": 0, "Score": 0},
                        "AdsInfo": {"HitFlag": 0, "Score": 0}
                    }]
                },
                "TextResults": {
                    "Results": [{
                        "Text": "test",
                        "Suggestion": 0,
                        "PornInfo": {"HitFlag": 0},
                        "AdsInfo": {"HitFlag": 0}
                    }]
                },
                "BucketId": "examplebucket-1250000000",
                "Region": "ap-chongqing",
                "ForbidState": 0,
                "CosHeaders": {"x-cos-meta-id": "test"}
            }
        }"#;
        let cb: WebpageAuditingCallback = serde_json::from_str(json)?;
        assert_eq!(cb.event_name, "ReviewHtml");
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
            Some("test")
        );
        Ok(())
    }
}
