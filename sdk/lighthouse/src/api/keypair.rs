//! 密钥相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/1207/47579>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// AssociateInstancesKeyPairs 本接口（AssociateInstancesKeyPairs）用于绑定用户指定密钥对到实例。 只支持 \[RUNNING,
    /// STOPPED\] 状态的 LINUX_UNIX 操作系统的实例。处于 RUNNING 状态的实例会强制关机，然后绑定。 将密钥的公钥写入到实例的 SSH
    /// 配置当中，用户就可以通过该密钥的私钥来登录实例。 如果实例原来绑定过密钥，那么原来的密钥将失效。 如果实例原来是通过密码登录，绑定密钥后无法使用密码登录。
    /// 支持批量操作。每次请求批量实例的上限为 100。如果批量实例存在不允许操作的实例，操作会以特定错误码返回。 本接口为异步接口，请求发送成功后会返回一个
    /// RequestId，此时操作并未立即完成。实例操作结果可以通过调用 DescribeInstances
    /// 接口查询，如果实例的最新操作状态（LatestOperationState）为“SUCCESS”，则代表操作成功。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/55544>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn associate_instances_key_pairs(
        &self,
        request: crate::AssociateInstancesKeyPairsRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("AssociateInstancesKeyPairs", request);
        self.execute_no_data(req).await
    }

    /// CreateKeyPair 本接口（CreateKeyPair）用于创建一个密钥对。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/55543>
    pub async fn create_key_pair(
        &self,
        request: crate::CreateKeyPairRequest,
    ) -> SdkResult<SdkResponse<crate::CreateKeyPairResponse>> {
        let req = new_sdk_request("CreateKeyPair", request);
        self.execute(req).await
    }

    /// DeleteKeyPairs 本接口（DeleteKeyPairs）用于删除密钥对。 – 不能删除已被实例或镜像引用的密钥对，删除之前需要确保没有被任何实例和镜像引用。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/55542>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_key_pairs(
        &self,
        request: crate::DeleteKeyPairsRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteKeyPairs", request);
        self.execute_no_data(req).await
    }

    /// DescribeKeyPairs 本接口 (DescribeKeyPairs) 用于查询用户密钥对信息。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/55540>
    pub async fn describe_key_pairs(
        &self,
        request: crate::DescribeKeyPairsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeKeyPairsResponse>> {
        let req = new_sdk_request("DescribeKeyPairs", request);
        self.execute(req).await
    }

    /// DisassociateInstancesKeyPairs 本接口（DisassociateInstancesKeyPairs）用于解除实例与指定密钥对的绑定关系。 只支持
    /// \[RUNNING, STOPPED\] 状态的 LINUX_UNIX 操作系统的实例。处于 RUNNING 状态的实例会强制关机，然后解绑。 解绑密钥后，实例可以通过原来设置的密码登录。
    /// 如果原来没有设置密码，解绑后将无法使用 SSH 登录。可以调用 ResetInstancesPassword 接口来设置登录密码。 支持批量操作。每次请求批量实例的上限为 100。
    /// 本接口为异步接口，请求发送成功后会返回一个 RequestId，此时操作并未立即完成。实例操作结果可以通过调用 DescribeInstances
    /// 接口查询，如果实例的最新操作状态（LatestOperationState）为“SUCCESS”，则代表操作成功。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/55539>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn disassociate_instances_key_pairs(
        &self,
        request: crate::DisassociateInstancesKeyPairsRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DisassociateInstancesKeyPairs", request);
        self.execute_no_data(req).await
    }

    /// ImportKeyPair 本接口（ImportKeyPair）用于导入用户指定密钥对。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/55538>
    pub async fn import_key_pair(
        &self,
        request: crate::ImportKeyPairRequest,
    ) -> SdkResult<SdkResponse<crate::ImportKeyPairResponse>> {
        let req = new_sdk_request("ImportKeyPair", request);
        self.execute(req).await
    }
}
