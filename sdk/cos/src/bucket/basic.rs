//! 存储桶基础 API（创建 / 删除 / Head / 列举）

use http::Method;

use crate::{CosError, CosResponse, CosResult};

use super::{
    BucketGetObjectVersionsOptions, BucketGetObjectVersionsResult, BucketGetObjectsOptions,
    BucketHeadResult, BucketLocationResult, BucketPutOptions, BucketService, ListBucketResult,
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
}
