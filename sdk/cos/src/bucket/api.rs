use http::Method;

use crate::{
    CosError, CosRequest, CosResponse, CosResult, RequestParts,
    bucket::{
        BucketGetObjectVersionsOptions, BucketGetObjectVersionsResult, BucketGetObjectsOptions,
        BucketHeadResult, BucketPolicy, BucketPutAclOptions, BucketPutOptions, BucketService,
        CorsConfiguration, LifecycleConfiguration, ListBucketResult,
    },
    helper::md5_base64,
    object::AccessControlPolicy,
};

impl<'a> BucketService<'a> {
    /// 创建存储桶
    ///
    /// 对应 COS API: PUT Bucket
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/7738>
    ///
    /// # Arguments
    /// * `opt` - 可选的创建选项（ACL 等）
    pub async fn put(&self, opt: Option<BucketPutOptions>) -> CosResult<CosResponse<()>> {
        let url = self.client.bucket_url()?.clone();
        let request = self.client.build_request(url, Method::PUT, opt.as_ref())?;
        self.client.execute(request).await
    }

    /// 列出存储桶中的对象
    ///
    /// 对应 COS API: GET Bucket (List Objects)
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/7734>
    ///
    /// # Arguments
    /// * `opt` - 可选的查询参数（前缀过滤、分页等）
    ///
    /// # encoding-type
    ///
    /// SDK 不对返回结果做解码。指定 `encoding_type = "url"` 时，
    /// `Contents.Key`、`Prefix`、`Marker`、`NextMarker`、`Delimiter`、`CommonPrefixes.Prefix`
    /// 为 URL 编码后的值，需自行调用 [`decode_uri_component`](crate::decode_uri_component) 解码；
    /// 翻页时 `next_marker` 原样传回作为下一页的 `marker`。
    pub async fn get_object_list(
        &self,
        opt: Option<BucketGetObjectsOptions>,
    ) -> CosResult<CosResponse<ListBucketResult>> {
        let url = self.client.bucket_url()?.clone();
        let request = self.client.build_request(url, Method::GET, opt.as_ref())?;
        self.client.execute(request).await
    }

    /// 检查存储桶是否存在及是否有权限访问
    ///
    /// 对应 COS API: HEAD Bucket
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/7735>
    ///
    /// 返回:
    /// - 200: 存在且有权限，`data` 中包含地域与 AZ 类型
    /// - 403: 存在但无权限
    /// - 404: 不存在
    pub async fn head(&self) -> CosResult<CosResponse<BucketHeadResult>> {
        let url = self.client.bucket_url()?.clone();
        let request = self.client.simple_request(url, Method::HEAD);
        self.client.execute(request).await
    }

    /// 判断存储桶是否存在
    ///
    /// 封装了 HEAD Bucket，返回 true/false
    pub async fn is_exist(&self) -> CosResult<bool> {
        match self.head().await {
            Ok(_) => Ok(true),
            Err(CosError::Server(ref resp)) if resp.status_code == 404 => Ok(false),
            Err(e) => Err(e),
        }
    }

    /// 删除存储桶
    ///
    /// 对应 COS API: DELETE Bucket
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/7732>
    ///
    /// 注意：Bucket 必须为空才能删除
    pub async fn delete(&self) -> CosResult<CosResponse<()>> {
        let url = self.client.bucket_url()?.clone();
        let request = self.client.simple_request(url, Method::DELETE);
        self.client.execute(request).await
    }

    /// 获取对象版本列表
    ///
    /// 对应 COS API: GET Bucket Object Versions
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/35521>
    ///
    /// # Arguments
    /// * `opt` - 可选的查询参数
    ///
    /// # encoding-type
    ///
    /// SDK 不对返回结果做解码。指定 `encoding_type = "url"` 时，
    /// `Version.Key`、`DeleteMarker.Key`、`Prefix`、`KeyMarker`、`NextKeyMarker`、`Delimiter`、
    /// `CommonPrefixes.Prefix` 为 URL 编码后的值，需自行调用
    /// [`decode_uri_component`](crate::decode_uri_component) 解码；
    /// 翻页时 `next_key_marker`、`next_version_id_marker` 原样传回。
    pub async fn get_object_versions(
        &self,
        opt: Option<BucketGetObjectVersionsOptions>,
    ) -> CosResult<CosResponse<BucketGetObjectVersionsResult>> {
        let mut url = self.client.bucket_url()?.clone();
        url.query_pairs_mut().append_pair("versions", "");
        let request = self.client.build_request(url, Method::GET, opt.as_ref())?;
        self.client.execute(request).await
    }

    /// 获取存储桶 ACL
    ///
    /// 对应 COS API: GET Bucket acl
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/7733>
    pub async fn get_acl(&self) -> CosResult<CosResponse<AccessControlPolicy>> {
        let mut url = self.client.bucket_url()?.clone();
        url.query_pairs_mut().append_pair("acl", "");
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
        let has_policy = opt.access_control_policy.is_some();
        let has_headers = opt.acl.as_ref().is_some_and(|a| !a.is_empty());
        if has_policy == has_headers {
            return Err(CosError::InvalidParameter(
                "put_acl requires either ACL headers or AccessControlPolicy body, exclusive".into(),
            ));
        }
        if let Some(policy) = opt.access_control_policy.as_ref()
            && policy.access_control_list.grants.len() > 100
        {
            return Err(CosError::InvalidParameter(
                "AccessControlList supports at most 100 Grant entries".into(),
            ));
        }

        let mut url = self.client.bucket_url()?.clone();
        url.query_pairs_mut().append_pair("acl", "");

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
        if cfg.rules.is_empty() {
            return Err(CosError::InvalidParameter(
                "put_cors requires at least one CORSRule".into(),
            ));
        }
        if cfg.rules.len() > 100 {
            return Err(CosError::InvalidParameter(
                "put_cors supports at most 100 CORSRule entries".into(),
            ));
        }
        for (i, rule) in cfg.rules.iter().enumerate() {
            if rule.allowed_origins.is_empty() {
                return Err(CosError::InvalidParameter(format!(
                    "CORSRule[{i}].AllowedOrigin is required"
                )));
            }
            if rule.allowed_methods.is_empty() {
                return Err(CosError::InvalidParameter(format!(
                    "CORSRule[{i}].AllowedMethod is required"
                )));
            }
        }

        let mut url = self.client.bucket_url()?.clone();
        url.query_pairs_mut().append_pair("cors", "");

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
        url.query_pairs_mut().append_pair("cors", "");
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
        url.query_pairs_mut().append_pair("cors", "");
        let request = self.client.simple_request(url, Method::DELETE);
        self.client.execute(request).await
    }

    /// 设置存储桶生命周期
    ///
    /// 对应 COS API: PUT Bucket lifecycle
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/8280>
    ///
    /// 覆盖写；最多 1000 条规则。SDK 会自动计算并设置 `Content-MD5`。
    pub async fn put_lifecycle(&self, cfg: LifecycleConfiguration) -> CosResult<CosResponse<()>> {
        if cfg.rules.is_empty() {
            return Err(CosError::InvalidParameter(
                "put_lifecycle requires at least one Rule".into(),
            ));
        }
        if cfg.rules.len() > 1000 {
            return Err(CosError::InvalidParameter(
                "put_lifecycle supports at most 1000 Rule entries".into(),
            ));
        }
        for (i, rule) in cfg.rules.iter().enumerate() {
            if rule.status != "Enabled" && rule.status != "Disabled" {
                return Err(CosError::InvalidParameter(format!(
                    "LifecycleRule[{i}].Status must be Enabled or Disabled"
                )));
            }
        }

        let mut url = self.client.bucket_url()?.clone();
        url.query_pairs_mut().append_pair("lifecycle", "");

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

    /// 获取存储桶生命周期
    ///
    /// 对应 COS API: GET Bucket lifecycle
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/8278>
    ///
    /// 未配置时服务端返回 `NoSuchLifecycleConfiguration`（404）。
    pub async fn get_lifecycle(&self) -> CosResult<CosResponse<LifecycleConfiguration>> {
        let mut url = self.client.bucket_url()?.clone();
        url.query_pairs_mut().append_pair("lifecycle", "");
        let request = self.client.simple_request(url, Method::GET);
        self.client.execute(request).await
    }

    /// 删除存储桶生命周期
    ///
    /// 对应 COS API: DELETE Bucket lifecycle
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/8284>
    ///
    /// 成功时通常返回 HTTP 204；会删除该桶全部生命周期规则。
    pub async fn delete_lifecycle(&self) -> CosResult<CosResponse<()>> {
        let mut url = self.client.bucket_url()?.clone();
        url.query_pairs_mut().append_pair("lifecycle", "");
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
        if policy.statement.is_empty() {
            return Err(CosError::InvalidParameter(
                "put_policy requires at least one Statement".into(),
            ));
        }

        let mut url = self.client.bucket_url()?.clone();
        url.query_pairs_mut().append_pair("policy", "");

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
        url.query_pairs_mut().append_pair("policy", "");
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
        url.query_pairs_mut().append_pair("policy", "");
        let request = self.client.simple_request(url, Method::DELETE);
        self.client.execute(request).await
    }
}
