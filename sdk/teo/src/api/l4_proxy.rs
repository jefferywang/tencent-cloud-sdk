//! 四层应用代理相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/1552/80731>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// CreateL4Proxy 用于创建四层代理实例。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/103417>
    pub async fn create_l4_proxy(
        &self,
        request: crate::CreateL4ProxyRequest,
    ) -> SdkResult<SdkResponse<crate::CreateL4ProxyResponse>> {
        let req = new_sdk_request("CreateL4Proxy", request);
        self.execute(req).await
    }

    /// CreateL4ProxyRules 用于创建四层代理实例规则，支持单条或者批量创建。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/103416>
    pub async fn create_l4_proxy_rules(
        &self,
        request: crate::CreateL4ProxyRulesRequest,
    ) -> SdkResult<SdkResponse<crate::CreateL4ProxyRulesResponse>> {
        let req = new_sdk_request("CreateL4ProxyRules", request);
        self.execute(req).await
    }

    /// DeleteL4Proxy 用于删除四层代理实例。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/103415>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_l4_proxy(
        &self,
        request: crate::DeleteL4ProxyRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteL4Proxy", request);
        self.execute_no_data(req).await
    }

    /// DeleteL4ProxyRules 用于删除四层代理转发规则，支持单条或者批量操作。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/103414>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_l4_proxy_rules(
        &self,
        request: crate::DeleteL4ProxyRulesRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteL4ProxyRules", request);
        self.execute_no_data(req).await
    }

    /// DescribeL4Proxy 用于查询四层代理实例列表。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/103413>
    pub async fn describe_l4_proxy(
        &self,
        request: crate::DescribeL4ProxyRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeL4ProxyResponse>> {
        let req = new_sdk_request("DescribeL4Proxy", request);
        self.execute(req).await
    }

    /// DescribeL4ProxyRules 查询四层代理实例下的转发规则列表。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/103412>
    pub async fn describe_l4_proxy_rules(
        &self,
        request: crate::DescribeL4ProxyRulesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeL4ProxyRulesResponse>> {
        let req = new_sdk_request("DescribeL4ProxyRules", request);
        self.execute(req).await
    }

    /// ModifyL4Proxy 用于修改四层代理实例的配置。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/103411>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_l4_proxy(
        &self,
        request: crate::ModifyL4ProxyRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyL4Proxy", request);
        self.execute_no_data(req).await
    }

    /// ModifyL4ProxyRules 用于修改四层代理转发规则，支持单条或者批量修改。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/103410>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_l4_proxy_rules(
        &self,
        request: crate::ModifyL4ProxyRulesRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyL4ProxyRules", request);
        self.execute_no_data(req).await
    }

    /// ModifyL4ProxyRulesStatus 用于启用/停用四层代理转发规则状态，支持单条或者批量操作。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/103409>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_l4_proxy_rules_status(
        &self,
        request: crate::ModifyL4ProxyRulesStatusRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyL4ProxyRulesStatus", request);
        self.execute_no_data(req).await
    }

    /// ModifyL4ProxyStatus 用于启用/停用四层代理实例。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/103408>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_l4_proxy_status(
        &self,
        request: crate::ModifyL4ProxyStatusRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyL4ProxyStatus", request);
        self.execute_no_data(req).await
    }
}
