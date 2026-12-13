//! 多通道安全网关相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/1552/80731>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// ConfirmMultiPathGatewayOriginACL 本接口用于多通道安全加速网关回源 IP 网段发生变更时，确认已将最新回源 IP 网段更新至源站防火墙。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/123860>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn confirm_multi_path_gateway_origin_acl(
        &self,
        request: crate::ConfirmMultiPathGatewayOriginACLRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ConfirmMultiPathGatewayOriginACL", request);
        self.execute_no_data(req).await
    }

    /// CreateMultiPathGateway 通过本接口创建多通道安全加速网关，包括云上网关（腾讯云创建和管理的网关）和自有网关（用户部署的私有网关），需要通过接口
    /// DescribeMultiPathGateway，查询状态为 online 即创建成功。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/121343>
    pub async fn create_multi_path_gateway(
        &self,
        request: crate::CreateMultiPathGatewayRequest,
    ) -> SdkResult<SdkResponse<crate::CreateMultiPathGatewayResponse>> {
        let req = new_sdk_request("CreateMultiPathGateway", request);
        self.execute(req).await
    }

    /// CreateMultiPathGatewayLine 通过本接口创建接入多通道安全加速网关的线路。包括 EdgeOne 四层代理线路、自定义线路。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/121342>
    pub async fn create_multi_path_gateway_line(
        &self,
        request: crate::CreateMultiPathGatewayLineRequest,
    ) -> SdkResult<SdkResponse<crate::CreateMultiPathGatewayLineResponse>> {
        let req = new_sdk_request("CreateMultiPathGatewayLine", request);
        self.execute(req).await
    }

    /// CreateMultiPathGatewaySecretKey
    /// 通过本接口创建接入多通道安全加速网关的密钥，客户基于接入密钥签名接入多通道安全加速网关。每个站点下只有一个密钥，可用于接入该站点下的所有网关，可通过接口
    /// DescribeMultiPathGatewaySecretKey 查询。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/121341>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn create_multi_path_gateway_secret_key(
        &self,
        request: crate::CreateMultiPathGatewaySecretKeyRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("CreateMultiPathGatewaySecretKey", request);
        self.execute_no_data(req).await
    }

    /// DeleteMultiPathGateway 通过本接口删除多通道安全加速网关，包括自有网关和云上网关。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/121340>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_multi_path_gateway(
        &self,
        request: crate::DeleteMultiPathGatewayRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteMultiPathGateway", request);
        self.execute_no_data(req).await
    }

    /// DeleteMultiPathGatewayLine 通过本接口删除接入多通道安全加速网关的线路，仅自定义线路支持删除。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/121339>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_multi_path_gateway_line(
        &self,
        request: crate::DeleteMultiPathGatewayLineRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteMultiPathGatewayLine", request);
        self.execute_no_data(req).await
    }

    /// DescribeMultiPathGateway 通过本接口查询多通道安全加速网关详情。如名称、网关 ID、IP、端口、类型等。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/121338>
    pub async fn describe_multi_path_gateway(
        &self,
        request: crate::DescribeMultiPathGatewayRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeMultiPathGatewayResponse>> {
        let req = new_sdk_request("DescribeMultiPathGateway", request);
        self.execute(req).await
    }

    /// DescribeMultiPathGatewayLine 通过本接口查询接入多通道安全加速网关的线路。包括直连、EdgeOne 四层代理线路、自定义线路。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/121337>
    pub async fn describe_multi_path_gateway_line(
        &self,
        request: crate::DescribeMultiPathGatewayLineRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeMultiPathGatewayLineResponse>> {
        let req = new_sdk_request("DescribeMultiPathGatewayLine", request);
        self.execute(req).await
    }

    /// DescribeMultiPathGatewayOriginACL 本接口用于查询多通道安全加速网关实例与回源 IP 网段的绑定关系，以及回源 IP 网段详情。若
    /// MultiPathGatewayNextOriginACL 字段有返回值，则需要将最新的回源 IP 网段同步到源站防火墙配置中。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/123859>
    pub async fn describe_multi_path_gateway_origin_acl(
        &self,
        request: crate::DescribeMultiPathGatewayOriginACLRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeMultiPathGatewayOriginACLResponse>> {
        let req = new_sdk_request("DescribeMultiPathGatewayOriginACL", request);
        self.execute(req).await
    }

    /// DescribeMultiPathGatewayRegions 通过本接口查询用户创建的多通道安全加速网关（云上网关）的可用地域列表。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/121336>
    pub async fn describe_multi_path_gateway_regions(
        &self,
        request: crate::DescribeMultiPathGatewayRegionsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeMultiPathGatewayRegionsResponse>> {
        let req = new_sdk_request("DescribeMultiPathGatewayRegions", request);
        self.execute(req).await
    }

    /// DescribeMultiPathGatewaySecretKey 通过本接口查询接入多通道安全加速网关的密钥，客户基于接入密钥签名接入多通道安全加速网关。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/121335>
    pub async fn describe_multi_path_gateway_secret_key(
        &self,
        request: crate::DescribeMultiPathGatewaySecretKeyRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeMultiPathGatewaySecretKeyResponse>> {
        let req = new_sdk_request("DescribeMultiPathGatewaySecretKey", request);
        self.execute(req).await
    }

    /// DescribeMultiPathGateways 通过本接口查询用户创建的多通道安全加速网关列表。支持翻页。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/121334>
    pub async fn describe_multi_path_gateways(
        &self,
        request: crate::DescribeMultiPathGatewaysRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeMultiPathGatewaysResponse>> {
        let req = new_sdk_request("DescribeMultiPathGateways", request);
        self.execute(req).await
    }

    /// ModifyMultiPathGateway 通过本接口修改多通道安全加速网关信息，如名称、网关 ID、IP、端口等。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/121333>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_multi_path_gateway(
        &self,
        request: crate::ModifyMultiPathGatewayRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyMultiPathGateway", request);
        self.execute_no_data(req).await
    }

    /// ModifyMultiPathGatewayLine 通过本接口修改接入多通道安全加速网关的线路，包括 EdgeOne 四层代理线路、自定义线路。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/121332>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_multi_path_gateway_line(
        &self,
        request: crate::ModifyMultiPathGatewayLineRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyMultiPathGatewayLine", request);
        self.execute_no_data(req).await
    }

    /// ModifyMultiPathGatewaySecretKey 通过本接口修改接入多通道安全加速网关的密钥，客户基于接入密钥签名接入多通道安全加速网关，修改后原密钥失效。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/121331>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_multi_path_gateway_secret_key(
        &self,
        request: crate::ModifyMultiPathGatewaySecretKeyRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyMultiPathGatewaySecretKey", request);
        self.execute_no_data(req).await
    }

    /// ModifyMultiPathGatewayStatus 更新多通道安全网关状态。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/123858>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_multi_path_gateway_status(
        &self,
        request: crate::ModifyMultiPathGatewayStatusRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyMultiPathGatewayStatus", request);
        self.execute_no_data(req).await
    }

    /// RefreshMultiPathGatewaySecretKey
    /// 通过本接口刷新多通道安全加速网关的密钥。客户基于接入密钥签名接入多通道安全加速网关。每个站点下只有一个密钥，可用于接入该站点下的所有网关，刷新密钥后，原始密钥会失效。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/121330>
    pub async fn refresh_multi_path_gateway_secret_key(
        &self,
        request: crate::RefreshMultiPathGatewaySecretKeyRequest,
    ) -> SdkResult<SdkResponse<crate::RefreshMultiPathGatewaySecretKeyResponse>> {
        let req = new_sdk_request("RefreshMultiPathGatewaySecretKey", request);
        self.execute(req).await
    }
}
