//! 视频审核 API 类型
//!
//! 官方文档：
//! - 提交任务：COS <https://cloud.tencent.com/document/product/436/119485> · CI <https://cloud.tencent.com/document/product/460/46427>
//! - 查询任务：COS <https://cloud.tencent.com/document/product/436/119486> · CI <https://cloud.tencent.com/document/product/460/46926>
//! - 回调内容：COS <https://cloud.tencent.com/document/product/436/116553> · CI <https://cloud.tencent.com/document/product/460/60766>
//!
//! # 回调结构
//!
//! 通过 `Conf.CallbackVersion` 选择（`X-Ci-Content-Version: Simple|Detail`）：
//!
//! | 形态 | 类型 | 说明 |
//! |------|------|------|
//! | Simple | [`VideoAuditingSimpleCallback`] → [`VideoAuditingSimpleCallbackData`] | 简洁 JSON，`event` 为 `ReviewVideo` |
//! | Detail | [`VideoAuditingDetailCallback`] → [`VideoAuditingDetailCallbackJob`] | 详细 JSON，内含 [`VideoAuditingJobDetail`] |
//!
//! ```ignore
//! let cb: VideoAuditingDetailCallback = serde_json::from_slice(body)?;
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
    fn test_create_video_auditing_request_xml() -> Result<()> {
        let req = CreateVideoAuditingJobRequest::builder()
            .input(
                VideoAuditingInput::builder()
                    .url("https://example.com/a.mp4")
                    .data_id("id-1")
                    .user_info(CiAuditingUserInfo::builder().token_id("u1").build())
                    .build(),
            )
            .conf(
                VideoAuditingConf::builder()
                    .biz_type("biz")
                    .snapshot(
                        VideoAuditingSnapshot::builder()
                            .mode("Interval")
                            .count(50)
                            .time_interval(10.0)
                            .build(),
                    )
                    .callback("https://callback.example.com/")
                    .detect_content(1)
                    .callback_type(1)
                    .freeze(VideoAuditingFreeze::builder().porn_score(90).build())
                    .build(),
            )
            .build();
        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.starts_with("<Request>"));
        assert!(xml.contains("<Url>https://example.com/a.mp4</Url>"));
        assert!(xml.contains("<Mode>Interval</Mode>"));
        assert!(xml.contains("<Count>50</Count>"));
        assert!(xml.contains("<TimeInterval>10</TimeInterval>"));
        assert!(xml.contains("<DetectContent>1</DetectContent>"));
        assert!(xml.contains("<PornScore>90</PornScore>"));
        assert!(xml.contains("<TokenId>u1</TokenId>"));
        Ok(())
    }

    #[test]
    fn test_create_video_auditing_result_xml() -> Result<()> {
        let xml = concat!(
            "<Response><RequestId>req</RequestId><JobsDetail>",
            "<DataId>id-1</DataId>",
            "<JobId>job-1</JobId>",
            "<State>Submitted</State>",
            "<CreationTime>2021-08-07T12:12:12+0800</CreationTime>",
            "<Url>https://example.com/a.mp4</Url>",
            "</JobsDetail></Response>",
        );
        let resp =
            CreateVideoAuditingJobResult::from_http(200, &http::HeaderMap::new(), xml.into())?;
        assert_eq!(resp.jobs_detail.job_id.as_deref(), Some("job-1"));
        assert_eq!(resp.jobs_detail.state.as_deref(), Some("Submitted"));
        assert_eq!(resp.jobs_detail.data_id.as_deref(), Some("id-1"));
        Ok(())
    }

    #[test]
    fn test_describe_video_auditing_job_xml() -> Result<()> {
        let xml = concat!(
            "<Response><RequestId>req</RequestId><JobsDetail>",
            "<JobId>job-2</JobId>",
            "<State>Success</State>",
            "<Object>a.mp4</Object>",
            "<SnapshotCount>1</SnapshotCount>",
            "<Label>Normal</Label>",
            "<Result>0</Result>",
            "<Score>0</Score>",
            "<PornInfo><HitFlag>0</HitFlag><Count>0</Count><Score>0</Score></PornInfo>",
            "<Snapshot>",
            "<Url>https://example.com/0.jpg</Url>",
            "<SnapshotTime>0</SnapshotTime>",
            "<Text>hello</Text>",
            "<Result>0</Result>",
            "<PornInfo><HitFlag>0</HitFlag><Score>0</Score>",
            "<OcrResults><Text>abc</Text><Keywords>foo</Keywords>",
            "<Location><X>1</X><Y>2</Y><Width>3</Width><Height>4</Height><Rotate>0</Rotate></Location>",
            "</OcrResults></PornInfo>",
            "</Snapshot>",
            "<AudioSection>",
            "<Url>https://example.com/0.mp3</Url>",
            "<OffsetTime>0</OffsetTime>",
            "<Duration>30000</Duration>",
            "<Result>0</Result>",
            "<PornInfo><HitFlag>0</HitFlag><Score>0</Score><Keywords>wc</Keywords></PornInfo>",
            "</AudioSection>",
            "<ForbidState>0</ForbidState>",
            "</JobsDetail></Response>",
        );
        let resp: DescribeVideoAuditingJobResult = quick_xml::de::from_str(xml)?;
        assert_eq!(resp.jobs_detail.len(), 1);
        let job = &resp.jobs_detail[0];
        assert_eq!(job.job_id.as_deref(), Some("job-2"));
        assert_eq!(job.snapshot_count, Some(1));
        assert_eq!(job.result, Some(0));
        assert_eq!(job.porn_info.as_ref().unwrap().count, Some(0));
        assert_eq!(job.snapshot.len(), 1);
        assert_eq!(job.snapshot[0].snapshot_time, Some(0));
        assert_eq!(
            job.snapshot[0].porn_info.as_ref().unwrap().ocr_results[0].keywords,
            vec!["foo"]
        );
        assert_eq!(job.audio_section[0].duration, Some(30000));
        assert_eq!(
            job.audio_section[0].porn_info.as_ref().unwrap().keywords,
            vec!["wc"]
        );
        Ok(())
    }

    #[test]
    fn test_video_callbacks_json() -> Result<()> {
        let simple = r#"{
            "code": 0,
            "message": "success",
            "data": {
                "event": "ReviewVideo",
                "result": 0,
                "trace_id": "job-1",
                "url": "https://example.com/a.mp4",
                "forbidden_status": 0,
                "porn_info": {"hit_flag": 0, "label": "", "count": 0, "score": 9}
            }
        }"#;
        let parsed: VideoAuditingSimpleCallback = serde_json::from_str(simple)?;
        assert_eq!(parsed.code, 0);
        assert_eq!(
            parsed.data.as_ref().unwrap().event.as_deref(),
            Some("ReviewVideo")
        );
        assert_eq!(
            parsed
                .data
                .as_ref()
                .unwrap()
                .porn_info
                .as_ref()
                .unwrap()
                .count,
            Some(0)
        );

        let detail = r#"{
            "EventName": "ReviewVideo",
            "JobsDetail": {
                "JobId": "job",
                "State": "Success",
                "Label": "Normal",
                "Result": 0,
                "SnapshotCount": 1,
                "ForbidState": 0,
                "BucketId": "examplebucket-1250000000",
                "Region": "ap-chongqing",
                "CosHeaders": {"x-cos-meta-id": "xxxx"},
                "PornInfo": {"HitFlag": 0, "Count": 0},
                "Snapshot": [{
                    "Url": "https://example.com/0.jpg",
                    "SnapshotTime": 41,
                    "PornInfo": {
                        "HitFlag": 0,
                        "Score": 0,
                        "ObjectResults": [{"Name": "logo", "SubLabel": "Ads"}]
                    }
                }],
                "AudioSection": [{
                    "OffsetTime": 0,
                    "Duration": 30000,
                    "PornInfo": {"HitFlag": 0, "Score": 0}
                }]
            }
        }"#;
        let parsed: VideoAuditingDetailCallback = serde_json::from_str(detail)?;
        assert_eq!(parsed.event_name, "ReviewVideo");
        assert_eq!(parsed.jobs_detail.job.job_id.as_deref(), Some("job"));
        assert_eq!(parsed.jobs_detail.job.snapshot_count, Some(1));
        assert_eq!(
            parsed.jobs_detail.bucket_id.as_deref(),
            Some("examplebucket-1250000000")
        );
        assert_eq!(
            parsed.jobs_detail.job.snapshot[0]
                .porn_info
                .as_ref()
                .unwrap()
                .object_results[0]
                .name
                .as_deref(),
            Some("logo")
        );
        Ok(())
    }
}
