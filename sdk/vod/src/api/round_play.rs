//! 轮播相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/266/31753>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// CreateRoundPlay 创建轮播播单。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/86175>
    pub async fn create_round_play(
        &self,
        request: crate::CreateRoundPlayRequest,
    ) -> SdkResult<SdkResponse<crate::CreateRoundPlayResponse>> {
        let req = new_sdk_request("CreateRoundPlay", request);
        self.execute(req).await
    }

    /// DeleteRoundPlay 删除轮播播单。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/86174>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_round_play(
        &self,
        request: crate::DeleteRoundPlayRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteRoundPlay", request);
        self.execute_no_data(req).await
    }

    /// DescribeRoundPlays 获取轮播播单列表。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/86173>
    pub async fn describe_round_plays(
        &self,
        request: crate::DescribeRoundPlaysRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeRoundPlaysResponse>> {
        let req = new_sdk_request("DescribeRoundPlays", request);
        self.execute(req).await
    }

    /// ModifyRoundPlay 修改轮播播单。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/86172>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_round_play(
        &self,
        request: crate::ModifyRoundPlayRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyRoundPlay", request);
        self.execute_no_data(req).await
    }

    /// DescribeCurrentPlaylist 查询轮播当前播放列表。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/110078>
    pub async fn describe_current_playlist(
        &self,
        request: crate::DescribeCurrentPlaylistRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeCurrentPlaylistResponse>> {
        let req = new_sdk_request("DescribeCurrentPlaylist", request);
        self.execute(req).await
    }

    /// HandleCurrentPlaylist 操作轮播当前播放列表。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/110077>
    pub async fn handle_current_playlist(
        &self,
        request: crate::HandleCurrentPlaylistRequest,
    ) -> SdkResult<SdkResponse<crate::HandleCurrentPlaylistResponse>> {
        let req = new_sdk_request("HandleCurrentPlaylist", request);
        self.execute(req).await
    }
}
