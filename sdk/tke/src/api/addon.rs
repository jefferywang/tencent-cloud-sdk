//! Addon相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/457/31853>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// DeleteAddon 删除一个addon
    /// 官方文档：<https://cloud.tencent.com/document/product/457/94184>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_addon(
        &self,
        request: crate::DeleteAddonRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteAddon", request);
        self.execute_no_data(req).await
    }

    /// DescribeAddon 获取addon列表
    /// 官方文档：<https://cloud.tencent.com/document/product/457/94183>
    pub async fn describe_addon(
        &self,
        request: crate::DescribeAddonRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeAddonResponse>> {
        let req = new_sdk_request("DescribeAddon", request);
        self.execute(req).await
    }

    /// DescribeAddonValues 获取一个addon的参数
    /// 官方文档：<https://cloud.tencent.com/document/product/457/94182>
    pub async fn describe_addon_values(
        &self,
        request: crate::DescribeAddonValuesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeAddonValuesResponse>> {
        let req = new_sdk_request("DescribeAddonValues", request);
        self.execute(req).await
    }

    /// GetTkeAppChartList 获取TKE支持的App列表
    /// 官方文档：<https://cloud.tencent.com/document/product/457/64977>
    pub async fn get_tke_app_chart_list(
        &self,
        request: crate::GetTkeAppChartListRequest,
    ) -> SdkResult<SdkResponse<crate::GetTkeAppChartListResponse>> {
        let req = new_sdk_request("GetTkeAppChartList", request);
        self.execute(req).await
    }

    /// InstallAddon 为目标集群安装一个addon
    /// 官方文档：<https://cloud.tencent.com/document/product/457/94181>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn install_addon(
        &self,
        request: crate::InstallAddonRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("InstallAddon", request);
        self.execute_no_data(req).await
    }

    /// UpdateAddon 更新一个addon的参数和版本
    /// 官方文档：<https://cloud.tencent.com/document/product/457/94180>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn update_addon(
        &self,
        request: crate::UpdateAddonRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("UpdateAddon", request);
        self.execute_no_data(req).await
    }
}
