//! COS、Elasticsearch、AWS S3 数据导入任务相关接口。

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// 预览 COS 导入信息（SearchCosRechargeInfo）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/97126>
    pub async fn search_cos_recharge_info(
        &self,
        request: crate::SearchCosRechargeInfoRequest,
    ) -> SdkResult<SdkResponse<crate::SearchCosRechargeInfoResponse>> {
        let req = new_sdk_request("SearchCosRechargeInfo", request);
        self.execute(req).await
    }

    /// 创建 COS 导入任务（CreateCosRecharge）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/88100>
    pub async fn create_cos_recharge(
        &self,
        request: crate::CreateCosRechargeRequest,
    ) -> SdkResult<SdkResponse<crate::CreateCosRechargeResponse>> {
        let req = new_sdk_request("CreateCosRecharge", request);
        self.execute(req).await
    }

    /// 删除 COS 导入任务（DeleteCosRecharge）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/117835>
    pub async fn delete_cos_recharge(
        &self,
        request: crate::DeleteCosRechargeRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteCosRecharge", request);
        self.execute_no_data(req).await
    }

    /// 修改 COS 导入任务（ModifyCosRecharge）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/88098>
    pub async fn modify_cos_recharge(
        &self,
        request: crate::ModifyCosRechargeRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyCosRecharge", request);
        self.execute_no_data(req).await
    }

    /// 获取 COS 导入配置（DescribeCosRecharges）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/88099>
    pub async fn describe_cos_recharges(
        &self,
        request: crate::DescribeCosRechargesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeCosRechargesResponse>> {
        let req = new_sdk_request("DescribeCosRecharges", request);
        self.execute(req).await
    }

    /// 创建 ES 导入配置（CreateEsRecharge）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/126743>
    pub async fn create_es_recharge(
        &self,
        request: crate::CreateEsRechargeRequest,
    ) -> SdkResult<SdkResponse<crate::CreateEsRechargeResponse>> {
        let req = new_sdk_request("CreateEsRecharge", request);
        self.execute(req).await
    }

    /// ES 导入预览（DescribeEsRechargePreview）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/126741>
    pub async fn describe_es_recharge_preview(
        &self,
        request: crate::DescribeEsRechargePreviewRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeEsRechargePreviewResponse>> {
        let req = new_sdk_request("DescribeEsRechargePreview", request);
        self.execute(req).await
    }

    /// 修改 ES 导入配置（ModifyEsRecharge）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/126739>
    pub async fn modify_es_recharge(
        &self,
        request: crate::ModifyEsRechargeRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyEsRecharge", request);
        self.execute_no_data(req).await
    }

    /// 删除 ES 导入配置（DeleteEsRecharge）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/126742>
    pub async fn delete_es_recharge(
        &self,
        request: crate::DeleteEsRechargeRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteEsRecharge", request);
        self.execute_no_data(req).await
    }

    /// 获取 ES 导入配置（DescribeEsRecharges）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/126740>
    pub async fn describe_es_recharges(
        &self,
        request: crate::DescribeEsRechargesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeEsRechargesResponse>> {
        let req = new_sdk_request("DescribeEsRecharges", request);
        self.execute(req).await
    }

    /// 预览 AWS S3 导入信息（SearchS3RechargeInfo）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/134212>
    pub async fn search_s3_recharge_info(
        &self,
        request: crate::SearchS3RechargeInfoRequest,
    ) -> SdkResult<SdkResponse<crate::SearchS3RechargeInfoResponse>> {
        let req = new_sdk_request("SearchS3RechargeInfo", request);
        self.execute(req).await
    }

    /// 创建 AWS S3 导入任务（CreateS3Recharge）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/134216>
    pub async fn create_s3_recharge(
        &self,
        request: crate::CreateS3RechargeRequest,
    ) -> SdkResult<SdkResponse<crate::CreateS3RechargeResponse>> {
        let req = new_sdk_request("CreateS3Recharge", request);
        self.execute(req).await
    }

    /// 修改 AWS S3 导入任务（ModifyS3Recharge）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/134213>
    pub async fn modify_s3_recharge(
        &self,
        request: crate::ModifyS3RechargeRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyS3Recharge", request);
        self.execute_no_data(req).await
    }

    /// 删除 AWS S3 导入任务（DeleteS3Recharge）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/134215>
    pub async fn delete_s3_recharge(
        &self,
        request: crate::DeleteS3RechargeRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteS3Recharge", request);
        self.execute_no_data(req).await
    }

    /// 获取 AWS S3 导入配置（DescribeS3Recharges）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/134214>
    pub async fn describe_s3_recharges(
        &self,
        request: crate::DescribeS3RechargesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeS3RechargesResponse>> {
        let req = new_sdk_request("DescribeS3Recharges", request);
        self.execute(req).await
    }
}
