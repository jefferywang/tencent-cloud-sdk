//! 数据加工与定时 SQL 分析相关接口。

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// 创建数据加工任务（CreateDataTransform）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/72184>
    pub async fn create_data_transform(
        &self,
        request: crate::CreateDataTransformRequest,
    ) -> SdkResult<SdkResponse<crate::CreateDataTransformResponse>> {
        let req = new_sdk_request("CreateDataTransform", request);
        self.execute(req).await
    }

    /// 删除数据加工任务（DeleteDataTransform）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/72183>
    pub async fn delete_data_transform(
        &self,
        request: crate::DeleteDataTransformRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteDataTransform", request);
        self.execute_no_data(req).await
    }

    /// 修改数据加工任务（ModifyDataTransform）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/72181>
    pub async fn modify_data_transform(
        &self,
        request: crate::ModifyDataTransformRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyDataTransform", request);
        self.execute_no_data(req).await
    }

    /// 获取数据加工任务列表基本信息（DescribeDataTransformInfo）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/72182>
    pub async fn describe_data_transform_info(
        &self,
        request: crate::DescribeDataTransformInfoRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDataTransformInfoResponse>> {
        let req = new_sdk_request("DescribeDataTransformInfo", request);
        self.execute(req).await
    }

    /// 数据加工 DSL 函数的语法校验（CheckFunction）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/101381>
    pub async fn check_function(
        &self,
        request: crate::CheckFunctionRequest,
    ) -> SdkResult<SdkResponse<crate::CheckFunctionResponse>> {
        let req = new_sdk_request("CheckFunction", request);
        self.execute(req).await
    }

    /// 创建定时 SQL 分析任务（CreateScheduledSql）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/95138>
    pub async fn create_scheduled_sql(
        &self,
        request: crate::CreateScheduledSqlRequest,
    ) -> SdkResult<SdkResponse<crate::CreateScheduledSqlResponse>> {
        let req = new_sdk_request("CreateScheduledSql", request);
        self.execute(req).await
    }

    /// 删除定时 SQL 分析任务（DeleteScheduledSql）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/95520>
    pub async fn delete_scheduled_sql(
        &self,
        request: crate::DeleteScheduledSqlRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteScheduledSql", request);
        self.execute_no_data(req).await
    }

    /// 修改定时 SQL 分析任务（ModifyScheduledSql）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/95518>
    pub async fn modify_scheduled_sql(
        &self,
        request: crate::ModifyScheduledSqlRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyScheduledSql", request);
        self.execute_no_data(req).await
    }

    /// 获取定时 SQL 分析任务列表（DescribeScheduledSqlInfo）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/95519>
    pub async fn describe_scheduled_sql_info(
        &self,
        request: crate::DescribeScheduledSqlInfoRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeScheduledSqlInfoResponse>> {
        let req = new_sdk_request("DescribeScheduledSqlInfo", request);
        self.execute(req).await
    }
}
