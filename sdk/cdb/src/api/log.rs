//! 日志相关接口。

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// 根据检索条件查询实例错误日志详情（DescribeErrorLogData）。
    ///
    /// 只能查询一个月之内的错误日志。单条错误日志太大时可能引发接口超时，
    /// 一旦发生超时，建议缩小查询时的 `Limit` 参数值，从而降低包的大小。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/43041>
    pub async fn describe_error_log_data(
        &self,
        request: crate::DescribeErrorLogDataRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeErrorLogDataResponse>> {
        let req = new_sdk_request("DescribeErrorLogData", request);
        self.execute(req).await
    }

    /// 使用条件检索实例的慢日志（DescribeSlowLogData）。
    ///
    /// 只允许查看一个月之内的慢日志。单条慢日志太大时可能引发接口超时，
    /// 一旦发生超时，建议缩小查询时的 `Limit` 参数值，从而降低包的大小。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/43060>
    pub async fn describe_slow_log_data(
        &self,
        request: crate::DescribeSlowLogDataRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeSlowLogDataResponse>> {
        let req = new_sdk_request("DescribeSlowLogData", request);
        self.execute(req).await
    }

    /// 查询实例慢日志、错误日志投递 CLS 的配置（DescribeDBInstanceLogToCLS）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/100576>
    pub async fn describe_db_instance_log_to_cls(
        &self,
        request: crate::DescribeDBInstanceLogToCLSRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDBInstanceLogToCLSResponse>> {
        let req = new_sdk_request("DescribeDBInstanceLogToCLS", request);
        self.execute(req).await
    }

    /// 开启/关闭 CDB 慢日志、错误日志投递 CLS（ModifyDBInstanceLogToCLS）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/100575>
    pub async fn modify_db_instance_log_to_cls(
        &self,
        request: crate::ModifyDBInstanceLogToCLSRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyDBInstanceLogToCLS", request);
        self.execute_no_data(req).await
    }
}
