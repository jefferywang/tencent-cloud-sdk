//! 边缘函数相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/1552/80731>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// CreateFunction 创建并部署边缘函数至 EdgeOne 的边缘节点。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/111389>
    pub async fn create_function(
        &self,
        request: crate::CreateFunctionRequest,
    ) -> SdkResult<SdkResponse<crate::CreateFunctionResponse>> {
        let req = new_sdk_request("CreateFunction", request);
        self.execute(req).await
    }

    /// CreateFunctionReplica 本接口用于创建指定边缘函数的副本。创建副本后，当客户端请求匹配已配置的触发规则或默认域名时，您可以通过在请求头中添加
    /// EO-Function-Replica-Name:[副本名称] 来访问特定的函数副本。每个函数默认支持创建两个副本。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/132393>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn create_function_replica(
        &self,
        request: crate::CreateFunctionReplicaRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("CreateFunctionReplica", request);
        self.execute_no_data(req).await
    }

    /// CreateFunctionRule
    /// 创建边缘函数的触发规则。支持通过自定义过滤条件来决定是否需要执行函数，当需要执行函数时，提供了多种选择目标函数的方式，包括：直接指定，基于客户端归属地区选择和基于权重选择。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/111388>
    pub async fn create_function_rule(
        &self,
        request: crate::CreateFunctionRuleRequest,
    ) -> SdkResult<SdkResponse<crate::CreateFunctionRuleResponse>> {
        let req = new_sdk_request("CreateFunctionRule", request);
        self.execute(req).await
    }

    /// DeleteFunction 删除边缘函数，删除后函数无法恢复，关联的触发规则，环境变量和副本会一并删除。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/111387>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_function(
        &self,
        request: crate::DeleteFunctionRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteFunction", request);
        self.execute_no_data(req).await
    }

    /// DeleteFunctionReplica 本接口用于删除指定的边缘函数副本。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/132392>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_function_replica(
        &self,
        request: crate::DeleteFunctionReplicaRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteFunctionReplica", request);
        self.execute_no_data(req).await
    }

    /// DeleteFunctionRules 删除边缘函数触发规则。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/111386>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_function_rules(
        &self,
        request: crate::DeleteFunctionRulesRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteFunctionRules", request);
        self.execute_no_data(req).await
    }

    /// DescribeFunctionComponentBindings
    /// 本接口用于查询指定边缘函数的组件绑定列表，支持分页和条件过滤，返回绑定的组件类型、变量名及配置参数等详细信息。当前支持的绑定组件类型为 KV 命名空间（kv_namespace）。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/130180>
    pub async fn describe_function_component_bindings(
        &self,
        request: crate::DescribeFunctionComponentBindingsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeFunctionComponentBindingsResponse>> {
        let req = new_sdk_request("DescribeFunctionComponentBindings", request);
        self.execute(req).await
    }

    /// DescribeFunctionReplicas 本接口用于查询边缘函数的副本列表。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/132391>
    pub async fn describe_function_replicas(
        &self,
        request: crate::DescribeFunctionReplicasRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeFunctionReplicasResponse>> {
        let req = new_sdk_request("DescribeFunctionReplicas", request);
        self.execute(req).await
    }

    /// DescribeFunctionRules 查询边缘函数触发规则列表，支持按照规则 ID、函数 ID、规则描述等条件进行过滤。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/111385>
    pub async fn describe_function_rules(
        &self,
        request: crate::DescribeFunctionRulesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeFunctionRulesResponse>> {
        let req = new_sdk_request("DescribeFunctionRules", request);
        self.execute(req).await
    }

    /// DescribeFunctionRuntimeEnvironment 查询边缘函数运行环境，包括环境变量。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/111384>
    pub async fn describe_function_runtime_environment(
        &self,
        request: crate::DescribeFunctionRuntimeEnvironmentRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeFunctionRuntimeEnvironmentResponse>> {
        let req = new_sdk_request("DescribeFunctionRuntimeEnvironment", request);
        self.execute(req).await
    }

    /// DescribeFunctions 查询边缘函数列表，支持函数 ID、函数名称、描述等条件的过滤。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/111383>
    pub async fn describe_functions(
        &self,
        request: crate::DescribeFunctionsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeFunctionsResponse>> {
        let req = new_sdk_request("DescribeFunctions", request);
        self.execute(req).await
    }

    /// HandleFunctionRuntimeEnvironment 操作边缘函数运行环境，支持环境变量的相关设置。 设置环境变量后，可在函数代码和函数副本代码中使用，具体参考
    /// [边缘函数引入环境变量](https://cloud.tencent.com/document/product/1552/109151#0151fd9a-8b0e-407b-ae37-54553a60ded6)。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/111382>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn handle_function_runtime_environment(
        &self,
        request: crate::HandleFunctionRuntimeEnvironmentRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("HandleFunctionRuntimeEnvironment", request);
        self.execute_no_data(req).await
    }

    /// ModifyFunction 修改边缘函数，支持修改函数的内容及描述信息，修改且重新部署后，函数立刻生效。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/111381>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_function(
        &self,
        request: crate::ModifyFunctionRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyFunction", request);
        self.execute_no_data(req).await
    }

    /// ModifyFunctionComponentBindings
    /// 修改边缘函数与组件的绑定关系，支持绑定（bind）、覆盖绑定（bind-override）、解绑（unbind）和重置绑定（rebind）四种操作模式。通过指定操作类型和组件列表，可实现对函数组件绑定关系的管理。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/130179>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_function_component_bindings(
        &self,
        request: crate::ModifyFunctionComponentBindingsRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyFunctionComponentBindings", request);
        self.execute_no_data(req).await
    }

    /// ModifyFunctionReplica 本接口用于修改指定边缘函数副本的内容和描述。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/132390>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_function_replica(
        &self,
        request: crate::ModifyFunctionReplicaRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyFunctionReplica", request);
        self.execute_no_data(req).await
    }

    /// ModifyFunctionRule 修改边缘函数触发规则，支持修改规则条件、执行函数以及描述信息。您可以先通过 DescribeFunctionRules 接口来获取需要修改的规则的
    /// RuleId，然后传入修改后的规则内容，原规则内容会被覆盖式更新。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/111380>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_function_rule(
        &self,
        request: crate::ModifyFunctionRuleRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyFunctionRule", request);
        self.execute_no_data(req).await
    }

    /// ModifyFunctionRulePriority 修改边缘函数触发规则的优先级。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/111379>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_function_rule_priority(
        &self,
        request: crate::ModifyFunctionRulePriorityRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyFunctionRulePriority", request);
        self.execute_no_data(req).await
    }
}
