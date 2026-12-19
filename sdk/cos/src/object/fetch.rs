//! 异步拉取（Fetch Task）API
//!
//! 官方文档：
//! - 概述：<https://cloud.tencent.com/document/product/436/53421>
//! - 发起：<https://cloud.tencent.com/document/product/436/53420>
//! - 查询：<https://cloud.tencent.com/document/product/436/53418>

use http::Method;

use super::ObjectService;
use crate::{
    CosError, CosRequest, CosResponse, CosResult, RequestParts, Validate, ensure_non_empty_str,
    helper::url_encode,
    object::{GetFetchTaskResult, PutFetchTaskOptions, PutFetchTaskResult},
};

impl<'a> ObjectService<'a> {
    /// 发起离线回源（异步拉取）任务
    ///
    /// 对应 COS API: PUT FetchTask / 发起离线回源
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/53420>
    ///
    /// 请求发往 `{region}.migration.myqcloud.com/{bucket}/`（见 [`BaseUrl::fetch_url`](crate::BaseUrl::fetch_url)）。
    /// `bucket` 省略时从当前客户端的 `bucket_url` Host 解析标准 COS 域名中的桶名。
    ///
    /// 使用前需为 COS 服务角色授予目标桶的上传权限，参见
    /// [异步拉取](https://cloud.tencent.com/document/product/436/53421)。
    ///
    /// HTTP 200 但业务 `code != 0` 时返回 [`CosError::Server`]。
    pub async fn put_fetch_task(
        &self,
        opt: PutFetchTaskOptions,
        bucket: Option<&str>,
    ) -> CosResult<CosResponse<PutFetchTaskResult>> {
        opt.validate()?;
        let bucket = resolve_fetch_bucket(self, bucket)?;
        let url = self.client.make_fetch_url(&format!("{bucket}/"))?;

        let mut parts = RequestParts::default();
        parts.set_json_body(&opt)?;

        let request = CosRequest::builder()
            .url(url)
            .method(Method::POST)
            .headers(parts.headers)
            .query(parts.query)
            .maybe_body(parts.body)
            .build();

        self.client.execute(request).await
    }

    /// 查询离线回源（异步拉取）任务进度
    ///
    /// 对应 COS API: GET FetchTask / 查询进度
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/53418>
    ///
    /// `task_id` 来自 [`PutFetchTaskResult`] 的
    /// [`task_id`](crate::object::PutFetchTaskData::task_id)。
    /// `bucket` 省略规则同 [`put_fetch_task`](Self::put_fetch_task)。
    ///
    /// HTTP 200 但业务 `code != 0` 时返回 [`CosError::Server`]。
    /// `data.status = TASK_FAILED` 表示任务失败，仍作为一次成功的进度查询返回。
    pub async fn get_fetch_task(
        &self,
        task_id: impl Into<String>,
        bucket: Option<&str>,
    ) -> CosResult<CosResponse<GetFetchTaskResult>> {
        let task_id = task_id.into();
        ensure_non_empty_str(&task_id, "task_id")?;
        let bucket = resolve_fetch_bucket(self, bucket)?;
        let url = self
            .client
            .make_fetch_url(&format!("{bucket}/{}", url_encode(&task_id)))?;

        let request = self.client.simple_request(url, Method::GET);
        self.client.execute(request).await
    }
}

fn resolve_fetch_bucket(svc: &ObjectService<'_>, bucket: Option<&str>) -> CosResult<String> {
    if let Some(name) = bucket {
        ensure_non_empty_str(name, "bucket")?;
        return Ok(name.to_string());
    }

    let host = svc
        .client
        .bucket_url()?
        .host_str()
        .ok_or_else(|| CosError::InvalidConfig("bucket_url missing host".into()))?;
    parse_bucket_from_cos_host(host).ok_or_else(|| {
        CosError::InvalidParameter(
            "cannot parse bucket from bucket_url; pass bucket explicitly for custom domains".into(),
        )
    })
}

/// 从标准 COS Host 解析桶名：`{bucket}.cos.{region}.myqcloud.com`
fn parse_bucket_from_cos_host(host: &str) -> Option<String> {
    let host = host.split(':').next().unwrap_or(host);
    let parts: Vec<&str> = host.split('.').collect();
    if parts.len() < 5 {
        return None;
    }
    if parts[1] != "cos" {
        return None;
    }
    let domain = parts[3..].join(".");
    if domain != "myqcloud.com" && domain != "tencentcos.cn" {
        return None;
    }
    Some(parts[0].to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::object::PutFetchTaskOptions;

    #[test]
    fn test_parse_bucket_from_cos_host() {
        assert_eq!(
            parse_bucket_from_cos_host("examplebucket-1250000000.cos.ap-guangzhou.myqcloud.com")
                .as_deref(),
            Some("examplebucket-1250000000")
        );
        assert!(parse_bucket_from_cos_host("cdn.example.com").is_none());
        assert!(
            parse_bucket_from_cos_host(
                "examplebucket-x--1250000000.cosrapid.ap-shanghai.myqcloud.com"
            )
            .is_none()
        );
    }

    #[test]
    fn test_put_fetch_task_options_json() {
        let opt = PutFetchTaskOptions::builder()
            .url("http://example.com/a%20b")
            .key("movie.mp4")
            .ignore_same_key(true)
            .on_key_exist("override")
            .success_callback_url("http://example.com/ok")
            .build();
        let json = serde_json::to_string(&opt).unwrap();
        assert!(json.contains(r#""Url":"http://example.com/a%20b""#));
        assert!(json.contains(r#""Key":"movie.mp4""#));
        assert!(json.contains(r#""IgnoreSameKey":true"#));
        assert!(json.contains(r#""OnKeyExist":"override""#));
        assert!(!json.contains("MD5"));
    }

    #[test]
    fn test_put_fetch_task_result_json() {
        let json = r#"{
            "code":0,
            "message":"SUCCESS",
            "request_id":"NjE0ZGMxMDhfMmZjMjNiMGFfNWY2N18yOTRjYWE=",
            "data":{"taskid":"NjE0ZGMxMDhfMmZjMjNiMGFfNWY2N18yOTRjYWE="}
        }"#;
        let r: PutFetchTaskResult = serde_json::from_str(json).unwrap();
        assert_eq!(r.code, Some(0));
        assert_eq!(r.data.task_id, "NjE0ZGMxMDhfMmZjMjNiMGFfNWY2N18yOTRjYWE=");
    }

    #[test]
    fn test_get_fetch_task_result_json() {
        let json = r#"{
            "code":0,
            "message":"SUCCESS",
            "request_id":"abc",
            "data":{
                "code":"Forbidden",
                "msg":"The specified download can not be allowed.",
                "percent":0,
                "status":"TASK_FAILED"
            }
        }"#;
        let r: GetFetchTaskResult = serde_json::from_str(json).unwrap();
        assert_eq!(r.data.status.as_deref(), Some("TASK_FAILED"));
        assert_eq!(r.data.percent, Some(0));
        assert_eq!(
            r.data.message.as_deref(),
            Some("The specified download can not be allowed.")
        );
    }
}
