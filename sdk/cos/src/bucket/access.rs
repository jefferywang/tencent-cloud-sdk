//! 存储桶访问控制 API（ACL / Policy / CORS / Referer / Tagging / Website）

use http::Method;

use crate::{
    CosRequest, CosResponse, CosResult, RequestParts, Validate,
    helper::md5_base64,
    object::{AccessControlPolicy, Tagging},
};

use super::{
    BucketPolicy, BucketPutAclOptions, BucketService, CorsConfiguration, RefererConfiguration,
    WebsiteConfiguration,
};

impl<'a> BucketService<'a> {
    /// 获取存储桶 ACL
    ///
    /// 对应 COS API: GET Bucket acl
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/7733>
    pub async fn get_acl(&self) -> CosResult<CosResponse<AccessControlPolicy>> {
        let mut url = self.client.bucket_url()?.clone();
        url.query_pairs_mut().append_key_only("acl");
        let request = self.client.simple_request(url, Method::GET);
        self.client.execute(request).await
    }

    /// 设置存储桶 ACL
    ///
    /// 对应 COS API: PUT Bucket acl
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/7737>
    ///
    /// 通过请求头或 XML 请求体设置 ACL，二者只能选其一。使用请求体时 SDK 会自动计算
    /// `Content-MD5`。这是覆盖操作，新 ACL 会替换原有 ACL。
    pub async fn put_acl(&self, opt: BucketPutAclOptions) -> CosResult<CosResponse<()>> {
        opt.validate()?;
        let has_policy = opt.access_control_policy.is_some();

        let mut url = self.client.bucket_url()?.clone();
        url.query_pairs_mut().append_key_only("acl");

        let mut parts = RequestParts::from_options(Some(&opt))?;
        if has_policy {
            let content_md5 = md5_base64(parts.body.as_deref().unwrap_or_default());
            parts.insert_header("content-md5", &content_md5)?;
        }

        let request = CosRequest::builder()
            .url(url)
            .method(Method::PUT)
            .headers(parts.headers)
            .query(parts.query)
            .maybe_body(parts.body)
            .build();

        self.client.execute(request).await
    }

    /// 设置存储桶 CORS
    ///
    /// 对应 COS API: PUT Bucket cors
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/8279>
    ///
    /// 最多 100 条规则；SDK 会自动计算并设置 `Content-MD5`。
    pub async fn put_cors(&self, cfg: CorsConfiguration) -> CosResult<CosResponse<()>> {
        cfg.validate()?;

        let mut url = self.client.bucket_url()?.clone();
        url.query_pairs_mut().append_key_only("cors");

        let mut parts = RequestParts::default();
        parts.set_xml_body(&cfg)?;
        let content_md5 = md5_base64(parts.body.as_deref().unwrap_or_default());
        parts.insert_header("content-md5", &content_md5)?;

        let request = CosRequest::builder()
            .url(url)
            .method(Method::PUT)
            .headers(parts.headers)
            .query(parts.query)
            .maybe_body(parts.body)
            .build();

        self.client.execute(request).await
    }

    /// 获取存储桶 CORS
    ///
    /// 对应 COS API: GET Bucket cors
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/8274>
    pub async fn get_cors(&self) -> CosResult<CosResponse<CorsConfiguration>> {
        let mut url = self.client.bucket_url()?.clone();
        url.query_pairs_mut().append_key_only("cors");
        let request = self.client.simple_request(url, Method::GET);
        self.client.execute(request).await
    }

    /// 删除存储桶 CORS
    ///
    /// 对应 COS API: DELETE Bucket cors
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/8283>
    ///
    /// 成功时通常返回 HTTP 204。
    pub async fn delete_cors(&self) -> CosResult<CosResponse<()>> {
        let mut url = self.client.bucket_url()?.clone();
        url.query_pairs_mut().append_key_only("cors");
        let request = self.client.simple_request(url, Method::DELETE);
        self.client.execute(request).await
    }

    /// 设置存储桶权限策略
    ///
    /// 对应 COS API: PUT Bucket policy
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/8282>
    ///
    /// 覆盖写。SDK 会自动计算并设置 `Content-MD5`，`Content-Type` 为 `application/json`。
    /// 成功时通常返回 HTTP 204。
    pub async fn put_policy(&self, policy: BucketPolicy) -> CosResult<CosResponse<()>> {
        policy.validate()?;

        let mut url = self.client.bucket_url()?.clone();
        url.query_pairs_mut().append_key_only("policy");

        let mut parts = RequestParts::default();
        parts.set_json_body(&policy)?;
        let content_md5 = md5_base64(parts.body.as_deref().unwrap_or_default());
        parts.insert_header("content-md5", &content_md5)?;

        let request = CosRequest::builder()
            .url(url)
            .method(Method::PUT)
            .headers(parts.headers)
            .query(parts.query)
            .maybe_body(parts.body)
            .build();

        self.client.execute(request).await
    }

    /// 获取存储桶权限策略
    ///
    /// 对应 COS API: GET Bucket policy
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/8276>
    pub async fn get_policy(&self) -> CosResult<CosResponse<BucketPolicy>> {
        let mut url = self.client.bucket_url()?.clone();
        url.query_pairs_mut().append_key_only("policy");
        let request = self.client.simple_request(url, Method::GET);
        self.client.execute(request).await
    }

    /// 删除存储桶权限策略
    ///
    /// 对应 COS API: DELETE Bucket policy
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/8285>
    ///
    /// 成功或不存在时通常返回 HTTP 204；会删除该桶全部权限策略。
    pub async fn delete_policy(&self) -> CosResult<CosResponse<()>> {
        let mut url = self.client.bucket_url()?.clone();
        url.query_pairs_mut().append_key_only("policy");
        let request = self.client.simple_request(url, Method::DELETE);
        self.client.execute(request).await
    }

    /// 设置存储桶防盗链
    ///
    /// 对应 COS API: PUT Bucket referer
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/32492>
    ///
    /// SDK 会自动计算并设置 `Content-MD5`。
    pub async fn put_referer(&self, cfg: RefererConfiguration) -> CosResult<CosResponse<()>> {
        cfg.validate()?;

        let mut url = self.client.bucket_url()?.clone();
        url.query_pairs_mut().append_key_only("referer");

        let mut parts = RequestParts::default();
        parts.set_xml_body(&cfg)?;
        let content_md5 = md5_base64(parts.body.as_deref().unwrap_or_default());
        parts.insert_header("content-md5", &content_md5)?;

        let request = CosRequest::builder()
            .url(url)
            .method(Method::PUT)
            .headers(parts.headers)
            .query(parts.query)
            .maybe_body(parts.body)
            .build();

        self.client.execute(request).await
    }

    /// 获取存储桶防盗链配置
    ///
    /// 对应 COS API: GET Bucket referer
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/32493>
    pub async fn get_referer(&self) -> CosResult<CosResponse<RefererConfiguration>> {
        let mut url = self.client.bucket_url()?.clone();
        url.query_pairs_mut().append_key_only("referer");
        let request = self.client.simple_request(url, Method::GET);
        self.client.execute(request).await
    }

    /// 设置存储桶标签
    ///
    /// 对应 COS API: PUT Bucket tagging
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/34838>
    ///
    /// 最多 50 个标签；覆盖写。SDK 会自动计算并设置 `Content-MD5`。
    /// 成功时通常返回 HTTP 204。
    pub async fn put_tagging(&self, tagging: Tagging) -> CosResult<CosResponse<()>> {
        tagging.validate(50)?;

        let mut url = self.client.bucket_url()?.clone();
        url.query_pairs_mut().append_key_only("tagging");

        let mut parts = RequestParts::default();
        parts.set_xml_body(&tagging)?;
        let content_md5 = md5_base64(parts.body.as_deref().unwrap_or_default());
        parts.insert_header("content-md5", &content_md5)?;

        let request = CosRequest::builder()
            .url(url)
            .method(Method::PUT)
            .headers(parts.headers)
            .query(parts.query)
            .maybe_body(parts.body)
            .build();

        self.client.execute(request).await
    }

    /// 获取存储桶标签
    ///
    /// 对应 COS API: GET Bucket tagging
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/34837>
    pub async fn get_tagging(&self) -> CosResult<CosResponse<Tagging>> {
        let mut url = self.client.bucket_url()?.clone();
        url.query_pairs_mut().append_key_only("tagging");
        let request = self.client.simple_request(url, Method::GET);
        self.client.execute(request).await
    }

    /// 删除存储桶标签
    ///
    /// 对应 COS API: DELETE Bucket tagging
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/34836>
    ///
    /// 成功时通常返回 HTTP 204；会删除该桶全部标签。
    pub async fn delete_tagging(&self) -> CosResult<CosResponse<()>> {
        let mut url = self.client.bucket_url()?.clone();
        url.query_pairs_mut().append_key_only("tagging");
        let request = self.client.simple_request(url, Method::DELETE);
        self.client.execute(request).await
    }

    /// 设置存储桶静态网站
    ///
    /// 对应 COS API: PUT Bucket website
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/31930>
    ///
    /// 覆盖写；配置 XML 不超过 64KB。SDK 会自动计算并设置 `Content-MD5`。
    pub async fn put_website(&self, cfg: WebsiteConfiguration) -> CosResult<CosResponse<()>> {
        cfg.validate()?;

        let mut url = self.client.bucket_url()?.clone();
        url.query_pairs_mut().append_key_only("website");

        let mut parts = RequestParts::default();
        parts.set_xml_body(&cfg)?;
        let content_md5 = md5_base64(parts.body.as_deref().unwrap_or_default());
        parts.insert_header("content-md5", &content_md5)?;

        let request = CosRequest::builder()
            .url(url)
            .method(Method::PUT)
            .headers(parts.headers)
            .query(parts.query)
            .maybe_body(parts.body)
            .build();

        self.client.execute(request).await
    }

    /// 获取存储桶静态网站配置
    ///
    /// 对应 COS API: GET Bucket website
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/31929>
    pub async fn get_website(&self) -> CosResult<CosResponse<WebsiteConfiguration>> {
        let mut url = self.client.bucket_url()?.clone();
        url.query_pairs_mut().append_key_only("website");
        let request = self.client.simple_request(url, Method::GET);
        self.client.execute(request).await
    }

    /// 删除存储桶静态网站配置
    ///
    /// 对应 COS API: DELETE Bucket website
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/31928>
    ///
    /// 成功时通常返回 HTTP 204。
    pub async fn delete_website(&self) -> CosResult<CosResponse<()>> {
        let mut url = self.client.bucket_url()?.clone();
        url.query_pairs_mut().append_key_only("website");
        let request = self.client.simple_request(url, Method::DELETE);
        self.client.execute(request).await
    }
}
