//! 解析记录相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/1427/56194>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// CreateRecord 添加记录
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/56180>
    pub async fn create_record(
        &self,
        request: crate::CreateRecordRequest,
    ) -> SdkResult<SdkResponse<crate::CreateRecordResponse>> {
        let req = new_sdk_request("CreateRecord", request);
        self.execute(req).await
    }

    /// CreateTXTRecord 添加TXT记录
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/112178>
    pub async fn create_txt_record(
        &self,
        request: crate::CreateTXTRecordRequest,
    ) -> SdkResult<SdkResponse<crate::CreateTXTRecordResponse>> {
        let req = new_sdk_request("CreateTXTRecord", request);
        self.execute(req).await
    }

    /// DeleteRecord 删除记录
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/56176>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_record(
        &self,
        request: crate::DeleteRecordRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteRecord", request);
        self.execute_no_data(req).await
    }

    /// ModifyRecord 修改记录
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/56157>
    pub async fn modify_record(
        &self,
        request: crate::ModifyRecordRequest,
    ) -> SdkResult<SdkResponse<crate::ModifyRecordResponse>> {
        let req = new_sdk_request("ModifyRecord", request);
        self.execute(req).await
    }

    /// ModifyTXTRecord 修改TXT记录
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/112177>
    pub async fn modify_txt_record(
        &self,
        request: crate::ModifyTXTRecordRequest,
    ) -> SdkResult<SdkResponse<crate::ModifyTXTRecordResponse>> {
        let req = new_sdk_request("ModifyTXTRecord", request);
        self.execute(req).await
    }

    /// DescribeRecordList 获取某个域名下的解析记录列表
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/56166>
    pub async fn describe_record_list(
        &self,
        request: crate::DescribeRecordListRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeRecordListResponse>> {
        let req = new_sdk_request("DescribeRecordList", request);
        self.execute(req).await
    }

    /// DescribeRecord 获取记录信息
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/56168>
    pub async fn describe_record(
        &self,
        request: crate::DescribeRecordRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeRecordResponse>> {
        let req = new_sdk_request("DescribeRecord", request);
        self.execute(req).await
    }

    /// DescribeRecordExistExceptDefaultNS 判断是否有除系统默认的@-NS记录之外的记录存在
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/86548>
    pub async fn describe_record_exist_except_default_ns(
        &self,
        request: crate::DescribeRecordExistExceptDefaultNSRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeRecordExistExceptDefaultNSResponse>> {
        let req = new_sdk_request("DescribeRecordExistExceptDefaultNS", request);
        self.execute(req).await
    }

    /// DescribeRecordFilterList 获取某个域名下的解析记录列表
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/95521>
    pub async fn describe_record_filter_list(
        &self,
        request: crate::DescribeRecordFilterListRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeRecordFilterListResponse>> {
        let req = new_sdk_request("DescribeRecordFilterList", request);
        self.execute(req).await
    }

    /// DescribeRecordType 获取等级允许的记录类型
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/56165>
    pub async fn describe_record_type(
        &self,
        request: crate::DescribeRecordTypeRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeRecordTypeResponse>> {
        let req = new_sdk_request("DescribeRecordType", request);
        self.execute(req).await
    }

    /// ModifyDynamicDNS 更新动态 DNS 记录
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/56158>
    pub async fn modify_dynamic_dns(
        &self,
        request: crate::ModifyDynamicDNSRequest,
    ) -> SdkResult<SdkResponse<crate::ModifyDynamicDNSResponse>> {
        let req = new_sdk_request("ModifyDynamicDNS", request);
        self.execute(req).await
    }

    /// ModifyRecordFields 修改记录可选字段
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/83364>
    pub async fn modify_record_fields(
        &self,
        request: crate::ModifyRecordFieldsRequest,
    ) -> SdkResult<SdkResponse<crate::ModifyRecordFieldsResponse>> {
        let req = new_sdk_request("ModifyRecordFields", request);
        self.execute(req).await
    }

    /// ModifyRecordRemark 设置记录备注
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/56155>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_record_remark(
        &self,
        request: crate::ModifyRecordRemarkRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyRecordRemark", request);
        self.execute_no_data(req).await
    }

    /// ModifyRecordStatus 修改解析记录的状态
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/56154>
    pub async fn modify_record_status(
        &self,
        request: crate::ModifyRecordStatusRequest,
    ) -> SdkResult<SdkResponse<crate::ModifyRecordStatusResponse>> {
        let req = new_sdk_request("ModifyRecordStatus", request);
        self.execute(req).await
    }
}
