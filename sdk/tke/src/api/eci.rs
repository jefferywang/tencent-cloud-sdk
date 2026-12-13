//! 弹性容器实例相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/457/31853>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// CreateEKSContainerInstances 创建容器实例
    /// 官方文档：<https://cloud.tencent.com/document/product/457/61665>
    pub async fn create_eks_container_instances(
        &self,
        request: crate::CreateEKSContainerInstancesRequest,
    ) -> SdkResult<SdkResponse<crate::CreateEKSContainerInstancesResponse>> {
        let req = new_sdk_request("CreateEKSContainerInstances", request);
        self.execute(req).await
    }

    /// CreateImageCache 创建镜像缓存的接口。创建过程中，请勿删除EKSCI实例和云盘，否则镜像缓存将创建失败。
    /// 官方文档：<https://cloud.tencent.com/document/product/457/70861>
    pub async fn create_image_cache(
        &self,
        request: crate::CreateImageCacheRequest,
    ) -> SdkResult<SdkResponse<crate::CreateImageCacheResponse>> {
        let req = new_sdk_request("CreateImageCache", request);
        self.execute(req).await
    }

    /// DeleteEKSContainerInstances 删除容器实例，可批量删除
    /// 官方文档：<https://cloud.tencent.com/document/product/457/61664>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_eks_container_instances(
        &self,
        request: crate::DeleteEKSContainerInstancesRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteEKSContainerInstances", request);
        self.execute_no_data(req).await
    }

    /// DeleteImageCaches 批量删除镜像缓存
    /// 官方文档：<https://cloud.tencent.com/document/product/457/70860>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_image_caches(
        &self,
        request: crate::DeleteImageCachesRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteImageCaches", request);
        self.execute_no_data(req).await
    }

    /// DescribeEKSContainerInstanceEvent 查询容器实例的事件
    /// 官方文档：<https://cloud.tencent.com/document/product/457/61663>
    pub async fn describe_eks_container_instance_event(
        &self,
        request: crate::DescribeEKSContainerInstanceEventRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeEKSContainerInstanceEventResponse>> {
        let req = new_sdk_request("DescribeEKSContainerInstanceEvent", request);
        self.execute(req).await
    }

    /// DescribeEKSContainerInstanceRegions 查询容器实例支持的地域
    /// 官方文档：<https://cloud.tencent.com/document/product/457/61419>
    pub async fn describe_eks_container_instance_regions(
        &self,
        request: crate::DescribeEKSContainerInstanceRegionsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeEKSContainerInstanceRegionsResponse>> {
        let req = new_sdk_request("DescribeEKSContainerInstanceRegions", request);
        self.execute(req).await
    }

    /// DescribeEKSContainerInstances 查询容器实例
    /// 官方文档：<https://cloud.tencent.com/document/product/457/61662>
    pub async fn describe_eks_container_instances(
        &self,
        request: crate::DescribeEKSContainerInstancesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeEKSContainerInstancesResponse>> {
        let req = new_sdk_request("DescribeEKSContainerInstances", request);
        self.execute(req).await
    }

    /// DescribeEksContainerInstanceLog 查询容器实例中容器日志
    /// 官方文档：<https://cloud.tencent.com/document/product/457/61661>
    pub async fn describe_eks_container_instance_log(
        &self,
        request: crate::DescribeEksContainerInstanceLogRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeEksContainerInstanceLogResponse>> {
        let req = new_sdk_request("DescribeEksContainerInstanceLog", request);
        self.execute(req).await
    }

    /// DescribeImageCaches 查询镜像缓存信息接口
    /// 官方文档：<https://cloud.tencent.com/document/product/457/70859>
    pub async fn describe_image_caches(
        &self,
        request: crate::DescribeImageCachesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeImageCachesResponse>> {
        let req = new_sdk_request("DescribeImageCaches", request);
        self.execute(req).await
    }

    /// GetMostSuitableImageCache 根据镜像列表，查询匹配的镜像缓存
    /// 官方文档：<https://cloud.tencent.com/document/product/457/70858>
    pub async fn get_most_suitable_image_cache(
        &self,
        request: crate::GetMostSuitableImageCacheRequest,
    ) -> SdkResult<SdkResponse<crate::GetMostSuitableImageCacheResponse>> {
        let req = new_sdk_request("GetMostSuitableImageCache", request);
        self.execute(req).await
    }

    /// RestartEKSContainerInstances 重启弹性容器实例，支持批量操作
    /// 官方文档：<https://cloud.tencent.com/document/product/457/61660>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn restart_eks_container_instances(
        &self,
        request: crate::RestartEKSContainerInstancesRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("RestartEKSContainerInstances", request);
        self.execute_no_data(req).await
    }

    /// UpdateEKSContainerInstance 更新容器实例
    /// 官方文档：<https://cloud.tencent.com/document/product/457/61659>
    pub async fn update_eks_container_instance(
        &self,
        request: crate::UpdateEKSContainerInstanceRequest,
    ) -> SdkResult<SdkResponse<crate::UpdateEKSContainerInstanceResponse>> {
        let req = new_sdk_request("UpdateEKSContainerInstance", request);
        self.execute(req).await
    }

    /// UpdateImageCache 更新镜像缓存接口
    /// 官方文档：<https://cloud.tencent.com/document/product/457/70857>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn update_image_cache(
        &self,
        request: crate::UpdateImageCacheRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("UpdateImageCache", request);
        self.execute_no_data(req).await
    }
}
