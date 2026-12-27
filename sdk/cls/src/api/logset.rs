//! 日志集管理相关接口。

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// 创建日志集，返回新创建的日志集的 ID（CreateLogset）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/58626>
    pub async fn create_logset(
        &self,
        request: crate::CreateLogsetRequest,
    ) -> SdkResult<SdkResponse<crate::CreateLogsetResponse>> {
        let req = new_sdk_request("CreateLogset", request);
        self.execute(req).await
    }

    /// 删除日志集（DeleteLogset）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/58625>
    pub async fn delete_logset(
        &self,
        request: crate::DeleteLogsetRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteLogset", request);
        self.execute_no_data(req).await
    }

    /// 修改日志集信息（ModifyLogset）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/58623>
    pub async fn modify_logset(
        &self,
        request: crate::ModifyLogsetRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyLogset", request);
        self.execute_no_data(req).await
    }

    /// 获取日志集信息列表（DescribeLogsets）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/58624>
    pub async fn describe_logsets(
        &self,
        request: crate::DescribeLogsetsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeLogsetsResponse>> {
        let req = new_sdk_request("DescribeLogsets", request);
        self.execute(req).await
    }
}
