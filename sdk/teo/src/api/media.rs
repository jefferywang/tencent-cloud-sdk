//! 图片与视频处理相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/1552/80731>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// CreateJustInTimeTranscodeTemplate
    /// 即时转码已经提供了预置转码模板，满足大部分的需求。如果有个性化的转码需求，可以通过本接口创建自定义的转码模板，最多可创建100个自定义转码模板。 为了确保即时转码效果的一致性，避免因 EO
    /// 缓存或 M3U8 分片处理过程中的模板变更导致视频输出异常，模板在创建后不可进行修改。
    /// 即时转码详细能力了解：[EdgeOne视频即时处理功能介绍](https://cloud.tencent.com/document/product/1552/111927)。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/122116>
    pub async fn create_just_in_time_transcode_template(
        &self,
        request: crate::CreateJustInTimeTranscodeTemplateRequest,
    ) -> SdkResult<SdkResponse<crate::CreateJustInTimeTranscodeTemplateResponse>> {
        let req = new_sdk_request("CreateJustInTimeTranscodeTemplate", request);
        self.execute(req).await
    }

    /// DeleteJustInTimeTranscodeTemplates 根据站点 id 下唯一的模板标识，删除相应的即时转码模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/122115>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_just_in_time_transcode_templates(
        &self,
        request: crate::DeleteJustInTimeTranscodeTemplatesRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteJustInTimeTranscodeTemplates", request);
        self.execute_no_data(req).await
    }

    /// DescribeJustInTimeTranscodeTemplates
    /// 根据即时转码模板名字、模板类型或唯一标识，获取即时转码模板详情列表。返回结果包含符合条件的所有用户自定义模板及预置模板。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/122114>
    pub async fn describe_just_in_time_transcode_templates(
        &self,
        request: crate::DescribeJustInTimeTranscodeTemplatesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeJustInTimeTranscodeTemplatesResponse>> {
        let req = new_sdk_request("DescribeJustInTimeTranscodeTemplates", request);
        self.execute(req).await
    }
}
