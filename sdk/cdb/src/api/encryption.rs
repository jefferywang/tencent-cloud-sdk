//! 数据安全加密相关接口。

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// 开启 SSL 连接功能（OpenSSL）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/105848>
    pub async fn open_ssl(
        &self,
        request: crate::OpenSSLRequest,
    ) -> SdkResult<SdkResponse<crate::OpenSSLResponse>> {
        let req = new_sdk_request("OpenSSL", request);
        self.execute(req).await
    }

    /// 查询 SSL 开通情况（DescribeSSLStatus）。
    ///
    /// 如果已经开通 SSL，会同步返回证书下载链接。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/105849>
    pub async fn describe_ssl_status(
        &self,
        request: crate::DescribeSSLStatusRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeSSLStatusResponse>> {
        let req = new_sdk_request("DescribeSSLStatus", request);
        self.execute(req).await
    }

    /// 关闭 SSL 连接功能（CloseSSL）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/105850>
    pub async fn close_ssl(
        &self,
        request: crate::CloseSSLRequest,
    ) -> SdkResult<SdkResponse<crate::CloseSSLResponse>> {
        let req = new_sdk_request("CloseSSL", request);
        self.execute(req).await
    }
}
