//! MCP相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/1207/47579>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// CreateMcpServer 本接口（CreateMcpServer）用于创建MCP Server。 – 本接口为异步接口，请求发送成功后会返回一个
    /// McpServerId，此时操作并未立即完成。实例操作结果可以通过调用 DescribeMcpServers 接口查询。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/122838>
    pub async fn create_mcp_server(
        &self,
        request: crate::CreateMcpServerRequest,
    ) -> SdkResult<SdkResponse<crate::CreateMcpServerResponse>> {
        let req = new_sdk_request("CreateMcpServer", request);
        self.execute(req).await
    }

    /// DescribeMcpServerTemplates 本接口（DescribeMcpServerTemplates）用于查询MCP Server模板列表。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/123433>
    pub async fn describe_mcp_server_templates(
        &self,
        request: crate::DescribeMcpServerTemplatesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeMcpServerTemplatesResponse>> {
        let req = new_sdk_request("DescribeMcpServerTemplates", request);
        self.execute(req).await
    }

    /// DescribeMcpServers 本接口（DescribeMcpServers）用于查询MCP Server列表。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/122837>
    pub async fn describe_mcp_servers(
        &self,
        request: crate::DescribeMcpServersRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeMcpServersResponse>> {
        let req = new_sdk_request("DescribeMcpServers", request);
        self.execute(req).await
    }

    /// ModifyMcpServer 本接口（ModifyMcpServer）用于修改实例的MCP Server信息。 – 本接口为异步接口，API返回时修改操作并未立即完成。MCP
    /// Server的修改结果可以通过调用 DescribeMcpServers 接口查询。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/122836>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_mcp_server(
        &self,
        request: crate::ModifyMcpServerRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyMcpServer", request);
        self.execute_no_data(req).await
    }

    /// RemoveMcpServers 本接口（RemoveMcpServers）用于删除MCP Server。 – 本接口为异步接口，API返回时操作并未立即完成。MCP
    /// Server的操作结果可以通过调用 DescribeMcpServers 接口查询。 – 本接口在操作多个MCP Server时，不会因为某一个失败而停止。您需要通过调用
    /// DescribeMcpServers 接口查询最终操作结果，如无法查询到，代表删除成功。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/122835>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn remove_mcp_servers(
        &self,
        request: crate::RemoveMcpServersRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("RemoveMcpServers", request);
        self.execute_no_data(req).await
    }

    /// RestartMcpServers 本接口（RestartMcpServers）用于重启实例中的MCP Server。 – 本接口为异步接口，API返回时操作并未立即完成。MCP
    /// Server的操作结果可以通过调用 DescribeMcpServers 接口查询。 – 本接口在操作多个MCP Server时，不会因为某一个失败而停止。您需要通过调用
    /// DescribeMcpServers 接口查询最终操作结果。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/122834>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn restart_mcp_servers(
        &self,
        request: crate::RestartMcpServersRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("RestartMcpServers", request);
        self.execute_no_data(req).await
    }

    /// StartMcpServers 本接口（StartMcpServers）用于开启实例中的MCP Server。 – 本接口为异步接口，API返回时操作并未立即完成。MCP
    /// Server的操作结果可以通过调用 DescribeMcpServers 接口查询。 – 本接口在操作多个MCP Server时，不会因为某一个失败而停止。您需要通过调用
    /// DescribeMcpServers 接口查询最终操作结果。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/122833>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn start_mcp_servers(
        &self,
        request: crate::StartMcpServersRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("StartMcpServers", request);
        self.execute_no_data(req).await
    }

    /// StopMcpServers 本接口（StopMcpServers）用于关闭实例中的MCP Server。 – 本接口为异步接口，API返回时操作并未立即完成。MCP
    /// Server的操作结果可以通过调用 DescribeMcpServers 接口查询。 – 本接口在操作多个MCP Server时，不会因为某一个失败而停止。您需要通过调用
    /// DescribeMcpServers 接口查询最终操作结果。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/122832>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn stop_mcp_servers(
        &self,
        request: crate::StopMcpServersRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("StopMcpServers", request);
        self.execute_no_data(req).await
    }
}
