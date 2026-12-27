//! 参数相关接口。

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// 创建参数模板（CreateParamTemplate）。
    ///
    /// 参数模板为公共组件，配置完成后全地域生效。接口调用配置地域可选择广州、新加坡。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/32663>
    pub async fn create_param_template(
        &self,
        request: crate::CreateParamTemplateRequest,
    ) -> SdkResult<SdkResponse<crate::CreateParamTemplateResponse>> {
        let req = new_sdk_request("CreateParamTemplate", request);
        self.execute(req).await
    }

    /// 删除参数模板（DeleteParamTemplate）。
    ///
    /// 参数模板为公共组件，配置完成后全地域生效。接口调用配置地域可选择广州、新加坡。
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/32824>
    pub async fn delete_param_template(
        &self,
        request: crate::DeleteParamTemplateRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteParamTemplate", request);
        self.execute_no_data(req).await
    }

    /// 查询实例参数修改历史（DescribeInstanceParamRecords）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/32661>
    pub async fn describe_instance_param_records(
        &self,
        request: crate::DescribeInstanceParamRecordsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeInstanceParamRecordsResponse>> {
        let req = new_sdk_request("DescribeInstanceParamRecords", request);
        self.execute(req).await
    }

    /// 查询实例的参数列表（DescribeInstanceParams）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/20411>
    pub async fn describe_instance_params(
        &self,
        request: crate::DescribeInstanceParamsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeInstanceParamsResponse>> {
        let req = new_sdk_request("DescribeInstanceParams", request);
        self.execute(req).await
    }

    /// 查询实例的密码复杂度参数列表（DescribeInstancePasswordComplexity）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/124417>
    pub async fn describe_instance_password_complexity(
        &self,
        request: crate::DescribeInstancePasswordComplexityRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeInstancePasswordComplexityResponse>> {
        let req = new_sdk_request("DescribeInstancePasswordComplexity", request);
        self.execute(req).await
    }

    /// 修改实例销毁保护状态（ModifyInstanceDestroyProtect）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/135817>
    pub async fn modify_instance_destroy_protect(
        &self,
        request: crate::ModifyInstanceDestroyProtectRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyInstanceDestroyProtect", request);
        self.execute_no_data(req).await
    }

    /// 查询参数模板详情（DescribeParamTemplateInfo）。
    ///
    /// 参数模板为公共组件，配置完成后全地域生效。接口调用配置地域可选择广州、新加坡。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/32660>
    pub async fn describe_param_template_info(
        &self,
        request: crate::DescribeParamTemplateInfoRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeParamTemplateInfoResponse>> {
        let req = new_sdk_request("DescribeParamTemplateInfo", request);
        self.execute(req).await
    }

    /// 查询参数模板列表（DescribeParamTemplates）。
    ///
    /// 参数模板为公共组件，配置完成后全地域生效。接口调用配置地域可选择广州、新加坡。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/32659>
    pub async fn describe_param_templates(
        &self,
        request: crate::DescribeParamTemplatesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeParamTemplatesResponse>> {
        let req = new_sdk_request("DescribeParamTemplates", request);
        self.execute(req).await
    }

    /// 修改云数据库实例的参数（ModifyInstanceParam）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/15860>
    pub async fn modify_instance_param(
        &self,
        request: crate::ModifyInstanceParamRequest,
    ) -> SdkResult<SdkResponse<crate::ModifyInstanceParamResponse>> {
        let req = new_sdk_request("ModifyInstanceParam", request);
        self.execute(req).await
    }

    /// 修改云数据库实例的密码复杂度（ModifyInstancePasswordComplexity）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/78162>
    pub async fn modify_instance_password_complexity(
        &self,
        request: crate::ModifyInstancePasswordComplexityRequest,
    ) -> SdkResult<SdkResponse<crate::ModifyInstancePasswordComplexityResponse>> {
        let req = new_sdk_request("ModifyInstancePasswordComplexity", request);
        self.execute(req).await
    }

    /// 修改参数模板（ModifyParamTemplate）。
    ///
    /// 参数模板为公共组件，配置完成后全地域生效。接口调用配置地域可选择广州、新加坡。
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/32658>
    pub async fn modify_param_template(
        &self,
        request: crate::ModifyParamTemplateRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyParamTemplate", request);
        self.execute_no_data(req).await
    }

    /// 查询默认的可设置参数列表（DescribeDefaultParams）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/32662>
    pub async fn describe_default_params(
        &self,
        request: crate::DescribeDefaultParamsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDefaultParamsResponse>> {
        let req = new_sdk_request("DescribeDefaultParams", request);
        self.execute(req).await
    }
}
