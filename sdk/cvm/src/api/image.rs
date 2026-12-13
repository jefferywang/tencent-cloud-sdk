//! 镜像相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/213/15689>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// ConvertOperatingSystems 本接口(ConvertOperatingSystems)用于转换实例的操作系统，仅支持源操作系统为 CentOS 7、CentOS 8 的实例。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/110841>
    pub async fn convert_operating_systems(
        &self,
        request: crate::ConvertOperatingSystemsRequest,
    ) -> SdkResult<SdkResponse<crate::ConvertOperatingSystemsResponse>> {
        let req = new_sdk_request("ConvertOperatingSystems", request);
        self.execute(req).await
    }

    /// CreateImage 本接口(CreateImage)用于将实例的系统盘制作为新镜像，创建后的镜像可以用于创建实例。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/16726>
    pub async fn create_image(
        &self,
        request: crate::CreateImageRequest,
    ) -> SdkResult<SdkResponse<crate::CreateImageResponse>> {
        let req = new_sdk_request("CreateImage", request);
        self.execute(req).await
    }

    /// DeleteImages 本接口（DeleteImages）用于删除一个或多个镜像。 当[镜像状态](https://cloud.tencent.com/document/product/213/15753#Image) 为&#96;创建中&#96;、&#96;复制中&#96;、&#96;导入中&#96;时,
    /// 不允许删除。镜像状态可以通过[DescribeImages](https://cloud.tencent.com/document/api/213/9418)获取。 被共享的镜像，需要先取消共享关系，才能删除。 每个地域最多只支持创建500个自定义镜像，删除镜像可以释放账户的配额。
    /// 当镜像正在被其它账户分享时，不允许删除。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/15716>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_images(
        &self,
        request: crate::DeleteImagesRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteImages", request);
        self.execute_no_data(req).await
    }

    /// DescribeImageFromFamily 本接口(DescribeImageFromFamily) 用于查看镜像族内可用镜像信息。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/111405>
    pub async fn describe_image_from_family(
        &self,
        request: crate::DescribeImageFromFamilyRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeImageFromFamilyResponse>> {
        let req = new_sdk_request("DescribeImageFromFamily", request);
        self.execute(req).await
    }

    /// DescribeImageQuota 本接口(DescribeImageQuota)用于查询用户账号的镜像配额。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/15719>
    pub async fn describe_image_quota(
        &self,
        request: crate::DescribeImageQuotaRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeImageQuotaResponse>> {
        let req = new_sdk_request("DescribeImageQuota", request);
        self.execute(req).await
    }

    /// DescribeImageSharePermission 本接口（DescribeImageSharePermission）用于查询镜像分享信息。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/15712>
    pub async fn describe_image_share_permission(
        &self,
        request: crate::DescribeImageSharePermissionRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeImageSharePermissionResponse>> {
        let req = new_sdk_request("DescribeImageSharePermission", request);
        self.execute(req).await
    }

    /// DescribeImages 本接口(DescribeImages) 用于查看镜像列表。 可以通过指定镜像ID来查询指定镜像的详细信息，或通过设定过滤器来查询满足过滤条件的镜像的详细信息。
    /// 指定偏移(Offset)和限制(Limit)来选择结果中的一部分，默认返回满足条件的前20个镜像信息。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/15715>
    pub async fn describe_images(
        &self,
        request: crate::DescribeImagesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeImagesResponse>> {
        let req = new_sdk_request("DescribeImages", request);
        self.execute(req).await
    }

    /// DescribeImportImageOs 查看可以导入的镜像操作系统信息。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/15718>
    pub async fn describe_import_image_os(
        &self,
        request: crate::DescribeImportImageOsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeImportImageOsResponse>> {
        let req = new_sdk_request("DescribeImportImageOs", request);
        self.execute(req).await
    }

    /// ExportImages 提供导出自定义镜像到指定COS存储桶的能力
    /// 官方文档：<https://cloud.tencent.com/document/product/213/73474>
    pub async fn export_images(
        &self,
        request: crate::ExportImagesRequest,
    ) -> SdkResult<SdkResponse<crate::ExportImagesResponse>> {
        let req = new_sdk_request("ExportImages", request);
        self.execute(req).await
    }

    /// ImportImage 本接口(ImportImage)用于导入镜像，导入后的镜像可用于创建实例。目前支持RAW、VHD、QCOW2、VMDK镜像格式。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/15717>
    pub async fn import_image(
        &self,
        request: crate::ImportImageRequest,
    ) -> SdkResult<SdkResponse<crate::ImportImageResponse>> {
        let req = new_sdk_request("ImportImage", request);
        self.execute(req).await
    }

    /// ModifyImageAttribute 本接口（ModifyImageAttribute）用于修改镜像属性。 已分享的镜像无法修改属性。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/15713>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_image_attribute(
        &self,
        request: crate::ModifyImageAttributeRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyImageAttribute", request);
        self.execute_no_data(req).await
    }

    /// ModifyImageSharePermission 本接口（ModifyImageSharePermission）用于修改镜像共享信息。 共享镜像后，被共享账户可以通过该镜像创建实例。
    /// 每个自定义镜像最多可共享给500个账户。 共享镜像无法更改名称，描述，仅可用于创建实例。 只支持共享到对方账户相同地域。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/15710>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_image_share_permission(
        &self,
        request: crate::ModifyImageSharePermissionRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyImageSharePermission", request);
        self.execute_no_data(req).await
    }

    /// SyncImages 本接口（SyncImages）用于将自定义镜像同步到其它地区。 该接口每次调用只支持同步一个镜像。 该接口支持自定义镜像向多个地域同步。
    /// 共享镜像仅支持同步为源地域（单个）的自定义镜像。 自定义镜像仅支持同步为源地域（单个）的加密自定义镜像。 单个账号在每个地域最多支持存在500个自定义镜像。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/15711>
    pub async fn sync_images(
        &self,
        request: crate::SyncImagesRequest,
    ) -> SdkResult<SdkResponse<crate::SyncImagesResponse>> {
        let req = new_sdk_request("SyncImages", request);
        self.execute(req).await
    }
}
