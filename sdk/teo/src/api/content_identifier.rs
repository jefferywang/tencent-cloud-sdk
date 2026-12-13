//! 内容标识符相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/1552/80731>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// CreateContentIdentifier
    /// 创建内容标识符，可以设置描述、标签等信息，同时需要绑定企业版套餐用于统计计费数据；一个内容标识符只能绑定一个计费套餐，一个计费套餐可以绑定多个内容标识符。该功能仅限白名单开放。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/114249>
    pub async fn create_content_identifier(
        &self,
        request: crate::CreateContentIdentifierRequest,
    ) -> SdkResult<SdkResponse<crate::CreateContentIdentifierResponse>> {
        let req = new_sdk_request("CreateContentIdentifier", request);
        self.execute(req).await
    }

    /// DeleteContentIdentifier 删除指定的内容标识符。该功能仅白名单开放。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/114248>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_content_identifier(
        &self,
        request: crate::DeleteContentIdentifierRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteContentIdentifier", request);
        self.execute_no_data(req).await
    }

    /// DescribeContentIdentifiers 批量查询内容标识符，可以根据 ID、描述、状态或者标签过滤。按照状态查询被删除的内容标识符仅保留三个月。该功能仅白名单开放。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/114247>
    pub async fn describe_content_identifiers(
        &self,
        request: crate::DescribeContentIdentifiersRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeContentIdentifiersResponse>> {
        let req = new_sdk_request("DescribeContentIdentifiers", request);
        self.execute(req).await
    }

    /// ModifyContentIdentifier 修改内容标识符，仅支持修改描述。该功能仅白名单开放。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/114246>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_content_identifier(
        &self,
        request: crate::ModifyContentIdentifierRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyContentIdentifier", request);
        self.execute_no_data(req).await
    }
}
