//! 任务流相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/266/31753>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// CreateProcedureTemplate 创建任务流模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/33897>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn create_procedure_template(
        &self,
        request: crate::CreateProcedureTemplateRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("CreateProcedureTemplate", request);
        self.execute_no_data(req).await
    }

    /// DescribeProcedureTemplates 获取任务流模板列表。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/33895>
    ///
    /// 本接口支持通过请求中的 `Offset` / `Limit` 分页拉取。
    pub async fn describe_procedure_templates(
        &self,
        request: crate::DescribeProcedureTemplatesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeProcedureTemplatesResponse>> {
        let req = new_sdk_request("DescribeProcedureTemplates", request);
        self.execute(req).await
    }

    /// ResetProcedureTemplate 重设任务流模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/33894>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn reset_procedure_template(
        &self,
        request: crate::ResetProcedureTemplateRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ResetProcedureTemplate", request);
        self.execute_no_data(req).await
    }

    /// DeleteProcedureTemplate 删除任务流模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/33896>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_procedure_template(
        &self,
        request: crate::DeleteProcedureTemplateRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteProcedureTemplate", request);
        self.execute_no_data(req).await
    }
}
