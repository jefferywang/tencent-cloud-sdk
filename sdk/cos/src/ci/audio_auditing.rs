//! 音频审核 API 类型
//!
//! 官方文档：
//! - 提交任务：<https://cloud.tencent.com/document/product/436/119488>
//! - 查询任务：<https://cloud.tencent.com/document/product/436/119489>
//! - 回调内容：<https://cloud.tencent.com/document/product/436/116555>

use std::collections::BTreeMap;

use bon::Builder;
use serde::{Deserialize, Serialize};

use crate::FromHttpResponse;

use super::{CiAuditingListInfo, CiAuditingUserInfo};

/// 提交音频审核任务请求
#[derive(Debug, Clone, Default, Builder, Serialize)]
#[serde(rename = "Request")]
pub struct CreateAudioAuditingJobRequest {
    /// 待审核音频
    #[serde(rename = "Input")]
    pub input: AudioAuditingInput,

    /// 审核规则；不填则使用默认策略
    #[serde(rename = "Conf", default, skip_serializing_if = "Option::is_none")]
    pub conf: Option<AudioAuditingConf>,
}

/// 待审核音频
///
/// `object` 与 `url` 二选一。
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct AudioAuditingInput {
    /// COS 对象键
    #[builder(into)]
    #[serde(rename = "Object", default, skip_serializing_if = "Option::is_none")]
    pub object: Option<String>,

    /// 音频 URL
    #[builder(into)]
    #[serde(rename = "Url", default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,

    /// 业务标识，最长 512 字节，原样返回
    #[builder(into)]
    #[serde(rename = "DataId", default, skip_serializing_if = "Option::is_none")]
    pub data_id: Option<String>,

    /// 业务用户信息
    #[serde(rename = "UserInfo", default, skip_serializing_if = "Option::is_none")]
    pub user_info: Option<CiAuditingUserInfo>,
}

/// 音频审核规则
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct AudioAuditingConf {
    /// 审核策略
    #[builder(into)]
    #[serde(rename = "BizType", default, skip_serializing_if = "Option::is_none")]
    pub biz_type: Option<String>,

    /// 回调地址（`http://` 或 `https://`）
    #[builder(into)]
    #[serde(rename = "Callback", default, skip_serializing_if = "Option::is_none")]
    pub callback: Option<String>,

    /// 回调结构：`Simple` / `Detail`，默认 `Simple`
    #[builder(into)]
    #[serde(
        rename = "CallbackVersion",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub callback_version: Option<String>,

    /// 回调片段：`1` 全部，`2` 仅违规，默认 1
    #[serde(
        rename = "CallbackType",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub callback_type: Option<i32>,

    /// 按分数自动冻结（仅 `Input.Object` 有效）
    #[serde(rename = "Freeze", default, skip_serializing_if = "Option::is_none")]
    pub freeze: Option<AudioAuditingFreeze>,
}

/// 自动冻结阈值，取值 `[0, 100]`
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct AudioAuditingFreeze {
    #[serde(rename = "PornScore", default, skip_serializing_if = "Option::is_none")]
    pub porn_score: Option<i32>,

    #[serde(rename = "AdsScore", default, skip_serializing_if = "Option::is_none")]
    pub ads_score: Option<i32>,
}

/// 提交音频审核任务响应
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreateAudioAuditingJobResult {
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,

    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: AudioAuditingJobAccepted,
}

/// 音频审核任务受理信息（提交任务回包）
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct AudioAuditingJobAccepted {
    #[serde(rename = "DataId", default)]
    pub data_id: Option<String>,

    #[serde(rename = "JobId", default)]
    pub job_id: Option<String>,

    /// `Submitted` / `Success` / `Failed` / `Auditing`
    #[serde(rename = "State", default)]
    pub state: Option<String>,

    #[serde(rename = "CreationTime", default)]
    pub creation_time: Option<String>,

    #[serde(rename = "Object", default)]
    pub object: Option<String>,

    #[serde(rename = "Url", default)]
    pub url: Option<String>,
}

/// 查询音频审核任务响应
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeAudioAuditingJobResult {
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,

    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: AudioAuditingJobDetail,
}

/// 音频审核任务详情（查询结果 / 详细回调共用结论字段）
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct AudioAuditingJobDetail {
    /// 错误码；仅 `Failed` 时返回
    #[serde(rename = "Code", default)]
    pub code: Option<String>,

    #[serde(rename = "Message", default)]
    pub message: Option<String>,

    #[serde(rename = "DataId", default)]
    pub data_id: Option<String>,

    #[serde(rename = "JobId", default)]
    pub job_id: Option<String>,

    /// `Submitted` / `Success` / `Failed` / `Auditing`
    #[serde(rename = "State", default)]
    pub state: Option<String>,

    #[serde(rename = "CreationTime", default)]
    pub creation_time: Option<String>,

    #[serde(rename = "Object", default)]
    pub object: Option<String>,

    #[serde(rename = "Url", default)]
    pub url: Option<String>,

    #[serde(rename = "Label", default)]
    pub label: Option<String>,

    #[serde(rename = "SubLabel", default)]
    pub sub_label: Option<String>,

    /// `0` 正常，`1` 违规，`2` 疑似
    #[serde(rename = "Result", default)]
    pub result: Option<i32>,

    /// 整段音频识别出的文本
    #[serde(rename = "AudioText", default)]
    pub audio_text: Option<String>,

    #[serde(rename = "PornInfo", default)]
    pub porn_info: Option<AudioAuditingJobSceneInfo>,

    #[serde(rename = "AdsInfo", default)]
    pub ads_info: Option<AudioAuditingJobSceneInfo>,

    #[serde(rename = "PoliticsInfo", default)]
    pub politics_info: Option<AudioAuditingJobSceneInfo>,

    #[serde(rename = "TerrorismInfo", default)]
    pub terrorism_info: Option<AudioAuditingJobSceneInfo>,

    #[serde(rename = "Section", default)]
    pub section: Vec<AudioAuditingSection>,

    #[serde(rename = "UserInfo", default)]
    pub user_info: Option<CiAuditingUserInfo>,

    #[serde(rename = "ListInfo", default)]
    pub list_info: Option<CiAuditingListInfo>,

    /// `0` 未冻结，`1` 已冻结，`2` 已转移
    #[serde(rename = "ForbidState", default)]
    pub forbid_state: Option<i32>,
}

/// 任务级场景审核详情
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct AudioAuditingJobSceneInfo {
    /// `0` 正常，`1` 确认违规，`2` 疑似
    #[serde(rename = "HitFlag", default)]
    pub hit_flag: Option<i32>,

    #[serde(rename = "Score", default)]
    pub score: Option<i32>,

    #[serde(rename = "Label", default)]
    pub label: Option<String>,

    #[serde(rename = "Category", default)]
    pub category: Option<String>,

    #[serde(rename = "SubLabel", default)]
    pub sub_label: Option<String>,
}

/// 音频片段审核结果
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct AudioAuditingSection {
    #[serde(rename = "Url", default)]
    pub url: Option<String>,

    #[serde(rename = "Text", default)]
    pub text: Option<String>,

    /// 片段起始时间，单位毫秒
    #[serde(rename = "OffsetTime", default)]
    pub offset_time: Option<i64>,

    /// 片段时长，单位毫秒
    #[serde(rename = "Duration", default)]
    pub duration: Option<i64>,

    #[serde(rename = "Label", default)]
    pub label: Option<String>,

    #[serde(rename = "SubLabel", default)]
    pub sub_label: Option<String>,

    /// `0` 正常，`1` 违规，`2` 疑似
    #[serde(rename = "Result", default)]
    pub result: Option<i32>,

    #[serde(rename = "PornInfo", default)]
    pub porn_info: Option<AudioAuditingSectionSceneInfo>,

    #[serde(rename = "AdsInfo", default)]
    pub ads_info: Option<AudioAuditingSectionSceneInfo>,

    #[serde(rename = "PoliticsInfo", default)]
    pub politics_info: Option<AudioAuditingSectionSceneInfo>,

    #[serde(rename = "TerrorismInfo", default)]
    pub terrorism_info: Option<AudioAuditingSectionSceneInfo>,
}

/// 片段级场景审核详情
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct AudioAuditingSectionSceneInfo {
    #[serde(rename = "HitFlag", default)]
    pub hit_flag: Option<i32>,

    #[serde(rename = "Score", default)]
    pub score: Option<i32>,

    #[serde(rename = "Category", default)]
    pub category: Option<String>,

    #[serde(rename = "Keywords", default)]
    pub keywords: Vec<String>,

    #[serde(rename = "LibResults", default)]
    pub lib_results: Vec<AudioAuditingTextLibResult>,
}

/// 音频文本风险库命中
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct AudioAuditingTextLibResult {
    /// `1` 预设风险库，`2` 自定义风险库
    #[serde(rename = "LibType", default)]
    pub lib_type: Option<i32>,

    #[serde(rename = "LibName", default)]
    pub lib_name: Option<String>,

    #[serde(rename = "Keywords", default)]
    pub keywords: Vec<String>,
}

/// 音频审核简洁回调（`X-Ci-Content-Version: Simple`，JSON）
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/116555>
#[derive(Debug, Clone, Default, Deserialize)]
pub struct AudioAuditingSimpleCallback {
    pub code: i32,

    #[serde(default)]
    pub message: Option<String>,

    #[serde(default)]
    pub data: Option<AudioAuditingSimpleCallbackData>,
}

/// 简洁回调中的 `data`
#[derive(Debug, Clone, Default, Deserialize)]
pub struct AudioAuditingSimpleCallbackData {
    #[serde(default)]
    pub trace_id: Option<String>,

    #[serde(default)]
    pub url: Option<String>,

    /// 固定为 `ReviewAudio`
    #[serde(default)]
    pub event: Option<String>,

    #[serde(default)]
    pub result: Option<i32>,

    #[serde(default)]
    pub forbidden_status: Option<i32>,

    #[serde(default)]
    pub data_id: Option<String>,

    #[serde(default)]
    pub cos_headers: Option<BTreeMap<String, String>>,

    #[serde(default)]
    pub porn_info: Option<AudioAuditingSimpleSceneInfo>,

    #[serde(default)]
    pub ads_info: Option<AudioAuditingSimpleSceneInfo>,
}

/// 简洁回调中的单个场景
#[derive(Debug, Clone, Default, Deserialize)]
pub struct AudioAuditingSimpleSceneInfo {
    #[serde(default)]
    pub hit_flag: Option<i32>,

    #[serde(default)]
    pub score: Option<i32>,

    #[serde(default)]
    pub label: Option<String>,
}

/// 音频审核详细回调（`X-Ci-Content-Version: Detail`，JSON）
#[derive(Debug, Clone, Default, Deserialize)]
pub struct AudioAuditingDetailCallback {
    #[serde(rename = "EventName", default)]
    pub event_name: String,

    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: AudioAuditingDetailCallbackJob,
}

/// 详细回调中的任务详情
#[derive(Debug, Clone, Default, Deserialize)]
pub struct AudioAuditingDetailCallbackJob {
    #[serde(flatten)]
    pub job: AudioAuditingJobDetail,

    #[serde(rename = "BucketId", default)]
    pub bucket_id: Option<String>,

    #[serde(rename = "Region", default)]
    pub region: Option<String>,

    /// 上传时的自定义 Header；未设置则不返回
    #[serde(rename = "CosHeaders", default)]
    pub cos_headers: Option<BTreeMap<String, String>>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::FromHttpResponse;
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
