//! 媒体管理相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/266/31753>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// DeleteMedia 删除媒体及其对应的视频处理文件（原始文件、如转码视频、雪碧图、截图、微信发布视频等）。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/31764>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_media(
        &self,
        request: crate::DeleteMediaRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteMedia", request);
        self.execute_no_data(req).await
    }

    /// DescribeMediaInfos 获取多个媒体文件的多种信息，包括基础信息、元信息、转码结果、截图、审核信息等。可以指定回包只返回部分信息。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/31763>
    pub async fn describe_media_infos(
        &self,
        request: crate::DescribeMediaInfosRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeMediaInfosResponse>> {
        let req = new_sdk_request("DescribeMediaInfos", request);
        self.execute(req).await
    }

    /// ModifyMediaInfo 修改媒体文件的属性，包括分类、名称、描述、标签、过期时间、打点信息、视频封面、字幕信息等。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/31762>
    pub async fn modify_media_info(
        &self,
        request: crate::ModifyMediaInfoRequest,
    ) -> SdkResult<SdkResponse<crate::ModifyMediaInfoResponse>> {
        let req = new_sdk_request("ModifyMediaInfo", request);
        self.execute(req).await
    }

    /// SearchMedia 搜索媒体信息，支持多种条件筛选，以及支持对返回结果排序、过滤等功能。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/31813>
    pub async fn search_media(
        &self,
        request: crate::SearchMediaRequest,
    ) -> SdkResult<SdkResponse<crate::SearchMediaResponse>> {
        let req = new_sdk_request("SearchMedia", request);
        self.execute(req).await
    }

    /// ForbidMediaDistribution 禁播或解禁媒体。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/40636>
    pub async fn forbid_media_distribution(
        &self,
        request: crate::ForbidMediaDistributionRequest,
    ) -> SdkResult<SdkResponse<crate::ForbidMediaDistributionResponse>> {
        let req = new_sdk_request("ForbidMediaDistribution", request);
        self.execute(req).await
    }

    /// ModifyMediaStorageClass 修改媒体文件存储类型。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/70862>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_media_storage_class(
        &self,
        request: crate::ModifyMediaStorageClassRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyMediaStorageClass", request);
        self.execute_no_data(req).await
    }

    /// RestoreMedia 解冻媒体文件。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/75728>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn restore_media(
        &self,
        request: crate::RestoreMediaRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("RestoreMedia", request);
        self.execute_no_data(req).await
    }

    /// CreateKnowledgeBase 创建知识库。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/135377>
    pub async fn create_knowledge_base(
        &self,
        request: crate::CreateKnowledgeBaseRequest,
    ) -> SdkResult<SdkResponse<crate::CreateKnowledgeBaseResponse>> {
        let req = new_sdk_request("CreateKnowledgeBase", request);
        self.execute(req).await
    }

    /// DeleteKnowledgeBase 删除知识库。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/135376>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_knowledge_base(
        &self,
        request: crate::DeleteKnowledgeBaseRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteKnowledgeBase", request);
        self.execute_no_data(req).await
    }

    /// DescribeKnowledgeBases 查询知识库列表。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/135375>
    pub async fn describe_knowledge_bases(
        &self,
        request: crate::DescribeKnowledgeBasesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeKnowledgeBasesResponse>> {
        let req = new_sdk_request("DescribeKnowledgeBases", request);
        self.execute(req).await
    }

    /// ImportMediaKnowledge 导入媒体到知识库。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/126286>
    pub async fn import_media_knowledge(
        &self,
        request: crate::ImportMediaKnowledgeRequest,
    ) -> SdkResult<SdkResponse<crate::ImportMediaKnowledgeResponse>> {
        let req = new_sdk_request("ImportMediaKnowledge", request);
        self.execute(req).await
    }

    /// ListFiles 列出子应用内的文件。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/127690>
    pub async fn list_files(
        &self,
        request: crate::ListFilesRequest,
    ) -> SdkResult<SdkResponse<crate::ListFilesResponse>> {
        let req = new_sdk_request("ListFiles", request);
        self.execute(req).await
    }

    /// ModifyKnowledgeBase 修改知识库。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/135374>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_knowledge_base(
        &self,
        request: crate::ModifyKnowledgeBaseRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyKnowledgeBase", request);
        self.execute_no_data(req).await
    }

    /// SearchMediaBySemantics 按语义搜索媒体。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/126287>
    pub async fn search_media_by_semantics(
        &self,
        request: crate::SearchMediaBySemanticsRequest,
    ) -> SdkResult<SdkResponse<crate::SearchMediaBySemanticsResponse>> {
        let req = new_sdk_request("SearchMediaBySemantics", request);
        self.execute(req).await
    }
}
