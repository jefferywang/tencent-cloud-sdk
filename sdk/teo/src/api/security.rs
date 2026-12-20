//! 安全配置相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/1552/80731>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// BindSecurityTemplateToEntity 操作安全策略模板，支持将域名绑定或换绑到指定的策略模板，或者从指定的策略模板解绑。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/100814>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn bind_security_template_to_entity(
        &self,
        request: crate::BindSecurityTemplateToEntityRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("BindSecurityTemplateToEntity", request);
        self.execute_no_data(req).await
    }

    /// CreateCustomGroup 创建自定义组。自定义组用于集中管理一组可复用的匹配条目，例如可以将多个 JA3/JA4 TLS 指纹保存为一个 TLS
    /// 指纹组，并在安全规则中直接引用该组，从而避免在多条规则中重复维护相同的指纹列表。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/141285>
    pub async fn create_custom_group(
        &self,
        request: crate::CreateCustomGroupRequest,
    ) -> SdkResult<SdkResponse<crate::CreateCustomGroupResponse>> {
        let req = new_sdk_request("CreateCustomGroup", request);
        self.execute(req).await
    }

    /// CreateSecurityClientAttester 创建客户端认证选项。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/122112>
    pub async fn create_security_client_attester(
        &self,
        request: crate::CreateSecurityClientAttesterRequest,
    ) -> SdkResult<SdkResponse<crate::CreateSecurityClientAttesterResponse>> {
        let req = new_sdk_request("CreateSecurityClientAttester", request);
        self.execute(req).await
    }

    /// CreateSecurityIPGroup 创建安全 IP 组
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/90651>
    pub async fn create_security_ip_group(
        &self,
        request: crate::CreateSecurityIPGroupRequest,
    ) -> SdkResult<SdkResponse<crate::CreateSecurityIPGroupResponse>> {
        let req = new_sdk_request("CreateSecurityIPGroup", request);
        self.execute(req).await
    }

    /// CreateSecurityJSInjectionRule 创建 JavaScript 注入规则。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/122111>
    pub async fn create_security_js_injection_rule(
        &self,
        request: crate::CreateSecurityJSInjectionRuleRequest,
    ) -> SdkResult<SdkResponse<crate::CreateSecurityJSInjectionRuleResponse>> {
        let req = new_sdk_request("CreateSecurityJSInjectionRule", request);
        self.execute(req).await
    }

    /// CreateWebSecurityTemplate 创建安全策略配置模板
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/121063>
    pub async fn create_web_security_template(
        &self,
        request: crate::CreateWebSecurityTemplateRequest,
    ) -> SdkResult<SdkResponse<crate::CreateWebSecurityTemplateResponse>> {
        let req = new_sdk_request("CreateWebSecurityTemplate", request);
        self.execute(req).await
    }

    /// DeleteCustomGroup 删除指定自定义组。若该组已被规则引用，则不允许删除，请先解除引用关系。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/141284>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_custom_group(
        &self,
        request: crate::DeleteCustomGroupRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteCustomGroup", request);
        self.execute_no_data(req).await
    }

    /// DeleteSecurityClientAttester 删除客户端认证选项。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/122110>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_security_client_attester(
        &self,
        request: crate::DeleteSecurityClientAttesterRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteSecurityClientAttester", request);
        self.execute_no_data(req).await
    }

    /// DeleteSecurityIPGroup 删除指定 IP 组，如果有规则引用了 IP 组情况，则不允许删除。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/90650>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_security_ip_group(
        &self,
        request: crate::DeleteSecurityIPGroupRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteSecurityIPGroup", request);
        self.execute_no_data(req).await
    }

    /// DeleteSecurityJSInjectionRule 删除 JavaScript 注入规则。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/122109>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_security_js_injection_rule(
        &self,
        request: crate::DeleteSecurityJSInjectionRuleRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteSecurityJSInjectionRule", request);
        self.execute_no_data(req).await
    }

    /// DeleteWebSecurityTemplate 删除安全策略配置模板
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/121064>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_web_security_template(
        &self,
        request: crate::DeleteWebSecurityTemplateRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteWebSecurityTemplate", request);
        self.execute_no_data(req).await
    }

    /// DescribeCustomGroup 查询单个自定义组的详细信息，包含组内全量条目（通过 Limit/Offset 分页返回）。DescribeCustomGroups
    /// 列表接口每组最多返回前 500 个条目，如需获取全量条目，请使用本接口。GroupId 可通过 CreateCustomGroup 创建时返回或 DescribeCustomGroups
    /// 查询获取。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/141283>
    pub async fn describe_custom_group(
        &self,
        request: crate::DescribeCustomGroupRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeCustomGroupResponse>> {
        let req = new_sdk_request("DescribeCustomGroup", request);
        self.execute(req).await
    }

    /// DescribeCustomGroupReferences 获取使用自定义组的安全策略配置。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/141282>
    pub async fn describe_custom_group_references(
        &self,
        request: crate::DescribeCustomGroupReferencesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeCustomGroupReferencesResponse>> {
        let req = new_sdk_request("DescribeCustomGroupReferences", request);
        self.execute(req).await
    }

    /// DescribeCustomGroups 查询指定站点下的自定义组列表。本接口只返回每个自定义组前 500 个条目，如需查询组内完整条目请使用
    /// DescribeSecurityCustomGroup 接口查询。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/141281>
    pub async fn describe_custom_groups(
        &self,
        request: crate::DescribeCustomGroupsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeCustomGroupsResponse>> {
        let req = new_sdk_request("DescribeCustomGroups", request);
        self.execute(req).await
    }

    /// DescribeDDoSProtection 获取站点的独立 DDoS 防护信息。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/121631>
    pub async fn describe_ddos_protection(
        &self,
        request: crate::DescribeDDoSProtectionRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDDoSProtectionResponse>> {
        let req = new_sdk_request("DescribeDDoSProtection", request);
        self.execute(req).await
    }

    /// DescribeIPGroupReferences 获取使用 IP 分组的策略配置。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/135282>
    pub async fn describe_ip_group_references(
        &self,
        request: crate::DescribeIPGroupReferencesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeIPGroupReferencesResponse>> {
        let req = new_sdk_request("DescribeIPGroupReferences", request);
        self.execute(req).await
    }

    /// DescribeSecurityClientAttester 查询客户端认证选项配置。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/122108>
    pub async fn describe_security_client_attester(
        &self,
        request: crate::DescribeSecurityClientAttesterRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeSecurityClientAttesterResponse>> {
        let req = new_sdk_request("DescribeSecurityClientAttester", request);
        self.execute(req).await
    }

    /// DescribeSecurityIPGroup 查询安全 IP 组的配置信息，包括安全 IP 组的 ID、名称和内容。本接口的查询结果中，每个 IP 组最多只返回 2000 个 IP /
    /// 网段。如果存在超过 2000 个 IP / 网段的超大 IP 组，请调用 DescribeSecurityIPGroupContent 进行分页查询。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/105866>
    pub async fn describe_security_ip_group(
        &self,
        request: crate::DescribeSecurityIPGroupRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeSecurityIPGroupResponse>> {
        let req = new_sdk_request("DescribeSecurityIPGroup", request);
        self.execute(req).await
    }

    /// DescribeSecurityIPGroupContent 该接口用于分页查询指定 IP 组中的 IP 地址列表。当 IP 组中的 IP 地址数量超过 2000
    /// 个时，可以使用此接口进行分页查询，以获取完整的 IP 地址列表。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/122107>
    pub async fn describe_security_ip_group_content(
        &self,
        request: crate::DescribeSecurityIPGroupContentRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeSecurityIPGroupContentResponse>> {
        let req = new_sdk_request("DescribeSecurityIPGroupContent", request);
        self.execute(req).await
    }

    /// DescribeSecurityIPGroupInfo 接口已废弃，将于 2024 年 6 月 30 日停止服务。请使用 [查询安全 IP 组 ](https://cloud.tencent.com/document/product/1552/105866) 接口。 查询 IP 组的配置信息，包括 IP 组名称、 IP
    /// 组内容、 IP 组归属站点。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/104305>
    #[deprecated(note = "接口已废弃，请改用 describe_security_ip_group")]
    pub async fn describe_security_ip_group_info(
        &self,
        request: crate::DescribeSecurityIPGroupInfoRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeSecurityIPGroupInfoResponse>> {
        let req = new_sdk_request("DescribeSecurityIPGroupInfo", request);
        self.execute(req).await
    }

    /// DescribeSecurityJSInjectionRule 查询 JavaScript 注入规则。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/122106>
    pub async fn describe_security_js_injection_rule(
        &self,
        request: crate::DescribeSecurityJSInjectionRuleRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeSecurityJSInjectionRuleResponse>> {
        let req = new_sdk_request("DescribeSecurityJSInjectionRule", request);
        self.execute(req).await
    }

    /// DescribeSecurityPolicy 查询安全防护配置详情。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/80677>
    pub async fn describe_security_policy(
        &self,
        request: crate::DescribeSecurityPolicyRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeSecurityPolicyResponse>> {
        let req = new_sdk_request("DescribeSecurityPolicy", request);
        self.execute(req).await
    }

    /// DescribeSecurityTemplateBindings 查询指定策略模板的绑定关系列表。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/100811>
    pub async fn describe_security_template_bindings(
        &self,
        request: crate::DescribeSecurityTemplateBindingsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeSecurityTemplateBindingsResponse>> {
        let req = new_sdk_request("DescribeSecurityTemplateBindings", request);
        self.execute(req).await
    }

    /// DescribeWebSecurityTemplate 查询安全策略配置模板详情
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/121062>
    pub async fn describe_web_security_template(
        &self,
        request: crate::DescribeWebSecurityTemplateRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeWebSecurityTemplateResponse>> {
        let req = new_sdk_request("DescribeWebSecurityTemplate", request);
        self.execute(req).await
    }

    /// DescribeWebSecurityTemplates 查询安全策略配置模板列表
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/121061>
    pub async fn describe_web_security_templates(
        &self,
        request: crate::DescribeWebSecurityTemplatesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeWebSecurityTemplatesResponse>> {
        let req = new_sdk_request("DescribeWebSecurityTemplates", request);
        self.execute(req).await
    }

    /// ModifyCustomGroup 修改自定义组内容。GroupType 创建后不可修改，修改组内条目时，可通过 GroupItemOperation 指定替换、追加或移除操作。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/141280>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_custom_group(
        &self,
        request: crate::ModifyCustomGroupRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyCustomGroup", request);
        self.execute_no_data(req).await
    }

    /// ModifyDDoSProtection 修改站点的独立 DDoS 防护。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/121630>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_ddos_protection(
        &self,
        request: crate::ModifyDDoSProtectionRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyDDoSProtection", request);
        self.execute_no_data(req).await
    }

    /// ModifySecurityClientAttester 修改客户端认证选项。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/122105>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_security_client_attester(
        &self,
        request: crate::ModifySecurityClientAttesterRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifySecurityClientAttester", request);
        self.execute_no_data(req).await
    }

    /// ModifySecurityIPGroup 修改安全 IP 组。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/90649>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_security_ip_group(
        &self,
        request: crate::ModifySecurityIPGroupRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifySecurityIPGroup", request);
        self.execute_no_data(req).await
    }

    /// ModifySecurityJSInjectionRule 修改 JavaScript 注入规则。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/122104>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_security_js_injection_rule(
        &self,
        request: crate::ModifySecurityJSInjectionRuleRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifySecurityJSInjectionRule", request);
        self.execute_no_data(req).await
    }

    /// ModifySecurityPolicy 修改Web&Bot安全配置。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/80669>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_security_policy(
        &self,
        request: crate::ModifySecurityPolicyRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifySecurityPolicy", request);
        self.execute_no_data(req).await
    }

    /// ModifyWebSecurityTemplate 修改安全策略配置模板
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/121060>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_web_security_template(
        &self,
        request: crate::ModifyWebSecurityTemplateRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyWebSecurityTemplate", request);
        self.execute_no_data(req).await
    }
}
