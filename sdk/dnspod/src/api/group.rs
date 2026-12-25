//! 域名分组相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/1427/56194>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// CreateDomainGroup 创建域名分组
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/56181>
    pub async fn create_domain_group(
        &self,
        request: crate::CreateDomainGroupRequest,
    ) -> SdkResult<SdkResponse<crate::CreateDomainGroupResponse>> {
        let req = new_sdk_request("CreateDomainGroup", request);
        self.execute(req).await
    }

    /// CreateRecordGroup 添加记录分组
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/83227>
    pub async fn create_record_group(
        &self,
        request: crate::CreateRecordGroupRequest,
    ) -> SdkResult<SdkResponse<crate::CreateRecordGroupResponse>> {
        let req = new_sdk_request("CreateRecordGroup", request);
        self.execute(req).await
    }

    /// DeleteRecordGroup 删除记录分组
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/83226>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_record_group(
        &self,
        request: crate::DeleteRecordGroupRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteRecordGroup", request);
        self.execute_no_data(req).await
    }

    /// DescribeDomainGroupList 获取域名分组列表
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/80523>
    pub async fn describe_domain_group_list(
        &self,
        request: crate::DescribeDomainGroupListRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDomainGroupListResponse>> {
        let req = new_sdk_request("DescribeDomainGroupList", request);
        self.execute(req).await
    }

    /// DescribeRecordGroupList 查询解析记录分组列表
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/83225>
    pub async fn describe_record_group_list(
        &self,
        request: crate::DescribeRecordGroupListRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeRecordGroupListResponse>> {
        let req = new_sdk_request("DescribeRecordGroupList", request);
        self.execute(req).await
    }

    /// ModifyDomainToGroup 修改域名所属分组
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/106668>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_domain_to_group(
        &self,
        request: crate::ModifyDomainToGroupRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyDomainToGroup", request);
        self.execute_no_data(req).await
    }

    /// ModifyRecordGroup 修改记录分组
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/83224>
    pub async fn modify_record_group(
        &self,
        request: crate::ModifyRecordGroupRequest,
    ) -> SdkResult<SdkResponse<crate::ModifyRecordGroupResponse>> {
        let req = new_sdk_request("ModifyRecordGroup", request);
        self.execute(req).await
    }

    /// ModifyRecordToGroup 将记录添加到分组
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/83223>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_record_to_group(
        &self,
        request: crate::ModifyRecordToGroupRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyRecordToGroup", request);
        self.execute_no_data(req).await
    }
}
