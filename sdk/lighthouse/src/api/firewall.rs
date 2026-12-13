//! 防火墙相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/1207/47579>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// ApplyFirewallTemplate 本接口 (ApplyFirewallTemplate) 用于应用防火墙模板到多个实例。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/96883>
    pub async fn apply_firewall_template(
        &self,
        request: crate::ApplyFirewallTemplateRequest,
    ) -> SdkResult<SdkResponse<crate::ApplyFirewallTemplateResponse>> {
        let req = new_sdk_request("ApplyFirewallTemplate", request);
        self.execute(req).await
    }

    /// CreateFirewallRules 本接口（CreateFirewallRules）用于在实例上添加防火墙规则。 FirewallVersion
    /// 为防火墙版本号，用户每次更新防火墙规则版本会自动加1，防止您更新的规则已过期，不填不考虑冲突。FirewallVersion可通过[DescribeFirewallRules](https://cloud.tencent.com/document/api/1207/48252)接口返回值中的FirewallVersion获取。
    /// 在 FirewallRules 参数中： Protocol 字段支持输入 TCP，UDP，ICMP，ICMPv6，ALL。 Port 字段允许输入
    /// ALL，或者一个单独的端口号，或者用逗号分隔的离散端口号，或者用减号分隔的两个端口号代表的端口范围。当 Port 为范围时，减号分隔的第一个端口号小于第二个端口号。当 Protocol
    /// 字段不是 TCP 或 UDP 时，Port 字段只能为空或 ALL。Port 字段长度不得超过 64。 CidrBlock 字段允许输入符合 cidr
    /// 格式标准的任意字符串。租户之间网络隔离规则优先于防火墙中的内网规则。 Action 字段只允许输入 ACCEPT 或 DROP。 FirewallRuleDescription
    /// 字段长度不得超过 64。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/48254>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn create_firewall_rules(
        &self,
        request: crate::CreateFirewallRulesRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("CreateFirewallRules", request);
        self.execute_no_data(req).await
    }

    /// CreateFirewallTemplate 本接口 (CreateFirewallTemplate) 用于创建防火墙模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/96882>
    pub async fn create_firewall_template(
        &self,
        request: crate::CreateFirewallTemplateRequest,
    ) -> SdkResult<SdkResponse<crate::CreateFirewallTemplateResponse>> {
        let req = new_sdk_request("CreateFirewallTemplate", request);
        self.execute(req).await
    }

    /// CreateFirewallTemplateRules 本接口 (CreateFirewallTemplateRules) 用于创建防火墙模板规则。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/96881>
    pub async fn create_firewall_template_rules(
        &self,
        request: crate::CreateFirewallTemplateRulesRequest,
    ) -> SdkResult<SdkResponse<crate::CreateFirewallTemplateRulesResponse>> {
        let req = new_sdk_request("CreateFirewallTemplateRules", request);
        self.execute(req).await
    }

    /// DeleteFirewallRules 本接口（DeleteFirewallRules）用于删除实例的防火墙规则。 FirewallVersion 用于指定要操作的防火墙的版本。传入
    /// FirewallVersion 版本号若不等于当前防火墙的最新版本，将返回失败；若不传 FirewallVersion
    /// 则直接删除指定的规则。FirewallVersion可通过[DescribeFirewallRules](https://cloud.tencent.com/document/api/1207/48252)接口返回值中的FirewallVersion获取。
    /// 在 FirewallRules 参数中： Protocol 字段支持输入 TCP，UDP，ICMP，ICMPv6，ALL。 Port 字段允许输入
    /// ALL，或者一个单独的端口号，或者用逗号分隔的离散端口号，或者用减号分隔的两个端口号代表的端口范围。当 Port 为范围时，减号分隔的第一个端口号小于第二个端口号。当 Protocol
    /// 字段不是 TCP 或 UDP 时，Port 字段只能为空或 ALL。Port 字段长度不得超过 64。 CidrBlock 字段允许输入符合 cidr
    /// 格式标准的任意字符串。租户之间网络隔离规则优先于防火墙中的内网规则。 Action 字段只允许输入 ACCEPT 或 DROP。 FirewallRuleDescription
    /// 字段长度不得超过 64。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/48253>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_firewall_rules(
        &self,
        request: crate::DeleteFirewallRulesRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteFirewallRules", request);
        self.execute_no_data(req).await
    }

    /// DeleteFirewallTemplate 本接口 (DeleteFirewallTemplate) 用于删除防火墙模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/96880>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_firewall_template(
        &self,
        request: crate::DeleteFirewallTemplateRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteFirewallTemplate", request);
        self.execute_no_data(req).await
    }

    /// DeleteFirewallTemplateRules 本接口 (DeleteFirewallTemplateRules) 用于删除防火墙模板规则。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/96879>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_firewall_template_rules(
        &self,
        request: crate::DeleteFirewallTemplateRulesRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteFirewallTemplateRules", request);
        self.execute_no_data(req).await
    }

    /// DescribeFirewallRules 本接口（DescribeFirewallRules）用于查询实例的防火墙规则。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/48252>
    pub async fn describe_firewall_rules(
        &self,
        request: crate::DescribeFirewallRulesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeFirewallRulesResponse>> {
        let req = new_sdk_request("DescribeFirewallRules", request);
        self.execute(req).await
    }

    /// DescribeFirewallRulesTemplate 本接口（DescribeFirewallRulesTemplate）用于查询防火墙规则模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/55530>
    pub async fn describe_firewall_rules_template(
        &self,
        request: crate::DescribeFirewallRulesTemplateRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeFirewallRulesTemplateResponse>> {
        let req = new_sdk_request("DescribeFirewallRulesTemplate", request);
        self.execute(req).await
    }

    /// DescribeFirewallTemplateApplyRecords 本接口 (DescribeFirewallTemplateApplyRecords) 用于查询防火墙模板应用记录列表。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/96878>
    pub async fn describe_firewall_template_apply_records(
        &self,
        request: crate::DescribeFirewallTemplateApplyRecordsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeFirewallTemplateApplyRecordsResponse>> {
        let req = new_sdk_request("DescribeFirewallTemplateApplyRecords", request);
        self.execute(req).await
    }

    /// DescribeFirewallTemplateQuota 本接口 (DescribeFirewallTemplateQuota) 用于查询防火墙模板配额。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/96877>
    pub async fn describe_firewall_template_quota(
        &self,
        request: crate::DescribeFirewallTemplateQuotaRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeFirewallTemplateQuotaResponse>> {
        let req = new_sdk_request("DescribeFirewallTemplateQuota", request);
        self.execute(req).await
    }

    /// DescribeFirewallTemplateRuleQuota 本接口 (DescribeFirewallTemplateRuleQuota) 用于查询防火墙模板规则配额。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/96876>
    pub async fn describe_firewall_template_rule_quota(
        &self,
        request: crate::DescribeFirewallTemplateRuleQuotaRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeFirewallTemplateRuleQuotaResponse>> {
        let req = new_sdk_request("DescribeFirewallTemplateRuleQuota", request);
        self.execute(req).await
    }

    /// DescribeFirewallTemplateRules 本接口 (DescribeFirewallTemplateRules) 用于查询防火墙模板规则列表。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/96875>
    pub async fn describe_firewall_template_rules(
        &self,
        request: crate::DescribeFirewallTemplateRulesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeFirewallTemplateRulesResponse>> {
        let req = new_sdk_request("DescribeFirewallTemplateRules", request);
        self.execute(req).await
    }

    /// DescribeFirewallTemplates 本接口 (DescribeFirewallTemplates) 用于查询防火墙模板列表。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/96874>
    pub async fn describe_firewall_templates(
        &self,
        request: crate::DescribeFirewallTemplatesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeFirewallTemplatesResponse>> {
        let req = new_sdk_request("DescribeFirewallTemplates", request);
        self.execute(req).await
    }

    /// ModifyFirewallRuleDescription 本接口（ModifyFirewallRuleDescription）用于修改单条防火墙规则描述。 FirewallVersion
    /// 用于指定要操作的防火墙的版本。传入 FirewallVersion 版本号若不等于当前防火墙的最新版本，将返回失败；若不传 FirewallVersion
    /// 则直接修改防火墙规则备注。FirewallVersion可通过[DescribeFirewallRules](https://cloud.tencent.com/document/api/1207/48252)接口返回值中的FirewallVersion获取。
    /// 用FirewallRule参数来指定要修改的防火墙规则，使用其中的Protocol， Port， CidrBlock，Action字段来匹配要修改的防火墙规则。 在 FirewallRule
    /// 参数中： Protocol 字段支持输入 TCP，UDP，ICMP，ICMPv6，ALL。 Port 字段允许输入
    /// ALL，或者一个单独的端口号，或者用逗号分隔的离散端口号，或者用减号分隔的两个端口号代表的端口范围。当 Port 为范围时，减号分隔的第一个端口号小于第二个端口号。当 Protocol
    /// 字段不是 TCP 或 UDP 时，Port 字段只能为空或 ALL。Port 字段长度不得超过 64。 CidrBlock 字段允许输入符合 cidr
    /// 格式标准的任意字符串。租户之间网络隔离规则优先于防火墙中的内网规则。 Action 字段只允许输入 ACCEPT 或 DROP。 FirewallRuleDescription
    /// 字段长度不得超过 64。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/55529>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_firewall_rule_description(
        &self,
        request: crate::ModifyFirewallRuleDescriptionRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyFirewallRuleDescription", request);
        self.execute_no_data(req).await
    }

    /// ModifyFirewallRules 本接口（ModifyFirewallRules）用于重置实例防火墙规则。 本接口先删除当前实例的所有防火墙规则，然后添加新的规则。
    /// FirewallVersion 用于指定要操作的防火墙的版本。传入 FirewallVersion 版本号若不等于当前防火墙的最新版本，将返回失败；若不传 FirewallVersion
    /// 则直接重置防火墙规则。可通过[DescribeFirewallRules](https://cloud.tencent.com/document/api/1207/48252)接口返回值中的FirewallVersion获取。
    /// 在 FirewallRules 参数中： Protocol 字段支持输入 TCP，UDP，ICMP，ICMPv6，ALL。 Port 字段允许输入
    /// ALL，或者一个单独的端口号，或者用逗号分隔的离散端口号，或者用减号分隔的两个端口号代表的端口范围。当 Port 为范围时，减号分隔的第一个端口号小于第二个端口号。当 Protocol
    /// 字段不是 TCP 或 UDP 时，Port 字段只能为空或 ALL。Port 字段长度不得超过 64。 CidrBlock 字段允许输入符合 cidr
    /// 格式标准的任意字符串。租户之间网络隔离规则优先于防火墙中的内网规则。 Action 字段只允许输入 ACCEPT 或 DROP。 FirewallRuleDescription
    /// 字段长度不得超过 64。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/55528>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_firewall_rules(
        &self,
        request: crate::ModifyFirewallRulesRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyFirewallRules", request);
        self.execute_no_data(req).await
    }

    /// ModifyFirewallTemplate 本接口 (ModifyFirewallTemplate) 用于修改防火墙模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/96873>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_firewall_template(
        &self,
        request: crate::ModifyFirewallTemplateRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyFirewallTemplate", request);
        self.execute_no_data(req).await
    }

    /// ReplaceFirewallTemplateRule 本接口 (ReplaceFirewallTemplateRules) 用于替换防火墙模板规则。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/96872>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn replace_firewall_template_rule(
        &self,
        request: crate::ReplaceFirewallTemplateRuleRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ReplaceFirewallTemplateRule", request);
        self.execute_no_data(req).await
    }

    /// ResetFirewallTemplateRules 本接口 (ResetFirewallTemplateRules) 用于重置防火墙模板下所有规则。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/96871>
    pub async fn reset_firewall_template_rules(
        &self,
        request: crate::ResetFirewallTemplateRulesRequest,
    ) -> SdkResult<SdkResponse<crate::ResetFirewallTemplateRulesResponse>> {
        let req = new_sdk_request("ResetFirewallTemplateRules", request);
        self.execute(req).await
    }
}
