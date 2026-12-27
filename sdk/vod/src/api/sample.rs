//! AI 样本管理相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/266/31753>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// CreatePersonSample 创建素材样本。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/34800>
    pub async fn create_person_sample(
        &self,
        request: crate::CreatePersonSampleRequest,
    ) -> SdkResult<SdkResponse<crate::CreatePersonSampleResponse>> {
        let req = new_sdk_request("CreatePersonSample", request);
        self.execute(req).await
    }

    /// CreateWordSamples 创建关键词样本。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/34799>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn create_word_samples(
        &self,
        request: crate::CreateWordSamplesRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("CreateWordSamples", request);
        self.execute_no_data(req).await
    }

    /// DeletePersonSample 删除素材样本。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/34798>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_person_sample(
        &self,
        request: crate::DeletePersonSampleRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeletePersonSample", request);
        self.execute_no_data(req).await
    }

    /// DeleteWordSamples 删除关键词样本。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/34797>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_word_samples(
        &self,
        request: crate::DeleteWordSamplesRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteWordSamples", request);
        self.execute_no_data(req).await
    }

    /// DescribePersonSamples 获取素材样本列表。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/34796>
    pub async fn describe_person_samples(
        &self,
        request: crate::DescribePersonSamplesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribePersonSamplesResponse>> {
        let req = new_sdk_request("DescribePersonSamples", request);
        self.execute(req).await
    }

    /// DescribeWordSamples 获取关键词样本列表。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/34795>
    pub async fn describe_word_samples(
        &self,
        request: crate::DescribeWordSamplesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeWordSamplesResponse>> {
        let req = new_sdk_request("DescribeWordSamples", request);
        self.execute(req).await
    }

    /// ModifyPersonSample 修改素材样本。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/34794>
    pub async fn modify_person_sample(
        &self,
        request: crate::ModifyPersonSampleRequest,
    ) -> SdkResult<SdkResponse<crate::ModifyPersonSampleResponse>> {
        let req = new_sdk_request("ModifyPersonSample", request);
        self.execute(req).await
    }

    /// ModifyWordSample 修改关键词样本。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/34793>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_word_sample(
        &self,
        request: crate::ModifyWordSampleRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyWordSample", request);
        self.execute_no_data(req).await
    }
}
