//! 存储桶生命周期 / 智能分层 / 清单 API

use http::Method;

use crate::{
    CosError, CosRequest, CosResponse, CosResult, RequestParts, Validate, ensure_non_empty_str,
    helper::md5_base64,
};

use super::validate::ensure_inventory_id;
use super::{
    BucketService, IntelligentTieringConfiguration, InventoryConfiguration, LifecycleConfiguration,
    ListBucketIntelligentTieringConfigurations, ListInventoryConfigurationResult,
    ListInventoryOptions, PostInventoryResult,
};

impl<'a> BucketService<'a> {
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
}
