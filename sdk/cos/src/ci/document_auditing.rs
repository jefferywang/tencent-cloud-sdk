//! 文档审核 API 类型
//!
//! 官方文档：
//! - 提交任务：<https://cloud.tencent.com/document/product/436/121175>
//! - 查询任务：<https://cloud.tencent.com/document/product/436/121176>
//! - 回调内容：<https://cloud.tencent.com/document/product/436/116558>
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

use std::collections::BTreeMap;
use bon::Builder;
use serde::{Deserialize, Serialize};
use crate::{
    FromHttpResponse,
    CosRequest,
    CosResponse,
    CosResult,
    RequestParts,
    Validate,
    ensure_non_empty_str,
};
use super::{CiAuditingListInfo, CiAuditingLocation, CiAuditingObjectResult, CiAuditingUserInfo};
use http::Method;
use super::CiService;

/// 提交文档审核任务请求
///
/// `object` 与 `url` 二选一。
#[derive(Debug, Clone, Default, Builder, Serialize)]
#[serde(rename = "Request")]
pub struct CreateDocumentAuditingJobRequest {
    /// 待审核文档
    #[serde(rename = "Input")]
    pub input: DocumentAuditingInput,

    /// 审核规则；不填则使用默认策略
    #[serde(rename = "Conf", default, skip_serializing_if = "Option::is_none")]
    pub conf: Option<DocumentAuditingConf>,
}

/// 待审核文档
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct DocumentAuditingInput {
    /// COS 对象键（与 `url` 二选一）
    #[builder(into)]
    #[serde(rename = "Object", default, skip_serializing_if = "Option::is_none")]
    pub object: Option<String>,

    /// 文档 URL
    #[builder(into)]
    #[serde(rename = "Url", default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,

    /// 文档类型（如 `doc` / `docx` / `pdf`）；无后缀时必填
    #[builder(into)]
    #[serde(rename = "Type", default, skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,

    /// 业务标识，最长 512 字节，原样返回
    #[builder(into)]
    #[serde(rename = "DataId", default, skip_serializing_if = "Option::is_none")]
    pub data_id: Option<String>,

    /// 业务用户信息
    #[serde(rename = "UserInfo", default, skip_serializing_if = "Option::is_none")]
    pub user_info: Option<CiAuditingUserInfo>,
}

/// 文档审核规则
///
/// 文档审核无 `CallbackVersion`，回调固定为详细结构（[`DocumentAuditingCallback`]）。
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct DocumentAuditingConf {
    /// 审核策略
    #[builder(into)]
    #[serde(rename = "BizType", default, skip_serializing_if = "Option::is_none")]
    pub biz_type: Option<String>,

    /// 回调地址（`http://` 或 `https://`）
    #[builder(into)]
    #[serde(rename = "Callback", default, skip_serializing_if = "Option::is_none")]
    pub callback: Option<String>,

    /// 回调分页：`1` 全部，`2` 仅违规，默认 1
    #[serde(
        rename = "CallbackType",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 回调片段类型：`1` 全部，`2` 仅违规
    pub callback_type: Option<i32>,

    /// 按分数自动冻结（仅 `Input.Object` 有效）
    #[serde(rename = "Freeze", default, skip_serializing_if = "Option::is_none")]
    pub freeze: Option<DocumentAuditingFreeze>,
}

/// 自动冻结阈值，取值 `[0, 100]`
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct DocumentAuditingFreeze {
    /// 色情分数阈值 `[0, 100]`，达到则自动冻结
    #[serde(rename = "PornScore", default, skip_serializing_if = "Option::is_none")]
    pub porn_score: Option<i32>,

    /// 广告分数阈值 `[0, 100]`，达到则自动冻结
    #[serde(rename = "AdsScore", default, skip_serializing_if = "Option::is_none")]
    pub ads_score: Option<i32>,
}

/// 提交文档审核任务响应
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreateDocumentAuditingJobResult {
    /// 每次请求的服务端 RequestId，排障时使用
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,

    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: DocumentAuditingJobAccepted,
}

/// 文档审核任务受理信息（提交任务回包）
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct DocumentAuditingJobAccepted {
    /// 业务标识，提交时传入则原样返回
    #[serde(rename = "DataId", default)]
    pub data_id: Option<String>,

    /// 任务 ID
    #[serde(rename = "JobId", default)]
    pub job_id: Option<String>,

    /// `Submitted` / `Success` / `Failed` / `Auditing`
    #[serde(rename = "State", default)]
    pub state: Option<String>,

    /// 任务创建时间
    #[serde(rename = "CreationTime", default)]
    pub creation_time: Option<String>,

    /// COS 对象键
    #[serde(rename = "Object", default)]
    pub object: Option<String>,

    /// 资源 URL
    #[serde(rename = "Url", default)]
    pub url: Option<String>,
}

/// 查询文档审核任务响应
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeDocumentAuditingJobResult {
    /// 每次请求的服务端 RequestId，排障时使用
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,

    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: DocumentAuditingJobDetail,
}

/// 文档审核任务详情（查询结果 / 回调共用）
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct DocumentAuditingJobDetail {
    /// 错误码；仅 `Failed` 时返回
    #[serde(rename = "Code", default)]
    pub code: Option<String>,

    /// 错误描述；仅失败时返回
    #[serde(rename = "Message", default)]
    pub message: Option<String>,

    /// 业务标识，提交时传入则原样返回
    #[serde(rename = "DataId", default)]
    pub data_id: Option<String>,

    /// 任务 ID
    #[serde(rename = "JobId", default)]
    pub job_id: Option<String>,

    /// `Submitted` / `Success` / `Failed` / `Auditing`
    #[serde(rename = "State", default)]
    pub state: Option<String>,

    /// `0` 正常，`1` 违规，`2` 疑似
    #[serde(rename = "Suggestion", default)]
    pub suggestion: Option<i32>,

    /// 优先级最高的恶意标签，如 `Normal` / `Porn` / `Ads`
    #[serde(rename = "Label", default)]
    pub label: Option<String>,

    /// 任务创建时间
    #[serde(rename = "CreationTime", default)]
    pub creation_time: Option<String>,

    /// COS 对象键
    #[serde(rename = "Object", default)]
    pub object: Option<String>,

    /// 资源 URL
    #[serde(rename = "Url", default)]
    pub url: Option<String>,

    /// 文档转图片后的总页数
    #[serde(rename = "PageCount", default)]
    pub page_count: Option<i32>,

    /// 各场景置信度最高值
    #[serde(rename = "Score", default)]
    pub score: Option<i32>,

    /// 各审核场景汇总结果
    #[serde(rename = "Labels", default)]
    pub labels: Option<DocumentAuditingLabels>,

    /// 文档分页审核结果
    #[serde(rename = "PageSegment", default)]
    pub page_segment: Option<DocumentAuditingPageSegment>,

    /// 业务用户信息
    #[serde(rename = "UserInfo", default)]
    pub user_info: Option<CiAuditingUserInfo>,

    /// 账号黑白名单结果
    #[serde(rename = "ListInfo", default)]
    pub list_info: Option<CiAuditingListInfo>,

    /// `0` 未冻结，`1` 已冻结，`2` 已转移
    #[serde(rename = "ForbidState", default)]
    pub forbid_state: Option<i32>,
}

/// 任务级场景汇总（`Labels`）
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct DocumentAuditingLabels {
    /// 涉黄场景审核结果
    #[serde(rename = "PornInfo", default)]
    pub porn_info: Option<DocumentAuditingSummarySceneInfo>,

    /// 广告场景审核结果
    #[serde(rename = "AdsInfo", default)]
    pub ads_info: Option<DocumentAuditingSummarySceneInfo>,

    /// 政治场景审核结果
    #[serde(rename = "PoliticsInfo", default)]
    pub politics_info: Option<DocumentAuditingSummarySceneInfo>,

    /// 暴恐场景审核结果
    #[serde(rename = "TerrorismInfo", default)]
    pub terrorism_info: Option<DocumentAuditingSummarySceneInfo>,
}

/// 任务级场景汇总条目
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct DocumentAuditingSummarySceneInfo {
    /// `0` 正常，`1` 确认违规，`2` 疑似
    #[serde(rename = "HitFlag", default)]
    pub hit_flag: Option<i32>,

    /// 命中审核信息的置信度最高值，范围 `[0, 100]`
    #[serde(rename = "Score", default)]
    pub score: Option<i32>,
}

/// 文档分页审核结果
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct DocumentAuditingPageSegment {
    /// 明细结果列表
    #[serde(rename = "Results", default)]
    pub results: Vec<DocumentAuditingPageResult>,
}

/// 单页（转图）审核结果
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct DocumentAuditingPageResult {
    /// 转图预览 URL（约 2 小时有效）
    #[serde(rename = "Url", default)]
    pub url: Option<String>,

    /// OCR 文本；策略开启文本检测时返回
    #[serde(rename = "Text", default)]
    pub text: Option<String>,

    /// 文档页码
    #[serde(rename = "PageNumber", default)]
    pub page_number: Option<i32>,

    /// 表格文件的 Sheet 页码
    #[serde(rename = "SheetNumber", default)]
    pub sheet_number: Option<i32>,

    /// 优先级最高的恶意标签，如 `Normal` / `Porn` / `Ads`
    #[serde(rename = "Label", default)]
    pub label: Option<String>,

    /// `0` 正常，`1` 违规，`2` 疑似
    #[serde(rename = "Suggestion", default)]
    pub suggestion: Option<i32>,

    /// 涉黄场景审核结果
    #[serde(rename = "PornInfo", default)]
    pub porn_info: Option<DocumentAuditingPageSceneInfo>,

    /// 广告场景审核结果
    #[serde(rename = "AdsInfo", default)]
    pub ads_info: Option<DocumentAuditingPageSceneInfo>,

    /// 政治场景审核结果
    #[serde(rename = "PoliticsInfo", default)]
    pub politics_info: Option<DocumentAuditingPageSceneInfo>,

    /// 暴恐场景审核结果
    #[serde(rename = "TerrorismInfo", default)]
    pub terrorism_info: Option<DocumentAuditingPageSceneInfo>,
}

/// 分页场景审核详情
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct DocumentAuditingPageSceneInfo {
    /// `0` 正常，`1` 确认违规，`2` 疑似
    #[serde(rename = "HitFlag", default)]
    pub hit_flag: Option<i32>,

    /// 命中的具体审核类别
    #[serde(rename = "Category", default)]
    pub category: Option<String>,

    /// 命中的子标签
    #[serde(rename = "SubLabel", default)]
    pub sub_label: Option<String>,

    /// 命中审核信息的置信度最高值，范围 `[0, 100]`
    #[serde(rename = "Score", default)]
    pub score: Option<i32>,

    /// OCR 文本识别命中详情
    #[serde(rename = "OcrResults", default)]
    pub ocr_results: Vec<DocumentAuditingOcrResult>,

    /// 风险库命中详情
    #[serde(rename = "LibResults", default)]
    pub lib_results: Vec<DocumentAuditingImageLibResult>,

    /// 物体检测命中详情
    #[serde(rename = "ObjectResults", default)]
    pub object_results: Vec<CiAuditingObjectResult>,
}

/// OCR 命中片段
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct DocumentAuditingOcrResult {
    /// 识别出的文本内容
    #[serde(rename = "Text", default)]
    pub text: Option<String>,

    /// 命中的关键词
    #[serde(rename = "Keywords", default)]
    pub keywords: Vec<String>,

    /// 检测框位置
    #[serde(rename = "Location", default)]
    pub location: Option<CiAuditingLocation>,
}

/// 图片风险库命中
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct DocumentAuditingImageLibResult {
    /// 命中的风险库图片样本 ID
    #[serde(rename = "ImageId", default)]
    pub image_id: Option<String>,

    /// 命中审核信息的置信度最高值，范围 `[0, 100]`
    #[serde(rename = "Score", default)]
    pub score: Option<i32>,
}

/// 文档审核回调（JSON，`EventName` 为 `ReviewDocument`）
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/116558>
#[derive(Debug, Clone, Default, Deserialize)]
pub struct DocumentAuditingCallback {
    /// 回调事件名
    #[serde(rename = "EventName", default)]
    pub event_name: String,

    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: DocumentAuditingCallbackJob,
}

/// 回调中的任务详情
#[derive(Debug, Clone, Default, Deserialize)]
pub struct DocumentAuditingCallbackJob {
    /// 任务详情主体
    #[serde(flatten)]
    pub job: DocumentAuditingJobDetail,

    /// 存储桶名称
    #[serde(rename = "BucketId", default)]
    pub bucket_id: Option<String>,

    /// 地域
    #[serde(rename = "Region", default)]
    pub region: Option<String>,

    /// 上传时的自定义 Header；未设置则不返回
    #[serde(rename = "CosHeaders", default)]
    pub cos_headers: Option<BTreeMap<String, String>>,
}

impl<'a> CiService<'a> {

    // -----------------------------------------------------------------------
    // 文档审核
    // -----------------------------------------------------------------------

    /// 提交文档审核任务
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/121175>
    ///
    /// 异步接口；审核 COS 对象或 URL，提交后通过
    /// [`describe_document_auditing_job`](Self::describe_document_auditing_job) 或回调获取结果。
    pub async fn create_document_auditing_job(
        &self,
        req: CreateDocumentAuditingJobRequest,
    ) -> CosResult<CosResponse<CreateDocumentAuditingJobResult>> {
        req.validate()?;

        let url = self.client.make_ci_url("document/auditing")?;
        let mut parts = RequestParts::default();
        parts.set_xml_body(&req)?;

        let request = CosRequest::builder()
            .url(url)
            .method(Method::POST)
            .headers(parts.headers)
            .query(parts.query)
            .maybe_body(parts.body)
            .build();
        self.client.execute(request).await
    }


    /// 查询文档审核任务结果
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/121176>
    pub async fn describe_document_auditing_job(
        &self,
        job_id: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeDocumentAuditingJobResult>> {
        let job_id = job_id.into();
        ensure_non_empty_str(&job_id, "job_id")?;

        let url = self
            .client
            .make_ci_url(&format!("document/auditing/{job_id}"))?;
        let request = self.client.simple_request(url, Method::GET);
        self.client.execute(request).await
    }

}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::FromHttpResponse;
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
