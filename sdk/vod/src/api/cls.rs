//! 实时日志相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/266/31753>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// CreateCLSLogset 创建日志集。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/102922>
    pub async fn create_cls_logset(
        &self,
        request: crate::CreateCLSLogsetRequest,
    ) -> SdkResult<SdkResponse<crate::CreateCLSLogsetResponse>> {
        let req = new_sdk_request("CreateCLSLogset", request);
        self.execute(req).await
    }

    /// CreateCLSTopic 创建日志主题。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/102921>
    pub async fn create_cls_topic(
        &self,
        request: crate::CreateCLSTopicRequest,
    ) -> SdkResult<SdkResponse<crate::CreateCLSTopicResponse>> {
        let req = new_sdk_request("CreateCLSTopic", request);
        self.execute(req).await
    }

    /// DeleteCLSTopic 删除日志主题。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/102920>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_cls_topic(
        &self,
        request: crate::DeleteCLSTopicRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteCLSTopic", request);
        self.execute_no_data(req).await
    }

    /// DescribeCLSLogsets 查询日志集列表。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/102919>
    pub async fn describe_cls_logsets(
        &self,
        request: crate::DescribeCLSLogsetsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeCLSLogsetsResponse>> {
        let req = new_sdk_request("DescribeCLSLogsets", request);
        self.execute(req).await
    }

    /// DescribeCLSPushTargets 查询日志投递目标。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/102918>
    pub async fn describe_cls_push_targets(
        &self,
        request: crate::DescribeCLSPushTargetsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeCLSPushTargetsResponse>> {
        let req = new_sdk_request("DescribeCLSPushTargets", request);
        self.execute(req).await
    }

    /// DescribeCLSTopics 查询日志主题列表。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/102917>
    pub async fn describe_cls_topics(
        &self,
        request: crate::DescribeCLSTopicsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeCLSTopicsResponse>> {
        let req = new_sdk_request("DescribeCLSTopics", request);
        self.execute(req).await
    }

    /// SetCLSPushTarget 设置日志投递目标。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/102916>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn set_cls_push_target(
        &self,
        request: crate::SetCLSPushTargetRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("SetCLSPushTarget", request);
        self.execute_no_data(req).await
    }
}
