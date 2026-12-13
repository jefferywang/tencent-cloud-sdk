//! 云联网相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/1207/47579>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// AttachCcn 本接口 (AttachCcn) 用于建立与云联网的关联。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/58798>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn attach_ccn(&self, request: crate::AttachCcnRequest) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("AttachCcn", request);
        self.execute_no_data(req).await
    }

    /// DescribeCcnAttachedInstances 本接口 (DescribeCcnAttachedInstances) 用于查询云联网关联的实例信息。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/58797>
    pub async fn describe_ccn_attached_instances(
        &self,
        request: crate::DescribeCcnAttachedInstancesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeCcnAttachedInstancesResponse>> {
        let req = new_sdk_request("DescribeCcnAttachedInstances", request);
        self.execute(req).await
    }

    /// DetachCcn 本接口 (DetachCcn) 用于解除与云联网的关联。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/58796>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn detach_ccn(&self, request: crate::DetachCcnRequest) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DetachCcn", request);
        self.execute_no_data(req).await
    }

    /// ResetAttachCcn 本接口 (ResetAttachCcn) 用于关联云联网实例申请过期时，重新申请关联操作。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/58795>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn reset_attach_ccn(
        &self,
        request: crate::ResetAttachCcnRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ResetAttachCcn", request);
        self.execute_no_data(req).await
    }
}
