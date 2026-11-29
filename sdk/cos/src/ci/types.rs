//! 数据万象（CI）请求 / 响应类型

use super::CiService;
use crate::{
    CosRequest, CosResponse, CosResult, FromHttpResponse, RequestParts, Validate,
    ensure_non_empty_str, helper::md5_base64,
};
use bon::Builder;
use http::Method;
use serde::{Deserialize, Serialize};

/// 提交病毒检测任务请求体
///
/// 官方文档：
/// - COS：<https://cloud.tencent.com/document/product/436/63961>
/// - CI：<https://cloud.tencent.com/document/product/460/63964>
///
/// [`CreateVirusJobInput::object`] 与 [`CreateVirusJobInput::url`] 二者只能选其一。
#[derive(Debug, Clone, Default, Builder, Serialize)]
#[serde(rename = "Request")]
pub struct CreateVirusJobRequest {
    /// 待检测文件
    #[serde(rename = "Input")]
    pub input: CreateVirusJobInput,

    /// 检测规则
    #[serde(rename = "Conf")]
    pub conf: CreateVirusJobConf,
}

/// 待检测文件信息
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct CreateVirusJobInput {
    /// COS 对象键，如 `test/virus.doc`（与 [`url`](Self::url) 互斥）
    #[builder(into)]
    #[serde(rename = "Object", default, skip_serializing_if = "Option::is_none")]
    pub object: Option<String>,

    /// 文件 URL（与 [`object`](Self::object) 互斥）
    #[builder(into)]
    #[serde(rename = "Url", default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

/// 病毒检测规则配置
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct CreateVirusJobConf {
    /// 检测类型，当前固定为 `Virus`
    #[builder(into)]
    #[serde(rename = "DetectType")]
    pub detect_type: String,

    /// 结果回调地址（`http://` 或 `https://`）
    #[builder(into)]
    #[serde(rename = "Callback", default, skip_serializing_if = "Option::is_none")]
    pub callback: Option<String>,
}

impl CreateVirusJobConf {
    /// 默认病毒检测配置（`DetectType = Virus`）
    pub fn virus() -> Self {
        Self {
            detect_type: "Virus".into(),
            callback: None,
        }
    }
}

/// 提交病毒检测任务响应
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreateVirusJobResult {
    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: VirusJobDetail,
}

/// 查询病毒检测任务结果响应
///
/// 官方文档：
/// - COS：<https://cloud.tencent.com/document/product/436/63962>
/// - CI：<https://cloud.tencent.com/document/product/460/63965>
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeVirusJobResult {
    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: VirusJobDetail,
}

/// 病毒检测任务详情
#[derive(Debug, Clone, Default, Deserialize)]
pub struct VirusJobDetail {
    /// 错误码（仅 `Failed` 时有意义）
    #[serde(rename = "Code", default)]
    pub code: Option<String>,

    /// 错误描述（仅 `Failed` 时有意义）
    #[serde(rename = "Message", default)]
    pub message: Option<String>,

    /// 任务 ID
    #[serde(rename = "JobId", default)]
    pub job_id: String,

    /// 状态：`Submitted` / `Success` / `Failed` / `Auditing`
    #[serde(rename = "State", default)]
    pub state: String,

    /// 创建时间
    #[serde(rename = "CreationTime", default)]
    pub creation_time: Option<String>,

    /// COS 对象键（按 Object 提交时）
    #[serde(rename = "Object", default)]
    pub object: Option<String>,

    /// 文件 URL（按 Url 提交时）
    #[serde(rename = "Url", default)]
    pub url: Option<String>,

    /// 检测建议：`normal` / `block`
    #[serde(rename = "Suggestion", default)]
    pub suggestion: Option<String>,

    /// 检测明细
    #[serde(rename = "DetectDetail", default)]
    pub detect_detail: Vec<VirusDetectDetail>,
}

/// 单组检测明细
#[derive(Debug, Clone, Default, Deserialize)]
pub struct VirusDetectDetail {
    /// 文件级结果列表
    #[serde(rename = "Result", default)]
    pub results: Vec<VirusDetectResultItem>,
}

/// 单条病毒检测结果
#[derive(Debug, Clone, Default, Deserialize)]
pub struct VirusDetectResultItem {
    /// 病毒名称
    #[serde(rename = "VirusName", default)]
    pub virus_name: String,
}

impl<'a> CiService<'a> {
    // -----------------------------------------------------------------------
    // 病毒检测
    // -----------------------------------------------------------------------

    /// 提交病毒检测任务
    ///
    /// 对应 CI API: 提交病毒检测任务
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/63961>
    /// - CI：<https://cloud.tencent.com/document/product/460/63964>
    ///
    /// 异步接口；提交后通过 [`describe_virus_job`](Self::describe_virus_job) 查询结果。
    /// SDK 会自动计算并设置 `Content-MD5`。
    pub async fn create_virus_job(
        &self,
        req: CreateVirusJobRequest,
    ) -> CosResult<CosResponse<CreateVirusJobResult>> {
        req.validate()?;

        let url = self.client.make_ci_url("virus/detect")?;
        let mut parts = RequestParts::default();
        parts.set_xml_body(&req)?;
        let content_md5 = md5_base64(parts.body.as_deref().unwrap_or_default());
        parts.insert_header("content-md5", &content_md5)?;

        let request = CosRequest::builder()
            .url(url)
            .method(Method::POST)
            .headers(parts.headers)
            .query(parts.query)
            .maybe_body(parts.body)
            .build();

        self.client.execute(request).await
    }

    /// 查询病毒检测任务结果
    ///
    /// 对应 CI API: 查询病毒检测任务结果
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/63962>
    /// - CI：<https://cloud.tencent.com/document/product/460/63965>
    pub async fn describe_virus_job(
        &self,
        job_id: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeVirusJobResult>> {
        let job_id = job_id.into();
        ensure_non_empty_str(&job_id, "job_id")?;

        let url = self.client.make_ci_url(&format!("virus/detect/{job_id}"))?;
        let request = self.client.simple_request(url, Method::GET);
        self.client.execute(request).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::Result;

    #[test]
    fn test_create_virus_job_request_xml() -> Result<()> {
        let req = CreateVirusJobRequest::builder()
            .input(
                CreateVirusJobInput::builder()
                    .object("test/virus.doc")
                    .build(),
            )
            .conf(CreateVirusJobConf::virus())
            .build();
        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.starts_with("<Request>"));
        assert!(xml.contains("<Object>test/virus.doc</Object>"));
        assert!(xml.contains("<DetectType>Virus</DetectType>"));
        assert!(!xml.contains("<Url>"));
        Ok(())
    }

    #[test]
    fn test_create_virus_job_result_xml() -> Result<()> {
        let xml = concat!(
            "<Response>",
            "<JobsDetail>",
            "<JobId>ssb1ca9fc8a3ed11ea834c525400863904</JobId>",
            "<State>Submitted</State>",
            "<CreationTime>2020-07-07T12:12:12+08:00</CreationTime>",
            "<Object>test/virus.doc</Object>",
            "</JobsDetail>",
            "</Response>",
        );
        let resp: CreateVirusJobResult = quick_xml::de::from_str(xml)?;
        assert_eq!(
            resp.jobs_detail.job_id,
            "ssb1ca9fc8a3ed11ea834c525400863904"
        );
        assert_eq!(resp.jobs_detail.state, "Submitted");
        assert_eq!(resp.jobs_detail.object.as_deref(), Some("test/virus.doc"));
        Ok(())
    }

    #[test]
    fn test_describe_virus_job_result_xml() -> Result<()> {
        let xml = concat!(
            "<Response>",
            "<JobsDetail>",
            "<JobId>job-1</JobId>",
            "<State>Success</State>",
            "<Suggestion>block</Suggestion>",
            "<Object>a.php</Object>",
            "<DetectDetail>",
            "<Result><VirusName>Bk.YDWebShell.Php.Small.11100752</VirusName></Result>",
            "<Result><VirusName>Bk.YDWebShell.Php.Small.11100752</VirusName></Result>",
            "</DetectDetail>",
            "</JobsDetail>",
            "</Response>",
        );
        let resp: DescribeVirusJobResult = quick_xml::de::from_str(xml)?;
        assert_eq!(resp.jobs_detail.state, "Success");
        assert_eq!(resp.jobs_detail.suggestion.as_deref(), Some("block"));
        assert_eq!(resp.jobs_detail.detect_detail.len(), 1);
        assert_eq!(resp.jobs_detail.detect_detail[0].results.len(), 2);
        assert_eq!(
            resp.jobs_detail.detect_detail[0].results[0].virus_name,
            "Bk.YDWebShell.Php.Small.11100752"
        );
        Ok(())
    }
}
