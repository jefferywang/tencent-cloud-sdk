use http::Method;

use crate::{
    CosError, CosRequest, CosResponse, CosResult, RequestParts, Validate,
    bucket::{
        AccelerateConfiguration, BucketGetObjectVersionsOptions, BucketGetObjectVersionsResult,
        BucketGetObjectsOptions, BucketHeadResult, BucketLoggingStatus, BucketPolicy,
        BucketPutAclOptions, BucketPutOptions, BucketService, CorsConfiguration,
        IntelligentTieringConfiguration, InventoryConfiguration, LifecycleConfiguration,
        ListBucketIntelligentTieringConfigurations, ListBucketResult,
        ListInventoryConfigurationResult, ListInventoryOptions, PostInventoryResult,
        RefererConfiguration, ReplicationConfiguration, ServerSideEncryptionConfiguration,
        VersioningConfiguration, WebsiteConfiguration,
    },
    ensure_non_empty_str,
    helper::md5_base64,
    object::{AccessControlPolicy, Tagging},
};

use super::validate::ensure_inventory_id;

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
        url.query_pairs_mut().append_key_only("versions");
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

    /// 设置存储桶生命周期
    ///
    /// 对应 COS API: PUT Bucket lifecycle
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/8280>
    ///
    /// 覆盖写；最多 1000 条规则。SDK 会自动计算并设置 `Content-MD5`。
    pub async fn put_lifecycle(&self, cfg: LifecycleConfiguration) -> CosResult<CosResponse<()>> {
        cfg.validate()?;

        let mut url = self.client.bucket_url()?.clone();
        url.query_pairs_mut().append_key_only("lifecycle");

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
        url.query_pairs_mut().append_key_only("lifecycle");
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
        url.query_pairs_mut().append_key_only("lifecycle");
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

    /// 设置存储桶智能分层规则
    ///
    /// 对应 COS API: PUT Bucket IntelligentTiering
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/48348>
    ///
    /// 查询参数 `id` 取自配置中的 [`IntelligentTieringConfiguration::id`]。
    /// `id = "default"` 用于开启智能分层并设置低频层；其它 id 为归档 / 深度归档规则。
    pub async fn put_intelligent_tiering(
        &self,
        cfg: IntelligentTieringConfiguration,
    ) -> CosResult<CosResponse<()>> {
        cfg.validate()?;

        let mut url = self.client.bucket_url()?.clone();
        url.query_pairs_mut()
            .append_key_only("intelligent-tiering")
            .append_pair("id", &cfg.id);

        let mut parts = RequestParts::default();
        parts.set_xml_body(&cfg)?;

        let request = CosRequest::builder()
            .url(url)
            .method(Method::PUT)
            .headers(parts.headers)
            .query(parts.query)
            .maybe_body(parts.body)
            .build();

        self.client.execute(request).await
    }

    /// 获取指定智能分层规则
    ///
    /// 对应 COS API: GET Bucket IntelligentTiering
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/48349>
    ///
    /// `id = "default"` 查询低频层规则；其它 id 查询归档 / 深度归档规则。
    pub async fn get_intelligent_tiering(
        &self,
        id: impl Into<String>,
    ) -> CosResult<CosResponse<IntelligentTieringConfiguration>> {
        let id = id.into();
        ensure_non_empty_str(&id, "id")?;

        let mut url = self.client.bucket_url()?.clone();
        url.query_pairs_mut()
            .append_key_only("intelligent-tiering")
            .append_pair("id", &id);
        let request = self.client.simple_request(url, Method::GET);
        self.client.execute(request).await
    }

    /// 列出存储桶全部智能分层规则
    ///
    /// 对应 COS API: LIST Bucket IntelligentTiering Configurations
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/106783>
    ///
    /// 每个存储桶最多 1000 条规则。
    pub async fn list_intelligent_tiering(
        &self,
    ) -> CosResult<CosResponse<ListBucketIntelligentTieringConfigurations>> {
        let mut url = self.client.bucket_url()?.clone();
        url.query_pairs_mut().append_key_only("intelligent-tiering");
        let request = self.client.simple_request(url, Method::GET);
        self.client.execute(request).await
    }

    /// 删除智能分层归档 / 深度归档规则
    ///
    /// 对应 COS API: DELETE Bucket IntelligentTiering
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/106784>
    ///
    /// 仅支持删除非 `default` 规则；`default` 低频层规则不可删除。
    /// 成功时通常返回 HTTP 204。
    pub async fn delete_intelligent_tiering(
        &self,
        id: impl Into<String>,
    ) -> CosResult<CosResponse<()>> {
        let id = id.into();
        ensure_non_empty_str(&id, "id")?;
        if id == "default" {
            return Err(CosError::InvalidParameter(
                "cannot delete IntelligentTiering rule with id default".into(),
            ));
        }

        let mut url = self.client.bucket_url()?.clone();
        url.query_pairs_mut()
            .append_key_only("intelligent-tiering")
            .append_pair("id", &id);
        let request = self.client.simple_request(url, Method::DELETE);
        self.client.execute(request).await
    }

    /// 创建周期性清单任务
    ///
    /// 对应 COS API: PUT Bucket inventory
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/33707>
    ///
    /// 每个存储桶最多 1000 条。查询参数 `id` 取自配置中的 [`InventoryConfiguration::id`]。
    /// SDK 会自动计算并设置 `Content-MD5`。
    pub async fn put_inventory(&self, cfg: InventoryConfiguration) -> CosResult<CosResponse<()>> {
        cfg.validate_periodic()?;

        let mut url = self.client.bucket_url()?.clone();
        url.query_pairs_mut()
            .append_key_only("inventory")
            .append_pair("id", &cfg.id);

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

    /// 获取指定清单任务
    ///
    /// 对应 COS API: GET Bucket inventory
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/33705>
    pub async fn get_inventory(
        &self,
        id: impl Into<String>,
    ) -> CosResult<CosResponse<InventoryConfiguration>> {
        let id = id.into();
        ensure_inventory_id(&id)?;

        let mut url = self.client.bucket_url()?.clone();
        url.query_pairs_mut()
            .append_key_only("inventory")
            .append_pair("id", &id);
        let request = self.client.simple_request(url, Method::GET);
        self.client.execute(request).await
    }

    /// 列出存储桶清单任务
    ///
    /// 对应 COS API: List Bucket Inventory Configurations
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/33706>
    ///
    /// 每页最多 100 条；通过 [`ListInventoryOptions::continuation_token`] 翻页。
    pub async fn list_inventory(
        &self,
        opt: Option<ListInventoryOptions>,
    ) -> CosResult<CosResponse<ListInventoryConfigurationResult>> {
        let mut url = self.client.bucket_url()?.clone();
        url.query_pairs_mut().append_key_only("inventory");
        let request = self.client.build_request(url, Method::GET, opt.as_ref())?;
        self.client.execute(request).await
    }

    /// 删除指定清单任务
    ///
    /// 对应 COS API: DELETE Bucket inventory
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/33704>
    ///
    /// 成功时通常返回 HTTP 204。
    pub async fn delete_inventory(&self, id: impl Into<String>) -> CosResult<CosResponse<()>> {
        let id = id.into();
        ensure_inventory_id(&id)?;

        let mut url = self.client.bucket_url()?.clone();
        url.query_pairs_mut()
            .append_key_only("inventory")
            .append_pair("id", &id);
        let request = self.client.simple_request(url, Method::DELETE);
        self.client.execute(request).await
    }

    /// 创建一次性清单任务
    ///
    /// 对应 COS API: POST Bucket inventory
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/83382>
    ///
    /// 提交后立即执行且只执行一次；配置中不得包含 `IsEnabled` / `Schedule`。
    /// SDK 会自动计算并设置 `Content-MD5`。
    pub async fn post_inventory(
        &self,
        cfg: InventoryConfiguration,
    ) -> CosResult<CosResponse<PostInventoryResult>> {
        cfg.validate_once()?;

        let mut url = self.client.bucket_url()?.clone();
        url.query_pairs_mut()
            .append_key_only("inventory")
            .append_pair("id", &cfg.id);

        let mut parts = RequestParts::default();
        parts.set_xml_body(&cfg)?;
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

    /// 设置存储桶版本控制
    ///
    /// 对应 COS API: PUT Bucket versioning
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/19889>
    ///
    /// 开启后只能暂停（`Suspended`），不能关闭。
    pub async fn put_versioning(&self, cfg: VersioningConfiguration) -> CosResult<CosResponse<()>> {
        cfg.validate()?;

        let mut url = self.client.bucket_url()?.clone();
        url.query_pairs_mut().append_key_only("versioning");

        let mut parts = RequestParts::default();
        parts.set_xml_body(&cfg)?;

        let request = CosRequest::builder()
            .url(url)
            .method(Method::PUT)
            .headers(parts.headers)
            .query(parts.query)
            .maybe_body(parts.body)
            .build();

        self.client.execute(request).await
    }

    /// 获取存储桶版本控制状态
    ///
    /// 对应 COS API: GET Bucket versioning
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/19888>
    ///
    /// 从未启用时 [`VersioningConfiguration::status`] 为 `None`。
    pub async fn get_versioning(&self) -> CosResult<CosResponse<VersioningConfiguration>> {
        let mut url = self.client.bucket_url()?.clone();
        url.query_pairs_mut().append_key_only("versioning");
        let request = self.client.simple_request(url, Method::GET);
        self.client.execute(request).await
    }

    /// 设置存储桶复制
    ///
    /// 对应 COS API: PUT Bucket replication
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/19223>
    ///
    /// 覆盖写；源/目标桶均需已开启版本控制。SDK 会自动计算并设置 `Content-MD5`。
    pub async fn put_replication(
        &self,
        cfg: ReplicationConfiguration,
    ) -> CosResult<CosResponse<()>> {
        cfg.validate()?;

        let mut url = self.client.bucket_url()?.clone();
        url.query_pairs_mut().append_key_only("replication");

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

    /// 获取存储桶复制配置
    ///
    /// 对应 COS API: GET Bucket replication
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/19222>
    pub async fn get_replication(&self) -> CosResult<CosResponse<ReplicationConfiguration>> {
        let mut url = self.client.bucket_url()?.clone();
        url.query_pairs_mut().append_key_only("replication");
        let request = self.client.simple_request(url, Method::GET);
        self.client.execute(request).await
    }

    /// 删除存储桶复制配置
    ///
    /// 对应 COS API: DELETE Bucket replication
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/19221>
    ///
    /// 成功时通常返回 HTTP 204；会删除该桶全部复制规则。
    pub async fn delete_replication(&self) -> CosResult<CosResponse<()>> {
        let mut url = self.client.bucket_url()?.clone();
        url.query_pairs_mut().append_key_only("replication");
        let request = self.client.simple_request(url, Method::DELETE);
        self.client.execute(request).await
    }

    /// 设置存储桶访问日志
    ///
    /// 对应 COS API: PUT Bucket logging
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/17054>
    ///
    /// 覆盖写；[`BucketLoggingStatus::logging_enabled`] 为 `None` 时关闭日志。
    /// SDK 会自动计算并设置 `Content-MD5`。
    pub async fn put_logging(&self, cfg: BucketLoggingStatus) -> CosResult<CosResponse<()>> {
        cfg.validate()?;

        let mut url = self.client.bucket_url()?.clone();
        url.query_pairs_mut().append_key_only("logging");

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

    /// 获取存储桶访问日志配置
    ///
    /// 对应 COS API: GET Bucket logging
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/17053>
    pub async fn get_logging(&self) -> CosResult<CosResponse<BucketLoggingStatus>> {
        let mut url = self.client.bucket_url()?.clone();
        url.query_pairs_mut().append_key_only("logging");
        let request = self.client.simple_request(url, Method::GET);
        self.client.execute(request).await
    }

    /// 设置存储桶全球加速
    ///
    /// 对应 COS API: PUT Bucket accelerate
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/38869>
    ///
    /// 开启后只能暂停（`Suspended`），不能关闭。
    pub async fn put_accelerate(&self, cfg: AccelerateConfiguration) -> CosResult<CosResponse<()>> {
        cfg.validate()?;

        let mut url = self.client.bucket_url()?.clone();
        url.query_pairs_mut().append_key_only("accelerate");

        let mut parts = RequestParts::default();
        parts.set_xml_body(&cfg)?;

        let request = CosRequest::builder()
            .url(url)
            .method(Method::PUT)
            .headers(parts.headers)
            .query(parts.query)
            .maybe_body(parts.body)
            .build();

        self.client.execute(request).await
    }

    /// 获取存储桶全球加速配置
    ///
    /// 对应 COS API: GET Bucket accelerate
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/38868>
    ///
    /// 从未启用时 [`AccelerateConfiguration::status`] 为 `None`。
    pub async fn get_accelerate(&self) -> CosResult<CosResponse<AccelerateConfiguration>> {
        let mut url = self.client.bucket_url()?.clone();
        url.query_pairs_mut().append_key_only("accelerate");
        let request = self.client.simple_request(url, Method::GET);
        self.client.execute(request).await
    }

    /// 设置存储桶默认加密
    ///
    /// 对应 COS API: PUT Bucket encryption
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/40136>
    ///
    /// 覆盖写。成功时通常返回 HTTP 204。
    pub async fn put_encryption(
        &self,
        cfg: ServerSideEncryptionConfiguration,
    ) -> CosResult<CosResponse<()>> {
        cfg.validate()?;

        let mut url = self.client.bucket_url()?.clone();
        url.query_pairs_mut().append_key_only("encryption");

        let mut parts = RequestParts::default();
        parts.set_xml_body(&cfg)?;

        let request = CosRequest::builder()
            .url(url)
            .method(Method::PUT)
            .headers(parts.headers)
            .query(parts.query)
            .maybe_body(parts.body)
            .build();

        self.client.execute(request).await
    }

    /// 获取存储桶默认加密配置
    ///
    /// 对应 COS API: GET Bucket encryption
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/40137>
    pub async fn get_encryption(
        &self,
    ) -> CosResult<CosResponse<ServerSideEncryptionConfiguration>> {
        let mut url = self.client.bucket_url()?.clone();
        url.query_pairs_mut().append_key_only("encryption");
        let request = self.client.simple_request(url, Method::GET);
        self.client.execute(request).await
    }

    /// 删除存储桶默认加密配置
    ///
    /// 对应 COS API: DELETE Bucket encryption
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/40138>
    ///
    /// 成功时通常返回 HTTP 204。
    pub async fn delete_encryption(&self) -> CosResult<CosResponse<()>> {
        let mut url = self.client.bucket_url()?.clone();
        url.query_pairs_mut().append_key_only("encryption");
        let request = self.client.simple_request(url, Method::DELETE);
        self.client.execute(request).await
    }
}
