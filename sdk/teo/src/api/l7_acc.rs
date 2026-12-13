//! 站点加速配置相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/1552/80731>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// CreateL7AccRules
    /// 本接口用于在[规则引擎](https://cloud.tencent.com/document/product/1552/70901)中创建规则，支持批量创建。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/115822>
    pub async fn create_l7_acc_rules(
        &self,
        request: crate::CreateL7AccRulesRequest,
    ) -> SdkResult<SdkResponse<crate::CreateL7AccRulesResponse>> {
        let req = new_sdk_request("CreateL7AccRules", request);
        self.execute(req).await
    }

    /// DeleteL7AccRules 本接口用于删除[规则引擎](https://cloud.tencent.com/document/product/1552/70901)的规则，支持批量删除。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/115821>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_l7_acc_rules(
        &self,
        request: crate::DeleteL7AccRulesRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteL7AccRules", request);
        self.execute_no_data(req).await
    }

    /// DescribeAvailableCustomActionsForRuleEngine 查询站点规则引擎操作可用的定制配置列表。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/137214>
    pub async fn describe_available_custom_actions_for_rule_engine(
        &self,
        request: crate::DescribeAvailableCustomActionsForRuleEngineRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeAvailableCustomActionsForRuleEngineResponse>> {
        let req = new_sdk_request("DescribeAvailableCustomActionsForRuleEngine", request);
        self.execute(req).await
    }

    /// DescribeL7AccRules 本接口用于查询[规则引擎](https://cloud.tencent.com/document/product/1552/70901)的规则列表。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/115820>
    pub async fn describe_l7_acc_rules(
        &self,
        request: crate::DescribeL7AccRulesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeL7AccRulesResponse>> {
        let req = new_sdk_request("DescribeL7AccRules", request);
        self.execute(req).await
    }

    /// DescribeL7AccSetting 本接口用于查询[站点加速](https://cloud.tencent.com/document/product/1552/96193)全局配置。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/115819>
    pub async fn describe_l7_acc_setting(
        &self,
        request: crate::DescribeL7AccSettingRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeL7AccSettingResponse>> {
        let req = new_sdk_request("DescribeL7AccSetting", request);
        self.execute(req).await
    }

    /// DescribeZoneCustomVariables 本接口用于查询站点级自定义变量配置，包括变量定义和变量运算。未配置时，变量定义和变量运算均返回空列表。 如需查询规则级自定义变量，请调用
    /// DescribeL7AccRules 接口。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/138549>
    pub async fn describe_zone_custom_variables(
        &self,
        request: crate::DescribeZoneCustomVariablesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeZoneCustomVariablesResponse>> {
        let req = new_sdk_request("DescribeZoneCustomVariables", request);
        self.execute(req).await
    }

    /// ModifyL7AccRule
    /// 本接口用于修改[规则引擎](https://cloud.tencent.com/document/product/1552/70901)中的规则，单次仅支持修改单条规则。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/115818>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_l7_acc_rule(
        &self,
        request: crate::ModifyL7AccRuleRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyL7AccRule", request);
        self.execute_no_data(req).await
    }

    /// ModifyL7AccRulePriority
    /// 本接口用于修改[规则引擎](https://cloud.tencent.com/document/product/1552/70901)中规则列表的优先级，本接口需要传入站点 ID
    /// 下完整的规则 ID 列表，规则 ID
    /// 列表可以通过[查询七层加速规则](https://cloud.tencent.com/document/product/1552/115820)接口获取，最终优先级顺序将调整成规则 ID
    /// 列表的顺序，从前往后执行。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/117133>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_l7_acc_rule_priority(
        &self,
        request: crate::ModifyL7AccRulePriorityRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyL7AccRulePriority", request);
        self.execute_no_data(req).await
    }

    /// ModifyL7AccSetting 本接口用于修改[站点加速](https://cloud.tencent.com/document/product/1552/96193)全局配置。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/115817>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_l7_acc_setting(
        &self,
        request: crate::ModifyL7AccSettingRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyL7AccSetting", request);
        self.execute_no_data(req).await
    }

    /// ModifyZoneCustomVariables
    /// 本接口用于管理站点级自定义变量，支持创建、修改和删除变量定义及变量运算。提交的列表将覆盖对应的现有配置；如需清空配置，请传入空列表。未传入的配置项保持不变。变量定义和变量运算的默认值均为空。
    /// 规则级自定义变量相关操作，请调用 CreateL7AccRules 或 ModifyL7AccRule 接口。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/138548>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_zone_custom_variables(
        &self,
        request: crate::ModifyZoneCustomVariablesRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyZoneCustomVariables", request);
        self.execute_no_data(req).await
    }
}
