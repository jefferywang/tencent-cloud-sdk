//! 存储桶基础 API（创建 / 删除 / Head / 列举 / Rapid Session）

use http::Method;

use crate::{CosError, CosRequest, CosResponse, CosResult, RequestParts, Validate};

use super::{
    BucketGetObjectVersionsOptions, BucketGetObjectVersionsResult, BucketGetObjectsOptions,
    BucketHeadResult, BucketLocationResult, BucketPutOptions, BucketPutRapidOptions, BucketService,
    CreateSessionOptions, CreateSessionResult, ListBucketResult,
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
    ///
    /// Rapid 桶请使用 [`put_rapid`](Self::put_rapid)。
    pub async fn put(&self, opt: Option<BucketPutOptions>) -> CosResult<CosResponse<()>> {
        let url = self.client.bucket_url()?.clone();
        let request = self.client.build_request(url, Method::PUT, opt.as_ref())?;
        self.client.execute(request).await
    }

    /// 创建 Rapid Bucket（高性能桶）
    ///
    /// 对应 COS API: PUT Bucket（Rapid）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/139740>
    ///
    /// 请求实际连接 [`service_url`](crate::CosClient)（`service.cosrapid.{region}`），
    /// 同时将 `Host` 设为当前 `bucket_url`（`{bucket}.cosrapid.{region}`）。
    /// 客户端须已通过 [`BaseUrl::from_rapid_bucket_info`](crate::BaseUrl::from_rapid_bucket_info)
    /// 或 [`CosClient::set_rapid_bucket_url`](crate::CosClient::set_rapid_bucket_url) 配置。
    pub async fn put_rapid(&self, opt: BucketPutRapidOptions) -> CosResult<CosResponse<()>> {
        opt.validate()?;

        let service_url = self.client.service_url().clone();
        let bucket_url = self.client.bucket_url()?;
        let host = bucket_url
            .host_str()
            .ok_or_else(|| CosError::InvalidConfig("rapid bucket_url missing host".into()))?;
        let host = match bucket_url.port() {
            Some(port) => format!("{host}:{port}"),
            None => host.to_string(),
        };

        let mut parts = RequestParts::from_options(Some(&opt))?;
        parts.insert_header("host", &host)?;

        let request = CosRequest::builder()
            .url(service_url)
            .method(Method::PUT)
            .headers(parts.headers)
            .query(parts.query)
            .maybe_body(parts.body)
            .build();

        self.client.execute(request).await
    }

    /// 列出存储桶中的对象
    ///
    /// 对应 COS API: GET Bucket (List Objects)
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/7734>
    ///
    /// Rapid 列举请使用 [`BucketGetObjectsOptions::for_rapid`]，见
    /// <https://cloud.tencent.com/document/product/436/139748>。
    ///
    /// # Arguments
    /// * `opt` - 可选的查询参数（前缀过滤、分页等）
    ///
    /// # encoding-type
    ///
    /// 指定 `encoding_type = "url"` 时，服务端会对对象键等字段做 URL 编码。
    /// SDK 在响应 `EncodingType` 为 `url` 时自动解码
    /// `Contents.Key`、`Prefix`、`Marker`、`NextMarker`、`Delimiter`、`CommonPrefixes.Prefix`。
    /// 翻页时将解码后的 `next_marker` 作为下一页的 `marker` 传入。
    pub async fn get_object_list(
        &self,
        opt: Option<BucketGetObjectsOptions>,
    ) -> CosResult<CosResponse<ListBucketResult>> {
        let url = self.client.bucket_url()?.clone();
        let request = self.client.build_request(url, Method::GET, opt.as_ref())?;
        let mut resp: CosResponse<ListBucketResult> = self.client.execute(request).await?;
        resp.data.decode_url_encoding()?;
        Ok(resp)
    }

    /// 检查存储桶是否存在及是否有权限访问
    ///
    /// 对应 COS API: HEAD Bucket
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/7735>
    ///
    /// Rapid 文档：<https://cloud.tencent.com/document/product/436/139752>
    /// （Rapid 响应头含 `x-cos-bucket-status` / `vpc-id` / `zone` 等，见 [`BucketHeadResult`]）
    ///
    /// 返回:
    /// - 200: 存在且有权限，`data` 中包含地域与 AZ 类型（或 Rapid 状态字段）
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

    /// 获取存储桶所在地域
    ///
    /// 对应 COS API: GET Bucket location
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/8275>
    ///
    /// 仅存储桶所有者有权限。成功时 [`BucketLocationResult::location`] 为地域标识
    ///（如 `ap-beijing`）。
    pub async fn get_location(&self) -> CosResult<CosResponse<BucketLocationResult>> {
        let mut url = self.client.bucket_url()?.clone();
        url.query_pairs_mut().append_key_only("location");
        let request = self.client.simple_request(url, Method::GET);
        self.client.execute(request).await
    }

    /// 删除存储桶
    ///
    /// 对应 COS API: DELETE Bucket
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/7732>
    ///
    /// Rapid：<https://cloud.tencent.com/document/product/436/139746>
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
    /// 指定 `encoding_type = "url"` 时，服务端会对对象键等字段做 URL 编码。
    /// SDK 在响应 `EncodingType` 为 `url` 时自动解码
    /// `Version.Key`、`DeleteMarker.Key`、`Prefix`、`KeyMarker`、`NextKeyMarker`、`Delimiter`、
    /// `CommonPrefixes.Prefix`。翻页时将解码后的 `next_key_marker` 与
    /// `next_version_id_marker` 传回。
    pub async fn get_object_versions(
        &self,
        opt: Option<BucketGetObjectVersionsOptions>,
    ) -> CosResult<CosResponse<BucketGetObjectVersionsResult>> {
        let mut url = self.client.bucket_url()?.clone();
        url.query_pairs_mut().append_key_only("versions");
        let request = self.client.build_request(url, Method::GET, opt.as_ref())?;
        let mut resp: CosResponse<BucketGetObjectVersionsResult> =
            self.client.execute(request).await?;
        resp.data.decode_url_encoding()?;
        Ok(resp)
    }

    /// 为 Rapid Bucket 创建访问会话，返回临时凭证
    ///
    /// 对应 COS API: CreateSession
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/139738>
    ///
    /// # Arguments
    /// * `opt` - 可选会话模式（`ReadOnly` / `ReadWrite`）；不传则由服务端回退
    pub async fn create_session(
        &self,
        opt: Option<CreateSessionOptions>,
    ) -> CosResult<CosResponse<CreateSessionResult>> {
        let mut url = self.client.bucket_url()?.clone();
        url.query_pairs_mut().append_key_only("session");
        let request = self.client.build_request(url, Method::GET, opt.as_ref())?;
        self.client.execute(request).await
    }
}
