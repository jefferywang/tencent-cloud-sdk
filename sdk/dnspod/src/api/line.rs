//! 线路相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/1427/56194>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// DescribeRecordLineCategoryList 按分类返回线路列表
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/104320>
    pub async fn describe_record_line_category_list(
        &self,
        request: crate::DescribeRecordLineCategoryListRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeRecordLineCategoryListResponse>> {
        let req = new_sdk_request("DescribeRecordLineCategoryList", request);
        self.execute(req).await
    }

    /// CreateDomainCustomLine 创建域名的自定义线路
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/101085>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn create_domain_custom_line(
        &self,
        request: crate::CreateDomainCustomLineRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("CreateDomainCustomLine", request);
        self.execute_no_data(req).await
    }

    /// CreateLineGroup 创建域名的线路分组
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/112219>
    pub async fn create_line_group(
        &self,
        request: crate::CreateLineGroupRequest,
    ) -> SdkResult<SdkResponse<crate::CreateLineGroupResponse>> {
        let req = new_sdk_request("CreateLineGroup", request);
        self.execute(req).await
    }

    /// CreateLineGroupCopy 复制域名的线路分组
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/112218>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn create_line_group_copy(
        &self,
        request: crate::CreateLineGroupCopyRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("CreateLineGroupCopy", request);
        self.execute_no_data(req).await
    }

    /// DeleteDomainCustomLine 删除域名的自定义线路
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/101084>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_domain_custom_line(
        &self,
        request: crate::DeleteDomainCustomLineRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteDomainCustomLine", request);
        self.execute_no_data(req).await
    }

    /// DeleteLineGroup 删除域名的线路分组
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/112217>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_line_group(
        &self,
        request: crate::DeleteLineGroupRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteLineGroup", request);
        self.execute_no_data(req).await
    }

    /// DescribeDomainCustomLineList 获取域名的自定义线路列表
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/101083>
    pub async fn describe_domain_custom_line_list(
        &self,
        request: crate::DescribeDomainCustomLineListRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDomainCustomLineListResponse>> {
        let req = new_sdk_request("DescribeDomainCustomLineList", request);
        self.execute(req).await
    }

    /// DescribeLineGroupList 获取域名的线路分组列表
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/112216>
    pub async fn describe_line_group_list(
        &self,
        request: crate::DescribeLineGroupListRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeLineGroupListResponse>> {
        let req = new_sdk_request("DescribeLineGroupList", request);
        self.execute(req).await
    }

    /// DescribeRecordLineList 获取等级允许的线路
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/56167>
    pub async fn describe_record_line_list(
        &self,
        request: crate::DescribeRecordLineListRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeRecordLineListResponse>> {
        let req = new_sdk_request("DescribeRecordLineList", request);
        self.execute(req).await
    }

    /// ModifyDomainCustomLine 修改域名的自定义线路
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/101082>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_domain_custom_line(
        &self,
        request: crate::ModifyDomainCustomLineRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyDomainCustomLine", request);
        self.execute_no_data(req).await
    }

    /// ModifyLineGroup 修改域名的线路分组
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/112215>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_line_group(
        &self,
        request: crate::ModifyLineGroupRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyLineGroup", request);
        self.execute_no_data(req).await
    }
}
