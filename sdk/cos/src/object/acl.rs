//! 对象 ACL / Tagging API

use http::Method;

use crate::{CosRequest, CosResponse, CosResult, RequestParts, Validate, helper::md5_base64};

use super::{AccessControlPolicy, ObjectPutAclOptions, ObjectService, Tagging};

impl<'a> ObjectService<'a> {
    /// 获取对象 ACL
    ///
    /// 对应 COS API: GET Object acl
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/7744>
    pub async fn get_acl(
        &self,
        key: impl Into<String>,
    ) -> CosResult<CosResponse<AccessControlPolicy>> {
        let mut url = self.client.make_bucket_url(&key.into())?;
        url.query_pairs_mut().append_key_only("acl");
        let request = self.client.simple_request(url, Method::GET);
        self.client.execute(request).await
    }

    /// 设置对象 ACL
    ///
    /// 对应 COS API: PUT Object acl
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/7748>
    ///
    /// 通过请求头或 XML 请求体设置 ACL，二者只能选其一。使用请求体时 SDK 会自动计算
    /// `Content-MD5`。这是覆盖操作，新 ACL 会替换原有 ACL。
    pub async fn put_acl(
        &self,
        key: impl Into<String>,
        opt: ObjectPutAclOptions,
    ) -> CosResult<CosResponse<()>> {
        opt.validate()?;
        let has_policy = opt.access_control_policy.is_some();

        let mut url = self.client.make_bucket_url(&key.into())?;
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

    /// 设置对象标签
    ///
    /// 对应 COS API: PUT Object tagging
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/42997>
    ///
    /// 为已存在对象设置标签（最多 10 个）。若对象已有标签，本接口会**覆盖**全部标签。
    /// SDK 会自动计算并设置 `Content-MD5`。启用版本控制时可通过 `version_id` 指定版本。
    pub async fn put_tagging(
        &self,
        key: impl Into<String>,
        tagging: Tagging,
        version_id: Option<String>,
    ) -> CosResult<CosResponse<()>> {
        tagging.validate(10)?;

        let mut url = self.client.make_bucket_url(&key.into())?;
        url.query_pairs_mut().append_key_only("tagging");
        if let Some(version_id) = version_id {
            url.query_pairs_mut().append_pair("versionId", &version_id);
        }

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

    /// 获取对象标签
    ///
    /// 对应 COS API: GET Object tagging
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/42998>
    ///
    /// 启用版本控制时可通过 `version_id` 查询指定版本的标签。
    pub async fn get_tagging(
        &self,
        key: impl Into<String>,
        version_id: Option<String>,
    ) -> CosResult<CosResponse<Tagging>> {
        let mut url = self.client.make_bucket_url(&key.into())?;
        url.query_pairs_mut().append_key_only("tagging");
        if let Some(version_id) = version_id {
            url.query_pairs_mut().append_pair("versionId", &version_id);
        }
        let request = self.client.simple_request(url, Method::GET);
        self.client.execute(request).await
    }

    /// 删除对象标签
    ///
    /// 对应 COS API: DELETE Object tagging
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/42999>
    ///
    /// 删除指定对象下的全部标签。成功时通常返回 HTTP 204。
    /// 启用版本控制时可通过 `version_id` 删除指定版本的标签。
    pub async fn delete_tagging(
        &self,
        key: impl Into<String>,
        version_id: Option<String>,
    ) -> CosResult<CosResponse<()>> {
        let mut url = self.client.make_bucket_url(&key.into())?;
        url.query_pairs_mut().append_key_only("tagging");
        if let Some(version_id) = version_id {
            url.query_pairs_mut().append_pair("versionId", &version_id);
        }
        let request = self.client.simple_request(url, Method::DELETE);
        self.client.execute(request).await
    }
}
