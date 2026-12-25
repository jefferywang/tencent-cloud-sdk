//! CSR 相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/400/41681>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// BatchDeleteCSR 批量删除 CSR
    /// 官方文档：<https://cloud.tencent.com/document/product/400/140466>
    pub async fn batch_delete_csr(
        &self,
        request: crate::BatchDeleteCSRRequest,
    ) -> SdkResult<SdkResponse<crate::BatchDeleteCSRResponse>> {
        let req = new_sdk_request("BatchDeleteCSR", request);
        self.execute(req).await
    }

    /// CreateCSR 创建 CSR
    /// 官方文档：<https://cloud.tencent.com/document/product/400/140465>
    pub async fn create_csr(
        &self,
        request: crate::CreateCSRRequest,
    ) -> SdkResult<SdkResponse<crate::CreateCSRResponse>> {
        let req = new_sdk_request("CreateCSR", request);
        self.execute(req).await
    }

    /// DescribeCSR 查询 CSR 详情
    /// 官方文档：<https://cloud.tencent.com/document/product/400/140464>
    pub async fn describe_csr(
        &self,
        request: crate::DescribeCSRRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeCSRResponse>> {
        let req = new_sdk_request("DescribeCSR", request);
        self.execute(req).await
    }

    /// DescribeCSRSet 查询 CSR 列表
    /// 官方文档：<https://cloud.tencent.com/document/product/400/140463>
    pub async fn describe_csr_set(
        &self,
        request: crate::DescribeCSRSetRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeCSRSetResponse>> {
        let req = new_sdk_request("DescribeCSRSet", request);
        self.execute(req).await
    }

    /// ModifyCSR 修改 CSR
    /// 官方文档：<https://cloud.tencent.com/document/product/400/140462>
    pub async fn modify_csr(
        &self,
        request: crate::ModifyCSRRequest,
    ) -> SdkResult<SdkResponse<crate::ModifyCSRResponse>> {
        let req = new_sdk_request("ModifyCSR", request);
        self.execute(req).await
    }
}
