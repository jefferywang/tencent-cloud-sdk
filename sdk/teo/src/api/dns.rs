//! DNS 记录相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/1552/80731>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// CreateDnsRecord 在创建完站点后，并且站点为 NS 模式接入时，您可以通过本接口创建 DNS 记录。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/80720>
    pub async fn create_dns_record(
        &self,
        request: crate::CreateDnsRecordRequest,
    ) -> SdkResult<SdkResponse<crate::CreateDnsRecordResponse>> {
        let req = new_sdk_request("CreateDnsRecord", request);
        self.execute(req).await
    }

    /// DeleteDnsRecords 您可以用本接口批量删除 DNS 记录。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/80718>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_dns_records(
        &self,
        request: crate::DeleteDnsRecordsRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteDnsRecords", request);
        self.execute_no_data(req).await
    }

    /// DescribeDnsRecords 您可以用过本接口查看站点下的 DNS 记录信息，包括 DNS 记录名、记录类型以及记录内容等信息，支持指定过滤条件查询对应的 DNS 记录信息。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/80716>
    pub async fn describe_dns_records(
        &self,
        request: crate::DescribeDnsRecordsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDnsRecordsResponse>> {
        let req = new_sdk_request("DescribeDnsRecords", request);
        self.execute(req).await
    }

    /// ModifyDnsRecords 您可以通过本接口批量修改 DNS 记录。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/114252>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_dns_records(
        &self,
        request: crate::ModifyDnsRecordsRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyDnsRecords", request);
        self.execute_no_data(req).await
    }

    /// ModifyDnsRecordsStatus 您可以通过本接口批量修改 DNS 记录的状态，批量对记录进行开启和停用。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/114251>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_dns_records_status(
        &self,
        request: crate::ModifyDnsRecordsStatusRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyDnsRecordsStatus", request);
        self.execute_no_data(req).await
    }
}
