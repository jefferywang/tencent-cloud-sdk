//! 密钥相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/213/15689>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// AssociateInstancesKeyPairs 本接口 (AssociateInstancesKeyPairs) 用于将密钥绑定到实例上。 仅支持对 `Linux`
    /// 操作系统实例进行绑定操作。 非强制关机场景下，仅支持对
    /// [STOPPED](https://cloud.tencent.com/document/product/213/15753#InstanceStatus) 状态实例进行绑定操作。
    /// 强制关机场景下，先执行强制关机，再绑定密钥；如实例原状态为
    /// [RUNNING](https://cloud.tencent.com/document/product/213/15753#InstanceStatus)，绑定完成后实例会自动开机。
    /// 将密钥的公钥写入到实例的`SSH`配置当中，用户就可以通过该密钥的私钥来登录实例。 如果实例原来绑定过密钥，那么原来的密钥将失效。 如果实例原来是通过密码登录，绑定密钥后无法使用密码登录。
    /// 支持批量操作。每次请求批量实例的上限为100。如果批量实例存在不允许操作的实例，操作会以特定错误码返回。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/15698>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn associate_instances_key_pairs(
        &self,
        request: crate::AssociateInstancesKeyPairsRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("AssociateInstancesKeyPairs", request);
        self.execute_no_data(req).await
    }

    /// CreateKeyPair 本接口 (CreateKeyPair) 用于创建一个 `OpenSSH RSA` 密钥对，可以用于登录 `Linux` 实例。
    /// 开发者只需指定密钥对名称，即可由系统自动创建密钥对，并返回所生成的密钥对的 `ID` 及其公钥、私钥的内容。 密钥对名称不能和已经存在的密钥对的名称重复。 私钥的内容可以保存到文件中作为
    /// `SSH` 的一种认证方式。 腾讯云不会保存用户的私钥，请妥善保管。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/15702>
    pub async fn create_key_pair(
        &self,
        request: crate::CreateKeyPairRequest,
    ) -> SdkResult<SdkResponse<crate::CreateKeyPairResponse>> {
        let req = new_sdk_request("CreateKeyPair", request);
        self.execute(req).await
    }

    /// DeleteKeyPairs 本接口 (DeleteKeyPairs) 用于删除已在腾讯云托管的密钥对。 可以同时删除多个密钥对。
    /// 不能删除已被实例或镜像引用的密钥对，所以需要独立判断是否所有密钥对都被成功删除。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/15700>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_key_pairs(
        &self,
        request: crate::DeleteKeyPairsRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteKeyPairs", request);
        self.execute_no_data(req).await
    }

    /// DescribeKeyPairs 本接口 (DescribeKeyPairs) 用于查询密钥对信息。
    /// 密钥对是通过一种算法生成的一对密钥，在生成的密钥对中，一个向外界公开，称为公钥；另一个用户自己保留，称为私钥。密钥对的公钥内容可以通过这个接口查询，但私钥内容系统不保留。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/15699>
    pub async fn describe_key_pairs(
        &self,
        request: crate::DescribeKeyPairsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeKeyPairsResponse>> {
        let req = new_sdk_request("DescribeKeyPairs", request);
        self.execute(req).await
    }

    /// DisassociateInstancesKeyPairs 本接口 (DisassociateInstancesKeyPairs) 用于解除实例的密钥绑定关系。 仅支持对 Linux
    /// 操作系统实例进行解绑操作。 非强制关机场景下，仅支持对
    /// [STOPPED](https://cloud.tencent.com/document/product/213/15753#InstanceStatus) 状态实例进行解绑操作。
    /// 强制关机场景下，先执行强制关机，再解绑密钥；如实例原状态为
    /// [RUNNING](https://cloud.tencent.com/document/product/213/15753#InstanceStatus)，解绑完成后实例会自动开机。
    /// 解绑密钥后，实例可以通过原来设置的密码登录。 如果原来没有设置密码，解绑后将无法使用 `SSH` 登录。可以调用
    /// [ResetInstancesPassword](https://cloud.tencent.com/document/api/213/15736) 接口来设置登录密码。
    /// 支持批量操作。每次请求批量实例的上限为100。如果批量实例存在不允许操作的实例，操作会以特定错误码返回。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/15697>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn disassociate_instances_key_pairs(
        &self,
        request: crate::DisassociateInstancesKeyPairsRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DisassociateInstancesKeyPairs", request);
        self.execute_no_data(req).await
    }

    /// ImportKeyPair 本接口 (ImportKeyPair) 用于导入密钥对。
    /// 本接口的功能是将密钥对导入到用户账户，并不会自动绑定到实例。如需绑定可以使用[AssociateInstancesKeyPairs](https://cloud.tencent.com/document/product/213/15698)接口。
    /// 需指定密钥对名称以及该密钥对的公钥文本。 如果用户只有私钥，可以通过 `SSL` 工具将私钥转换成公钥后再导入。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/15703>
    pub async fn import_key_pair(
        &self,
        request: crate::ImportKeyPairRequest,
    ) -> SdkResult<SdkResponse<crate::ImportKeyPairResponse>> {
        let req = new_sdk_request("ImportKeyPair", request);
        self.execute(req).await
    }

    /// ModifyKeyPairAttribute 本接口 (ModifyKeyPairAttribute) 用于修改密钥对属性。 修改密钥对ID所指定的密钥对的名称和描述信息。
    /// 密钥对名称不能和已经存在的密钥对的名称重复。 密钥对ID是密钥对的唯一标识，不可修改。 密钥对名称和描述信息必须指定其中之一，也支持同时指定。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/15701>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_key_pair_attribute(
        &self,
        request: crate::ModifyKeyPairAttributeRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyKeyPairAttribute", request);
        self.execute_no_data(req).await
    }
}
