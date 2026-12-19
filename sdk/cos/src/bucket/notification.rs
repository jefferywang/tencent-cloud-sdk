//! 存储桶事件通知 API

use http::Method;

use crate::{CosRequest, CosResponse, CosResult, RequestParts, Validate, helper::md5_base64};

use super::{BucketService, NotificationConfiguration};

impl<'a> BucketService<'a> {
    /// 设置存储桶事件通知
    ///
    /// 对应 COS API: PUT Bucket notification
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/8588>
    ///
    /// 覆盖写。`cloud_functions` 为空时删除原有配置。SDK 会自动计算并设置 `Content-MD5`。
    pub async fn put_notification(
        &self,
        cfg: NotificationConfiguration,
    ) -> CosResult<CosResponse<()>> {
        cfg.validate()?;

        let mut url = self.client.bucket_url()?.clone();
        url.query_pairs_mut().append_key_only("notification");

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

    /// 获取存储桶事件通知
    ///
    /// 对应 COS API: GET Bucket notification
    ///
    /// 请求：`GET /?notification`。响应体节点与 PUT 请求体一致，见
    /// <https://cloud.tencent.com/document/product/436/8588>。
    ///
    /// 未配置时服务端通常返回 404。
    pub async fn get_notification(&self) -> CosResult<CosResponse<NotificationConfiguration>> {
        let mut url = self.client.bucket_url()?.clone();
        url.query_pairs_mut().append_key_only("notification");
        let request = self.client.simple_request(url, Method::GET);
        self.client.execute(request).await
    }

    /// 删除存储桶事件通知
    ///
    /// 官方文档没有独立的 DELETE 接口。本方法通过 PUT 空的
    /// [`NotificationConfiguration`] 删除原有配置，见
    /// <https://cloud.tencent.com/document/product/436/8588>。
    pub async fn delete_notification(&self) -> CosResult<CosResponse<()>> {
        self.put_notification(NotificationConfiguration::default())
            .await
    }
}
