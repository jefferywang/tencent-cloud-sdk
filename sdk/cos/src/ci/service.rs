//! 存储桶绑定 / 查询 / 解绑数据万象
//!
//! 官方文档：
//! - 绑定：<https://cloud.tencent.com/document/product/460/97479>
//! - 解绑：<https://cloud.tencent.com/document/product/460/97480>
//! - 查询状态：<https://cloud.tencent.com/document/product/460/97481>
//! - 查询已绑定桶列表：<https://cloud.tencent.com/document/product/460/97527>

use bon::Builder;
use http::Method;
use tencent_cloud_cos_derive::CosOptions;

use super::CiService;
use crate::{CosRequest, CosResponse, CosResult, FromHttpResponse, RequestParts};

/// 绑定数据万象后返回的存储桶信息
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct CiBucketInfo {
    /// 存储桶 ID（`BucketName-APPID`）
    #[serde(rename = "BucketId", default)]
    pub bucket_id: Option<String>,
    /// 所在地域
    #[serde(rename = "Region", default)]
    pub region: Option<String>,
}

/// 开通并绑定数据万象响应（`PUT /`）
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct OpenCiServiceResult {
    /// 请求 ID
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,
    /// 绑定后的存储桶信息
    #[serde(rename = "CIBucket", default)]
    pub ci_bucket: Option<CiBucketInfo>,
}

/// 查询存储桶绑定数据万象状态（`GET /`，JSON）
///
/// `CIStatus`：`on` 已绑定；`off` 未绑定；`unbinding` 解绑中。
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize, FromHttpResponse)]
#[cos(from_http = "json")]
pub struct GetCiServiceResult {
    /// 绑定状态
    #[serde(rename = "CIStatus", default)]
    pub ci_status: Option<String>,
}

/// 查询已绑定数据万象的存储桶列表选项（`GET /cibuckets`）
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct DescribeCiBucketsOptions {
    /// 存储桶名称前缀
    #[builder(into)]
    #[cos(query = "bucketName")]
    pub bucket_name: Option<String>,
    /// 标签搜索，`tagKey;tagVal`
    #[builder(into)]
    #[cos(query = "tagKey")]
    pub tag_key: Option<String>,
    /// 页码，默认 1
    #[cos(query = "pageNumber")]
    pub page_number: Option<i32>,
    /// 每页个数，默认 10
    #[cos(query = "pageSize")]
    pub page_size: Option<i32>,
}

/// 已绑定数据万象的存储桶条目
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct DescribeCiBucketItem {
    /// 存储桶 ID（`BucketName-APPID`）
    #[serde(rename = "BucketId", default)]
    pub bucket_id: Option<String>,
    /// 存储桶名称
    #[serde(rename = "BucketName", default)]
    pub bucket_name: Option<String>,
    /// 账号 AppID
    #[serde(rename = "AppId", default)]
    pub app_id: Option<String>,
    /// 开通时间戳
    #[serde(rename = "CreateTime", default)]
    pub create_time: Option<String>,
    /// 地域
    #[serde(rename = "Region", default)]
    pub region: Option<String>,
    /// `0` COS 侧已删除；`1` 正常；`3` 解绑中
    #[serde(rename = "Status", default)]
    pub status: Option<String>,
}

/// 查询已绑定数据万象的存储桶列表响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeCiBucketsResult {
    /// 请求 ID
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,
    /// 总数
    #[serde(rename = "TotalCount", default)]
    pub total_count: Option<i32>,
    /// 当前页
    #[serde(rename = "PageNumber", default)]
    pub page_number: Option<i32>,
    /// 每页个数
    #[serde(rename = "PageSize", default)]
    pub page_size: Option<i32>,
    /// 是否展示了所有资源
    #[serde(rename = "IsAll", default)]
    pub is_all: Option<String>,
    /// 桶列表
    #[serde(rename = "CIBucketList", default)]
    pub ci_bucket_list: Vec<DescribeCiBucketItem>,
}

impl<'a> CiService<'a> {
    /// 开通数据万象并绑定当前存储桶（`PUT /`）
    ///
    /// Host 为 `{bucket}.ci.{region}.myqcloud.com`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/460/97479>
    pub async fn open_ci_service(&self) -> CosResult<CosResponse<OpenCiServiceResult>> {
        let url = self.client.make_ci_url("")?;
        let request = self.client.simple_request(url, Method::PUT);
        self.client.execute(request).await
    }

    /// 查询当前存储桶是否已绑定数据万象（`GET /`）
    ///
    /// 响应为 JSON，见 [`GetCiServiceResult`]。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/460/97481>
    pub async fn get_ci_service(&self) -> CosResult<CosResponse<GetCiServiceResult>> {
        let url = self.client.make_ci_url("")?;
        let request = self.client.simple_request(url, Method::GET);
        self.client.execute(request).await
    }

    /// 解除当前存储桶与数据万象的绑定（`PUT /?unbind`）
    ///
    /// 解绑后桶内对象仍保留在 COS；若存在工作流、批量任务、自动审核等配置则可能失败。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/460/97480>
    pub async fn close_ci_service(&self) -> CosResult<CosResponse<()>> {
        let url = self.client.make_ci_url("")?;
        let mut parts = RequestParts::default();
        parts.insert_query("unbind", "");
        let request = CosRequest::builder()
            .url(url)
            .method(Method::PUT)
            .headers(parts.headers)
            .query(parts.query)
            .build();
        self.client.execute(request).await
    }

    /// 查询当前账号已绑定数据万象的存储桶列表（`GET /cibuckets`）
    ///
    /// Host 为账号级 `ci.{region}.myqcloud.com`，与单桶状态 [`get_ci_service`](Self::get_ci_service) 不同。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/460/97527>
    pub async fn describe_ci_buckets(
        &self,
        opt: Option<DescribeCiBucketsOptions>,
    ) -> CosResult<CosResponse<DescribeCiBucketsResult>> {
        let url = self.client.make_ci_account_url("cibuckets")?;
        let parts = RequestParts::from_options(opt.as_ref())?;
        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(parts.headers)
            .query(parts.query)
            .build();
        self.client.execute(request).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_ci_service_result_xml() {
        let xml = r#"<?xml version="1.0" encoding="utf-8"?>
<Response>
  <RequestId>NjJmMzRlZGZfOTBmYTUwNjRfNzI0XXXX</RequestId>
  <CIBucket>
    <BucketId>test-1234567890</BucketId>
    <Region>ap-chongqing</Region>
  </CIBucket>
</Response>"#;
        let r: OpenCiServiceResult = quick_xml::de::from_str(xml).unwrap();
        assert_eq!(
            r.request_id.as_deref(),
            Some("NjJmMzRlZGZfOTBmYTUwNjRfNzI0XXXX")
        );
        let bucket = r.ci_bucket.expect("CIBucket");
        assert_eq!(bucket.bucket_id.as_deref(), Some("test-1234567890"));
        assert_eq!(bucket.region.as_deref(), Some("ap-chongqing"));
    }

    #[test]
    fn get_ci_service_result_json() {
        let body = br#"{"CIStatus":"on"}"#;
        let r: GetCiServiceResult = serde_json::from_slice(body).unwrap();
        assert_eq!(r.ci_status.as_deref(), Some("on"));
    }

    #[test]
    fn describe_ci_buckets_result_xml() {
        let xml = r#"<Response>
  <RequestId>NjQwNmZiMGFfMmI1NzMyMWVfMTRlOWM3XXXX</RequestId>
  <TotalCount>5</TotalCount>
  <PageNumber>1</PageNumber>
  <PageSize>10</PageSize>
  <CIBucketList>
    <BucketId>test-cd1-1234567890</BucketId>
    <BucketName>test-cd1</BucketName>
    <AppId>1234567890</AppId>
    <CreateTime>1677576084</CreateTime>
    <Region>ap-chengdu</Region>
    <Status>1</Status>
  </CIBucketList>
  <CIBucketList>
    <BucketId>test-cq-1234567890</BucketId>
    <BucketName>test-cq</BucketName>
    <AppId>1234567890</AppId>
    <CreateTime>1677655284</CreateTime>
    <Region>ap-chongqing</Region>
    <Status>1</Status>
  </CIBucketList>
  <IsAll>false</IsAll>
</Response>"#;
        let r: DescribeCiBucketsResult = quick_xml::de::from_str(xml).unwrap();
        assert_eq!(r.total_count, Some(5));
        assert_eq!(r.ci_bucket_list.len(), 2);
        assert_eq!(
            r.ci_bucket_list[0].bucket_id.as_deref(),
            Some("test-cd1-1234567890")
        );
        assert_eq!(r.is_all.as_deref(), Some("false"));
    }
}
