//! 数据库审计相关接口。

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// CDB 实例开通审计服务（OpenAuditService）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/76408>
    pub async fn open_audit_service(
        &self,
        request: crate::OpenAuditServiceRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("OpenAuditService", request);
        self.execute_no_data(req).await
    }

    /// 实例关闭审计服务（CloseAuditService）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/101816>
    pub async fn close_audit_service(
        &self,
        request: crate::CloseAuditServiceRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("CloseAuditService", request);
        self.execute_no_data(req).await
    }

    /// 查询云数据库审计策略的服务配置，包括审计日志保存时长等（DescribeAuditConfig）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/45455>
    pub async fn describe_audit_config(
        &self,
        request: crate::DescribeAuditConfigRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeAuditConfigResponse>> {
        let req = new_sdk_request("DescribeAuditConfig", request);
        self.execute(req).await
    }

    /// 创建审计规则模板（CreateAuditRuleTemplate）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/101815>
    pub async fn create_audit_rule_template(
        &self,
        request: crate::CreateAuditRuleTemplateRequest,
    ) -> SdkResult<SdkResponse<crate::CreateAuditRuleTemplateResponse>> {
        let req = new_sdk_request("CreateAuditRuleTemplate", request);
        self.execute(req).await
    }

    /// 删除审计规则模板（DeleteAuditRuleTemplates）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/101814>
    pub async fn delete_audit_rule_templates(
        &self,
        request: crate::DeleteAuditRuleTemplatesRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteAuditRuleTemplates", request);
        self.execute_no_data(req).await
    }

    /// 查询审计规则模板信息（DescribeAuditRuleTemplates）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/101811>
    pub async fn describe_audit_rule_templates(
        &self,
        request: crate::DescribeAuditRuleTemplatesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeAuditRuleTemplatesResponse>> {
        let req = new_sdk_request("DescribeAuditRuleTemplates", request);
        self.execute(req).await
    }

    /// 修改审计规则模板（ModifyAuditRuleTemplates）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/101810>
    pub async fn modify_audit_rule_templates(
        &self,
        request: crate::ModifyAuditRuleTemplatesRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyAuditRuleTemplates", request);
        self.execute_no_data(req).await
    }

    /// 查询数据库审计日志（DescribeAuditLogs）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/95032>
    pub async fn describe_audit_logs(
        &self,
        request: crate::DescribeAuditLogsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeAuditLogsResponse>> {
        let req = new_sdk_request("DescribeAuditLogs", request);
        self.execute(req).await
    }

    /// 创建云数据库实例的审计日志文件（CreateAuditLogFile）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/45461>
    pub async fn create_audit_log_file(
        &self,
        request: crate::CreateAuditLogFileRequest,
    ) -> SdkResult<SdkResponse<crate::CreateAuditLogFileResponse>> {
        let req = new_sdk_request("CreateAuditLogFile", request);
        self.execute(req).await
    }

    /// 查询云数据库实例的审计日志文件（DescribeAuditLogFiles）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/45454>
    pub async fn describe_audit_log_files(
        &self,
        request: crate::DescribeAuditLogFilesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeAuditLogFilesResponse>> {
        let req = new_sdk_request("DescribeAuditLogFiles", request);
        self.execute(req).await
    }

    /// 删除云数据库实例的审计日志文件（DeleteAuditLogFile）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/45458>
    pub async fn delete_audit_log_file(
        &self,
        request: crate::DeleteAuditLogFileRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteAuditLogFile", request);
        self.execute_no_data(req).await
    }

    /// 创建用户在当前地域的审计规则（CreateAuditRule）。
    ///
    /// 该接口处于官方“预下线”状态，且官方已不再支持审计规则创建。
    /// 新接入请使用 [`Client::create_audit_rule_template`]。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/45459>
    pub async fn create_audit_rule(
        &self,
        request: crate::CreateAuditRuleRequest,
    ) -> SdkResult<SdkResponse<crate::CreateAuditRuleResponse>> {
        let req = new_sdk_request("CreateAuditRule", request);
        self.execute(req).await
    }

    /// 删除用户的审计规则（DeleteAuditRule）。
    ///
    /// 该接口处于官方“预下线”状态。
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/45456>
    pub async fn delete_audit_rule(
        &self,
        request: crate::DeleteAuditRuleRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteAuditRule", request);
        self.execute_no_data(req).await
    }

    /// 查询用户在当前地域的审计规则（DescribeAuditRules）。
    ///
    /// 该接口处于官方“预下线”状态。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/45452>
    pub async fn describe_audit_rules(
        &self,
        request: crate::DescribeAuditRulesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeAuditRulesResponse>> {
        let req = new_sdk_request("DescribeAuditRules", request);
        self.execute(req).await
    }

    /// 修改用户的审计规则（ModifyAuditRule）。
    ///
    /// 该接口处于官方“预下线”状态。
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/45450>
    pub async fn modify_audit_rule(
        &self,
        request: crate::ModifyAuditRuleRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyAuditRule", request);
        self.execute_no_data(req).await
    }

    /// 创建云数据库实例的审计策略（CreateAuditPolicy）。
    ///
    /// 即将审计规则绑定到具体的云数据库实例上。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/45460>
    pub async fn create_audit_policy(
        &self,
        request: crate::CreateAuditPolicyRequest,
    ) -> SdkResult<SdkResponse<crate::CreateAuditPolicyResponse>> {
        let req = new_sdk_request("CreateAuditPolicy", request);
        self.execute(req).await
    }

    /// 查询云数据库实例的审计策略（DescribeAuditPolicies）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/45453>
    pub async fn describe_audit_policies(
        &self,
        request: crate::DescribeAuditPoliciesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeAuditPoliciesResponse>> {
        let req = new_sdk_request("DescribeAuditPolicies", request);
        self.execute(req).await
    }

    /// 删除用户的审计策略（DeleteAuditPolicy）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/45457>
    pub async fn delete_audit_policy(
        &self,
        request: crate::DeleteAuditPolicyRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteAuditPolicy", request);
        self.execute_no_data(req).await
    }

    /// 修改云数据库审计策略的服务配置，包括审计日志保存时长等（ModifyAuditConfig）。
    ///
    /// 关闭审计服务时，会删除用户的审计日志和文件，并删除该实例的所有审计策略。
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/45451>
    pub async fn modify_audit_config(
        &self,
        request: crate::ModifyAuditConfigRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyAuditConfig", request);
        self.execute_no_data(req).await
    }

    /// 获取审计实例列表（DescribeAuditInstanceList）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/101813>
    pub async fn describe_audit_instance_list(
        &self,
        request: crate::DescribeAuditInstanceListRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeAuditInstanceListResponse>> {
        let req = new_sdk_request("DescribeAuditInstanceList", request);
        self.execute(req).await
    }

    /// 审计日志聚合统计（AnalyzeAuditLogs）。
    ///
    /// 用于在不同过滤条件下的审计日志结果集中，选定特定的数据列进行聚合统计。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/89112>
    pub async fn analyze_audit_logs(
        &self,
        request: crate::AnalyzeAuditLogsRequest,
    ) -> SdkResult<SdkResponse<crate::AnalyzeAuditLogsResponse>> {
        let req = new_sdk_request("AnalyzeAuditLogs", request);
        self.execute(req).await
    }

    /// 修改云数据库审计日志保存时长、审计规则等服务配置（ModifyAuditService）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/101809>
    pub async fn modify_audit_service(
        &self,
        request: crate::ModifyAuditServiceRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyAuditService", request);
        self.execute_no_data(req).await
    }

    /// 查询规则模板变更记录（DescribeAuditRuleTemplateModifyHistory）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/101812>
    pub async fn describe_audit_rule_template_modify_history(
        &self,
        request: crate::DescribeAuditRuleTemplateModifyHistoryRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeAuditRuleTemplateModifyHistoryResponse>> {
        let req = new_sdk_request("DescribeAuditRuleTemplateModifyHistory", request);
        self.execute(req).await
    }
}
