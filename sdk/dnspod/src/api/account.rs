//! 账号信息相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/1427/56194>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// DescribeUserDetail 获取账户信息
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/56164>
    pub async fn describe_user_detail(
        &self,
        request: crate::DescribeUserDetailRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeUserDetailResponse>> {
        let req = new_sdk_request("DescribeUserDetail", request);
        self.execute(req).await
    }
}
