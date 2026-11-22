//! 存储桶版本控制 / 复制 / 日志 / 加速 / 加密 API

use http::Method;

use crate::{CosRequest, CosResponse, CosResult, RequestParts, Validate, helper::md5_base64};

use super::{
    AccelerateConfiguration, BucketLoggingStatus, BucketService, ObjectLockConfiguration,
    ReplicationConfiguration, ServerSideEncryptionConfiguration, VersioningConfiguration,
};

impl<'a> BucketService<'a> {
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

    /// 开启对象锁定并/或配置默认保留周期
    ///
    /// 对应 COS API: PUT Bucket ObjectLockConfiguration
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/55290>
    ///
    /// 对象锁定开启后不可关闭。默认保留周期可选，支持后续修改；不带
    /// [`ObjectLockConfiguration::rule`] 时可关闭默认保留（不影响已开启状态）。
    pub async fn put_object_lock(
        &self,
        cfg: ObjectLockConfiguration,
    ) -> CosResult<CosResponse<()>> {
        cfg.validate()?;

        let mut url = self.client.bucket_url()?.clone();
        url.query_pairs_mut().append_key_only("object-lock");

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

    /// 获取存储桶对象锁定配置
    ///
    /// 对应 COS API: GET Bucket ObjectLockConfiguration
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/55291>
    ///
    /// 未配置默认保留周期时 [`ObjectLockConfiguration::rule`] 为 `None`。
    pub async fn get_object_lock(&self) -> CosResult<CosResponse<ObjectLockConfiguration>> {
        let mut url = self.client.bucket_url()?.clone();
        url.query_pairs_mut().append_key_only("object-lock");
        let request = self.client.simple_request(url, Method::GET);
        self.client.execute(request).await
    }
}
