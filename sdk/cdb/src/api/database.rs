//! 数据库相关接口。

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// 在云数据库实例中创建数据库（CreateDatabase）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/94238>
    pub async fn create_database(
        &self,
        request: crate::CreateDatabaseRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("CreateDatabase", request);
        self.execute_no_data(req).await
    }

    /// 在云数据库实例中删除数据库（DeleteDatabase）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/101808>
    pub async fn delete_database(
        &self,
        request: crate::DeleteDatabaseRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteDatabase", request);
        self.execute_no_data(req).await
    }

    /// 查询云数据库实例的数据库信息（DescribeDatabases）。
    ///
    /// 仅支持主实例和灾备实例，不支持只读实例。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/17493>
    pub async fn describe_databases(
        &self,
        request: crate::DescribeDatabasesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDatabasesResponse>> {
        let req = new_sdk_request("DescribeDatabases", request);
        self.execute(req).await
    }

    /// 查询云数据库实例的指定数据库表的列信息（DescribeTableColumns）。
    ///
    /// 仅支持主实例和灾备实例。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/115380>
    pub async fn describe_table_columns(
        &self,
        request: crate::DescribeTableColumnsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeTableColumnsResponse>> {
        let req = new_sdk_request("DescribeTableColumns", request);
        self.execute(req).await
    }

    /// 查询云数据库实例的数据库表信息（DescribeTables）。
    ///
    /// 仅支持主实例和灾备实例，不支持只读实例。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/18727>
    pub async fn describe_tables(
        &self,
        request: crate::DescribeTablesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeTablesResponse>> {
        let req = new_sdk_request("DescribeTables", request);
        self.execute(req).await
    }
}
