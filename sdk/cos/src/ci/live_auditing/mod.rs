//! 直播流审核 API 类型
//!
//! 官方文档：
//! - 提交任务：COS <https://cloud.tencent.com/document/product/436/121181> · CI <https://cloud.tencent.com/document/product/460/76261>
//! - 取消任务：COS <https://cloud.tencent.com/document/product/436/121182> · CI <https://cloud.tencent.com/document/product/460/76262>
//! - 查询任务：COS <https://cloud.tencent.com/document/product/436/121183> · CI <https://cloud.tencent.com/document/product/460/76265>
//! - 回调内容：COS <https://cloud.tencent.com/document/product/436/116574> · CI <https://cloud.tencent.com/document/product/460/76266>
//!
//! 提交/查询路径与点播视频审核相同（`/video/auditing`），通过 `Type = live_video` 区分。
//!
//! # 回调结构
//!
//! 与点播视频相同，通过回调内容版本区分（`X-Ci-Content-Version: Simple|Detail`）；
//! 详细回调中 `Type` 为 `live_video`，`EventName` / `event` 仍为 `ReviewVideo`。
//!
//! | 形态 | 类型 | 说明 |
//! |------|------|------|
//! | Simple | [`LiveAuditingSimpleCallback`] → [`LiveAuditingSimpleCallbackData`] | 简洁 JSON |
//! | Detail | [`LiveAuditingDetailCallback`] → [`LiveAuditingDetailCallbackJob`] | 详细 JSON，内含 [`LiveAuditingJobDetail`] |
//!
//! ```ignore
//! let cb: LiveAuditingDetailCallback = serde_json::from_slice(body)?;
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
    fn test_create_live_auditing_request_xml() -> Result<()> {
        let req = CreateLiveAuditingJobRequest::builder()
            .input(
                LiveAuditingInput::builder()
                    .url("rtmp://example.com/live/123")
                    .data_id("id-1")
                    .user_info(CiAuditingUserInfo::builder().token_id("u1").build())
                    .build(),
            )
            .conf(
                LiveAuditingConf::builder()
                    .biz_type("biz")
                    .callback("https://callback.example.com/")
                    .callback_type(2)
                    .build(),
            )
            .storage_conf(LiveAuditingStorageConf::builder().path("live/").build())
            .build();
        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.starts_with("<Request>"));
        assert!(xml.contains("<Type>live_video</Type>"));
        assert!(xml.contains("<Url>rtmp://example.com/live/123</Url>"));
        assert!(xml.contains("<BizType>biz</BizType>"));
        assert!(xml.contains("<CallbackType>2</CallbackType>"));
        assert!(xml.contains("<Path>live/</Path>"));
        assert!(xml.contains("<TokenId>u1</TokenId>"));
        Ok(())
    }

    #[test]
    fn test_create_live_auditing_accepted_xml() -> Result<()> {
        let xml = concat!(
            "<Response><RequestId>req</RequestId><JobsDetail>",
            "<DataId>id-1</DataId>",
            "<JobId>job-1</JobId>",
            "<State>Submitted</State>",
            "<Type>live_video</Type>",
            "<Url>rtmp://example.com/live/123</Url>",
            "</JobsDetail></Response>",
        );
        let resp =
            CreateLiveAuditingJobResult::from_http(200, &http::HeaderMap::new(), xml.into())?;
        assert_eq!(resp.jobs_detail.job_id.as_deref(), Some("job-1"));
        assert_eq!(resp.jobs_detail.r#type.as_deref(), Some("live_video"));
        Ok(())
    }

    #[test]
    fn test_cancel_live_auditing_result_xml() -> Result<()> {
        let xml = concat!(
            "<Response><RequestId>req</RequestId><JobsDetail>",
            "<DataId>id-1</DataId>",
            "<JobId>job-1</JobId>",
            "<CreationTime>2019-07-07T12:12:12+0800</CreationTime>",
            "<State>Success</State>",
            "</JobsDetail></Response>",
        );
        let resp =
            CancelLiveAuditingJobResult::from_http(200, &http::HeaderMap::new(), xml.into())?;
        assert_eq!(resp.jobs_detail.job_id.as_deref(), Some("job-1"));
        assert_eq!(resp.jobs_detail.state.as_deref(), Some("Success"));
        Ok(())
    }

    #[test]
    fn test_describe_live_auditing_job_xml() -> Result<()> {
        let xml = concat!(
            "<Response><RequestId>req</RequestId><JobsDetail>",
            "<JobId>job-1</JobId>",
            "<State>Success</State>",
            "<Type>live_video</Type>",
            "<Label>Normal</Label>",
            "<Result>0</Result>",
            "<SnapshotCount>1</SnapshotCount>",
            "<Score>0</Score>",
            "<PornInfo><HitFlag>0</HitFlag><Count>0</Count><Score>0</Score></PornInfo>",
            "<Snapshot>",
            "<Url>http://example.com/0.jpg</Url>",
            "<SnapshotTime>1649387157000</SnapshotTime>",
            "<Text>hello</Text>",
            "<Label>Normal</Label>",
            "<Result>0</Result>",
            "<PornInfo><HitFlag>0</HitFlag><Score>0</Score>",
            "<OcrResults><Text>hello</Text><Keywords>foo</Keywords>",
            "<Location><X>1</X><Y>2</Y><Width>3</Width><Height>4</Height><Rotate>0</Rotate></Location>",
            "</OcrResults></PornInfo>",
            "</Snapshot>",
            "<AudioSection>",
            "<Url>http://example.com/0.mp3</Url>",
            "<OffsetTime>1649387157000</OffsetTime>",
            "<Duration>30000</Duration>",
            "<Result>0</Result>",
            "<PornInfo><HitFlag>0</HitFlag><Score>0</Score><Keywords>wc</Keywords></PornInfo>",
            "</AudioSection>",
            "</JobsDetail></Response>",
        );
        let resp =
            DescribeLiveAuditingJobResult::from_http(200, &http::HeaderMap::new(), xml.into())?;
        let detail = &resp.jobs_detail;
        assert_eq!(detail.r#type.as_deref(), Some("live_video"));
        assert_eq!(detail.snapshot_count, Some(1));
        assert_eq!(detail.snapshot[0].snapshot_time, Some(1_649_387_157_000));
        assert_eq!(
            detail.snapshot[0].porn_info.as_ref().unwrap().ocr_results[0].keywords,
            vec!["foo".to_string()]
        );
        assert_eq!(detail.audio_section[0].duration, Some(30000));
        assert_eq!(
            detail.audio_section[0].porn_info.as_ref().unwrap().keywords,
            vec!["wc".to_string()]
        );
        Ok(())
    }

    #[test]
    fn test_live_auditing_callbacks_json() -> Result<()> {
        let simple = r#"{
            "code": 0,
            "message": "success",
            "data": {
                "event": "ReviewVideo",
                "forbidden_status": 0,
                "result": 0,
                "trace_id": "job-1",
                "url": "https://example.com/live.flv",
                "porn_info": {"hit_flag": 0, "label": "", "count": 0},
                "cos_headers": {"x-cos-meta-id": "test"}
            }
        }"#;
        let simple_cb: LiveAuditingSimpleCallback = serde_json::from_str(simple)?;
        assert_eq!(simple_cb.code, 0);
        assert_eq!(
            simple_cb.data.as_ref().unwrap().event.as_deref(),
            Some("ReviewVideo")
        );

        let detail = r#"{
            "EventName": "ReviewVideo",
            "JobsDetail": {
                "JobId": "job-1",
                "State": "Success",
                "Url": "https://example.com/live.flv",
                "Label": "Normal",
                "Result": 0,
                "SnapshotCount": 1,
                "Type": "live_video",
                "PornInfo": {"HitFlag": 0, "Count": 0},
                "AdsInfo": {"HitFlag": 0, "Count": 0},
                "Snapshot": [{
                    "Url": "https://example.com/0.jpg",
                    "SnapshotTime": 41,
                    "PornInfo": {"HitFlag": 0, "Score": 0},
                    "AdsInfo": {"HitFlag": 0, "Score": 0}
                }],
                "AudioSection": [{
                    "Url": "https://example.com/0.mp3",
                    "OffsetTime": 0,
                    "Duration": 30000,
                    "PornInfo": {"HitFlag": 0},
                    "AdsInfo": {"HitFlag": 0}
                }],
                "BucketId": "examplebucket-1250000000",
                "Region": "ap-chongqing",
                "ForbidState": 0
            }
        }"#;
        let detail_cb: LiveAuditingDetailCallback = serde_json::from_str(detail)?;
        assert_eq!(detail_cb.event_name, "ReviewVideo");
        assert_eq!(
            detail_cb.jobs_detail.job.r#type.as_deref(),
            Some("live_video")
        );
        assert_eq!(
            detail_cb.jobs_detail.bucket_id.as_deref(),
            Some("examplebucket-1250000000")
        );
        Ok(())
    }
}
