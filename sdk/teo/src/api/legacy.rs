//! 旧版相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/1552/80731>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// CreateApplicationProxy 本接口为旧版，如需调用请尽快迁移至新版 [创建四层代理实例](https://cloud.tencent.com/document/product/1552/103417) 。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/80694>
    #[deprecated(note = "旧版接口，请改用 create_l4_proxy")]
    pub async fn create_application_proxy(
        &self,
        request: crate::CreateApplicationProxyRequest,
    ) -> SdkResult<SdkResponse<crate::CreateApplicationProxyResponse>> {
        let req = new_sdk_request("CreateApplicationProxy", request);
        self.execute(req).await
    }

    /// CreateApplicationProxyRule 本接口为旧版，如需调用请尽快迁移至新版，详情请参考 [创建四层代理转发规则 ](https://cloud.tencent.com/document/product/1552/103416) 。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/80693>
    #[deprecated(note = "旧版接口，请改用 create_l4_proxy_rules")]
    pub async fn create_application_proxy_rule(
        &self,
        request: crate::CreateApplicationProxyRuleRequest,
    ) -> SdkResult<SdkResponse<crate::CreateApplicationProxyRuleResponse>> {
        let req = new_sdk_request("CreateApplicationProxyRule", request);
        self.execute(req).await
    }

    /// CreateRule 本接口为旧版本创建规则引擎接口，EdgeOne 于 2025 年 1 月 21 日已对规则引擎相关接口全面升级，新版本创建七层加速规则接口详情请参考 [CreateL7AccRules](https://cloud.tencent.com/document/product/1552/115822)。 注意：自
    /// 2025 年 1 月 21
    /// 日起，旧版接口停止更新迭代，后续新增功能将仅在新版接口中提供，旧版接口支持的原有能力将不受影响。为避免在使用旧版接口时出现数据字段冲突，建议您尽早迁移到新版规则引擎接口。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/80622>
    #[deprecated(note = "旧版接口，请改用 create_l7_acc_rules")]
    pub async fn create_rule(
        &self,
        request: crate::CreateRuleRequest,
    ) -> SdkResult<SdkResponse<crate::CreateRuleResponse>> {
        let req = new_sdk_request("CreateRule", request);
        self.execute(req).await
    }

    /// DeleteApplicationProxy 本接口为旧版，如需调用请尽快迁移至新版，详情请参考 [删除四层代理实例 ](https://cloud.tencent.com/document/product/1552/103415) 。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/80692>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    #[deprecated(note = "旧版接口，请改用 delete_l4_proxy")]
    pub async fn delete_application_proxy(
        &self,
        request: crate::DeleteApplicationProxyRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteApplicationProxy", request);
        self.execute_no_data(req).await
    }

    /// DeleteApplicationProxyRule 本接口为旧版，如需调用请尽快迁移至新版，详情请参考 [删除四层代理转发规则](https://cloud.tencent.com/document/product/1552/103414) 。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/80691>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    #[deprecated(note = "旧版接口，请改用 delete_l4_proxy_rules")]
    pub async fn delete_application_proxy_rule(
        &self,
        request: crate::DeleteApplicationProxyRuleRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteApplicationProxyRule", request);
        self.execute_no_data(req).await
    }

    /// DeleteRules 本接口为旧版本删除规则引擎接口，EdgeOne 于 2025 年 1 月 21 日已对规则引擎相关接口全面升级，新版本删除七层加速规则接口详情请参考 [DeleteL7AccRules](https://cloud.tencent.com/document/product/1552/115821)。 注意：自
    /// 2025 年 1 月 21
    /// 日起，旧版接口停止更新迭代，后续新增功能将仅在新版接口中提供，旧版接口支持的原有能力将不受影响。为避免在使用旧版接口时出现数据字段冲突，建议您尽早迁移到新版规则引擎接口。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/80621>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    #[deprecated(note = "旧版接口，请改用 delete_l7_acc_rules")]
    pub async fn delete_rules(
        &self,
        request: crate::DeleteRulesRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteRules", request);
        self.execute_no_data(req).await
    }

    /// DescribeApplicationProxies 本接口为旧版，如需调用请尽快迁移至新版，新版接口中将四层代理实例列表的查询和四层转发规则的查询拆分成两个接口，详情请参考 [查询四层代理实例列表](https://cloud.tencent.com/document/product/1552/103413) 和
    /// [查询四层代理转发规则列表](https://cloud.tencent.com/document/product/1552/103412)。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/80690>
    #[deprecated(note = "旧版接口，请改用 describe_l4_proxy 与 describe_l4_proxy_rules")]
    pub async fn describe_application_proxies(
        &self,
        request: crate::DescribeApplicationProxiesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeApplicationProxiesResponse>> {
        let req = new_sdk_request("DescribeApplicationProxies", request);
        self.execute(req).await
    }

    /// DescribeDefaultCertificates 查询默认证书列表
    /// 注意：该旧版接口已停止更新迭代，后续新增功能将仅在新版接口中提供，旧版接口支持的原有能力将不受影响。如需查询域名配置的证书，请使用DescribeAccelerationDomains。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/80603>
    #[deprecated(note = "旧版接口，请改用 describe_acceleration_domains")]
    pub async fn describe_default_certificates(
        &self,
        request: crate::DescribeDefaultCertificatesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDefaultCertificatesResponse>> {
        let req = new_sdk_request("DescribeDefaultCertificates", request);
        self.execute(req).await
    }

    /// DescribeHostsSetting 本接口为旧版，EdgeOne 已对规则引擎相关接口全面升级，可通过 [DescribeL7AccSetting](https://cloud.tencent.com/document/product/1552/115819) 和 [DescribeL7AccRules](https://cloud.tencent.com/document/product/1552/115820) 来获取域名的详细配置。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/80620>
    #[deprecated(note = "旧版接口，请改用 describe_l7_acc_setting 与 describe_l7_acc_rules")]
    pub async fn describe_hosts_setting(
        &self,
        request: crate::DescribeHostsSettingRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeHostsSettingResponse>> {
        let req = new_sdk_request("DescribeHostsSetting", request);
        self.execute(req).await
    }

    /// DescribeOriginProtection 本接口为旧版本查询源站防护接口，EdgeOne 于 2025 年 6 月 27
    /// 日已对源站防护相关接口全面升级，新版本查询源站防护接口详情请参考 [DescribeOriginACL](https://cloud.tencent.com/document/product/1552/120408)。 注意：自 2025 年 6 月 27
    /// 日起，旧版接口停止更新迭代，后续新增功能将仅在新版接口中提供。为避免在使用旧版接口时出现数据字段冲突，建议您尽早迁移到新版源站防护接口。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/84664>
    #[deprecated(note = "旧版接口，请改用 describe_origin_acl")]
    pub async fn describe_origin_protection(
        &self,
        request: crate::DescribeOriginProtectionRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeOriginProtectionResponse>> {
        let req = new_sdk_request("DescribeOriginProtection", request);
        self.execute(req).await
    }

    /// DescribeRules 本接口为旧版本查询规则引擎规则接口，EdgeOne 于 2025 年 1 月 21 日已对规则引擎相关接口全面升级，新版本查询七层加速规则接口详情请参考 [DescribeL7AccRules](https://cloud.tencent.com/document/product/1552/115820)。
    /// 注意：自 2025 年 1 月 21
    /// 日起，旧版接口停止更新迭代，后续新增功能将仅在新版接口中提供，旧版接口支持的原有能力将不受影响。为避免在使用旧版接口时出现数据字段冲突，建议您尽早迁移到新版规则引擎接口。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/80619>
    #[deprecated(note = "旧版接口，请改用 describe_l7_acc_rules")]
    pub async fn describe_rules(
        &self,
        request: crate::DescribeRulesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeRulesResponse>> {
        let req = new_sdk_request("DescribeRules", request);
        self.execute(req).await
    }

    /// DescribeRulesSetting 本接口为旧版，EdgeOne 已对规则引擎相关接口全面升级，详情请参考 [RuleEngineAction](https://cloud.tencent.com/document/product/1552/80721#RuleEngineAction)。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/80618>
    #[deprecated(note = "旧版接口，请改用新版规则引擎接口")]
    pub async fn describe_rules_setting(
        &self,
        request: crate::DescribeRulesSettingRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeRulesSettingResponse>> {
        let req = new_sdk_request("DescribeRulesSetting", request);
        self.execute(req).await
    }

    /// DescribeZoneSetting 本接口为旧版，EdgeOne 已对规则引擎相关接口全面升级，详情请参考 [DescribeL7AccSetting](https://cloud.tencent.com/document/product/1552/115819)。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/80617>
    #[deprecated(note = "旧版接口，请改用 describe_l7_acc_setting")]
    pub async fn describe_zone_setting(
        &self,
        request: crate::DescribeZoneSettingRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeZoneSettingResponse>> {
        let req = new_sdk_request("DescribeZoneSetting", request);
        self.execute(req).await
    }

    /// ModifyApplicationProxy 本接口为旧版，如需调用请尽快迁移至新版，详情请参考 [修改四层代理实例 ](https://cloud.tencent.com/document/product/1552/103411) 。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/80689>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    #[deprecated(note = "旧版接口，请改用 modify_l4_proxy")]
    pub async fn modify_application_proxy(
        &self,
        request: crate::ModifyApplicationProxyRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyApplicationProxy", request);
        self.execute_no_data(req).await
    }

    /// ModifyApplicationProxyRule 本接口为旧版，如需调用请尽快迁移至新版，详情请参考 [修改四层代理转发规则 ](https://cloud.tencent.com/document/product/1552/103410) 。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/80688>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    #[deprecated(note = "旧版接口，请改用 modify_l4_proxy_rules")]
    pub async fn modify_application_proxy_rule(
        &self,
        request: crate::ModifyApplicationProxyRuleRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyApplicationProxyRule", request);
        self.execute_no_data(req).await
    }

    /// ModifyApplicationProxyRuleStatus 本接口为旧版，如需调用请尽快迁移至新版，详情请参考 [修改四层代理转发规则状态 ](https://cloud.tencent.com/document/product/1552/103409) 。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/80687>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    #[deprecated(note = "旧版接口，请改用 modify_l4_proxy_rules_status")]
    pub async fn modify_application_proxy_rule_status(
        &self,
        request: crate::ModifyApplicationProxyRuleStatusRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyApplicationProxyRuleStatus", request);
        self.execute_no_data(req).await
    }

    /// ModifyApplicationProxyStatus 本接口为旧版，如需调用请尽快迁移至新版，详情请参考 [修改四层代理实例状态](https://cloud.tencent.com/document/product/1552/103408) 。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/80686>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    #[deprecated(note = "旧版接口，请改用 modify_l4_proxy_status")]
    pub async fn modify_application_proxy_status(
        &self,
        request: crate::ModifyApplicationProxyStatusRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyApplicationProxyStatus", request);
        self.execute_no_data(req).await
    }

    /// ModifyRule 本接口为旧版本修改规则引擎接口，EdgeOne 于 2025 年 1 月 21 日已对规则引擎相关接口全面升级，新版本修改七层加速规则接口详情请参考 [ModifyL7AccRule](https://cloud.tencent.com/document/product/1552/115818)。 注意：自
    /// 2025 年 1 月 21
    /// 日起，旧版接口停止更新迭代，后续新增功能将仅在新版接口中提供，旧版接口支持的原有能力将不受影响。为避免在使用旧版接口时出现数据字段冲突，建议您尽早迁移到新版规则引擎接口。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/80616>
    #[deprecated(note = "旧版接口，请改用 modify_l7_acc_rule")]
    pub async fn modify_rule(
        &self,
        request: crate::ModifyRuleRequest,
    ) -> SdkResult<SdkResponse<crate::ModifyRuleResponse>> {
        let req = new_sdk_request("ModifyRule", request);
        self.execute(req).await
    }

    /// ModifyZoneSetting 本接口为旧版，EdgeOne 已对规则引擎相关接口全面升级，详情请参考 [ModifyL7AccSetting](https://cloud.tencent.com/document/product/1552/115817)。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/80614>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    #[deprecated(note = "旧版接口，请改用 modify_l7_acc_setting")]
    pub async fn modify_zone_setting(
        &self,
        request: crate::ModifyZoneSettingRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyZoneSetting", request);
        self.execute_no_data(req).await
    }
}
