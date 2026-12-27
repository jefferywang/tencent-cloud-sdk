//! 数据库代理相关接口。

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// 调整数据库代理配置（AdjustCdbProxy）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/90590>
    pub async fn adjust_cdb_proxy(
        &self,
        request: crate::AdjustCdbProxyRequest,
    ) -> SdkResult<SdkResponse<crate::AdjustCdbProxyResponse>> {
        let req = new_sdk_request("AdjustCdbProxy", request);
        self.execute(req).await
    }

    /// 调整数据库代理地址配置（AdjustCdbProxyAddress）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/90589>
    pub async fn adjust_cdb_proxy_address(
        &self,
        request: crate::AdjustCdbProxyAddressRequest,
    ) -> SdkResult<SdkResponse<crate::AdjustCdbProxyAddressResponse>> {
        let req = new_sdk_request("AdjustCdbProxyAddress", request);
        self.execute(req).await
    }

    /// 关闭数据库代理（CloseCDBProxy）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/68171>
    pub async fn close_cdb_proxy(
        &self,
        request: crate::CloseCDBProxyRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("CloseCDBProxy", request);
        self.execute_no_data(req).await
    }

    /// 关闭数据库代理地址（CloseCdbProxyAddress）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/90588>
    pub async fn close_cdb_proxy_address(
        &self,
        request: crate::CloseCdbProxyAddressRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("CloseCdbProxyAddress", request);
        self.execute_no_data(req).await
    }

    /// 主实例创建数据库代理（CreateCdbProxy）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/90587>
    pub async fn create_cdb_proxy(
        &self,
        request: crate::CreateCdbProxyRequest,
    ) -> SdkResult<SdkResponse<crate::CreateCdbProxyResponse>> {
        let req = new_sdk_request("CreateCdbProxy", request);
        self.execute(req).await
    }

    /// 数据库代理增加代理地址（CreateCdbProxyAddress）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/90586>
    pub async fn create_cdb_proxy_address(
        &self,
        request: crate::CreateCdbProxyAddressRequest,
    ) -> SdkResult<SdkResponse<crate::CreateCdbProxyAddressResponse>> {
        let req = new_sdk_request("CreateCdbProxyAddress", request);
        self.execute(req).await
    }

    /// 查询数据库代理详情信息（DescribeCdbProxyInfo）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/90585>
    pub async fn describe_cdb_proxy_info(
        &self,
        request: crate::DescribeCdbProxyInfoRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeCdbProxyInfoResponse>> {
        let req = new_sdk_request("DescribeCdbProxyInfo", request);
        self.execute(req).await
    }

    /// 查询代理规格配置（DescribeProxyCustomConf）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/68168>
    pub async fn describe_proxy_custom_conf(
        &self,
        request: crate::DescribeProxyCustomConfRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeProxyCustomConfResponse>> {
        let req = new_sdk_request("DescribeProxyCustomConf", request);
        self.execute(req).await
    }

    /// 查询实例支持代理版本和参数（DescribeProxySupportParam）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/90584>
    pub async fn describe_proxy_support_param(
        &self,
        request: crate::DescribeProxySupportParamRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeProxySupportParamResponse>> {
        let req = new_sdk_request("DescribeProxySupportParam", request);
        self.execute(req).await
    }

    /// 修改代理地址描述信息（ModifyCdbProxyAddressDesc）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/90583>
    pub async fn modify_cdb_proxy_address_desc(
        &self,
        request: crate::ModifyCdbProxyAddressDescRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyCdbProxyAddressDesc", request);
        self.execute_no_data(req).await
    }

    /// 修改数据库代理地址 VPC 信息（ModifyCdbProxyAddressVipAndVPort）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/90582>
    pub async fn modify_cdb_proxy_address_vip_and_v_port(
        &self,
        request: crate::ModifyCdbProxyAddressVipAndVPortRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyCdbProxyAddressVipAndVPort", request);
        self.execute_no_data(req).await
    }

    /// 配置数据库代理参数（ModifyCdbProxyParam）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/90581>
    pub async fn modify_cdb_proxy_param(
        &self,
        request: crate::ModifyCdbProxyParamRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyCdbProxyParam", request);
        self.execute_no_data(req).await
    }

    /// 重新负载均衡数据库代理（ReloadBalanceProxyNode）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/68163>
    pub async fn reload_balance_proxy_node(
        &self,
        request: crate::ReloadBalanceProxyNodeRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ReloadBalanceProxyNode", request);
        self.execute_no_data(req).await
    }

    /// 数据库代理配置变更或者升级版本后手动发起立即切换（SwitchCDBProxy）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/68162>
    pub async fn switch_cdb_proxy(
        &self,
        request: crate::SwitchCDBProxyRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("SwitchCDBProxy", request);
        self.execute_no_data(req).await
    }

    /// 升级数据库代理版本（UpgradeCDBProxyVersion）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/68160>
    pub async fn upgrade_cdb_proxy_version(
        &self,
        request: crate::UpgradeCDBProxyVersionRequest,
    ) -> SdkResult<SdkResponse<crate::UpgradeCDBProxyVersionResponse>> {
        let req = new_sdk_request("UpgradeCDBProxyVersion", request);
        self.execute(req).await
    }
}
