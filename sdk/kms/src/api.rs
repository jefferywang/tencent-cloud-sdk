use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{
    BindCloudResourceRequest, BindCloudResourceResponse, CancelDataKeyDeletionRequest,
    CancelDataKeyDeletionResponse, Client, DeleteImportedKeyMaterialRequest,
    DeleteImportedKeyMaterialResponse, DescribeDataKeyRequest, DescribeDataKeyResponse,
    DescribeDataKeysRequest, DescribeDataKeysResponse, DisableDataKeyRequest,
    DisableDataKeyResponse, DisableDataKeysRequest, DisableDataKeysResponse, EnableDataKeyRequest,
    EnableDataKeyResponse, EnableDataKeysRequest, EnableDataKeysResponse, GenerateRandomRequest,
    GenerateRandomResponse, GetDataKeyCiphertextBlobRequest, GetDataKeyCiphertextBlobResponse,
    GetDataKeyPlaintextRequest, GetDataKeyPlaintextResponse, GetParametersForImportRequest,
    GetParametersForImportResponse, ImportDataKeyRequest, ImportDataKeyResponse,
    ImportKeyMaterialRequest, ImportKeyMaterialResponse, ListDataKeyDetailRequest,
    ListDataKeyDetailResponse, ListDataKeysRequest, ListDataKeysResponse, ListKeyDetailRequest,
    ListKeyDetailResponse, ListKeysRequest, ListKeysResponse, ReEncryptRequest, ReEncryptResponse,
    RotateKeyRequest, RotateKeyResponse, ScheduleDataKeyDeletionRequest,
    ScheduleDataKeyDeletionResponse, UnbindCloudResourceRequest, UnbindCloudResourceResponse,
    UpdateAliasRequest, UpdateAliasResponse, UpdateDataKeyDescriptionRequest,
    UpdateDataKeyDescriptionResponse, UpdateDataKeyNameRequest, UpdateDataKeyNameResponse,
    UpdateKeyDescriptionRequest, UpdateKeyDescriptionResponse, new_sdk_request,
};

impl Client {
    /// 随机数生成
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/38693>
    pub async fn generate_random(
        &self,
        request: GenerateRandomRequest,
    ) -> SdkResult<SdkResponse<GenerateRandomResponse>> {
        request.validate()?;
        let req = new_sdk_request("GenerateRandom", request);
        self.execute(req).await
    }

    /// 解绑 CMK 和云资源的关联关系
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/46917>
    pub async fn unbind_cloud_resource(
        &self,
        request: UnbindCloudResourceRequest,
    ) -> SdkResult<SdkResponse<UnbindCloudResourceResponse>> {
        let req = new_sdk_request("UnbindCloudResource", request);
        self.execute(req).await
    }

    /// 绑定密钥和云产品资源
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/46918>
    pub async fn bind_cloud_resource(
        &self,
        request: BindCloudResourceRequest,
    ) -> SdkResult<SdkResponse<BindCloudResourceResponse>> {
        let req = new_sdk_request("BindCloudResource", request);
        self.execute(req).await
    }

    /// 修改数据密钥名称
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/120148>
    pub async fn update_data_key_name(
        &self,
        request: UpdateDataKeyNameRequest,
    ) -> SdkResult<SdkResponse<UpdateDataKeyNameResponse>> {
        let req = new_sdk_request("UpdateDataKeyName", request);
        self.execute(req).await
    }

    /// 修改数据密钥描述
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/120149>
    pub async fn update_data_key_description(
        &self,
        request: UpdateDataKeyDescriptionRequest,
    ) -> SdkResult<SdkResponse<UpdateDataKeyDescriptionResponse>> {
        let req = new_sdk_request("UpdateDataKeyDescription", request);
        self.execute(req).await
    }

    /// 计划删除数据密钥
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/120150>
    pub async fn schedule_data_key_deletion(
        &self,
        request: ScheduleDataKeyDeletionRequest,
    ) -> SdkResult<SdkResponse<ScheduleDataKeyDeletionResponse>> {
        request.validate()?;
        let req = new_sdk_request("ScheduleDataKeyDeletion", request);
        self.execute(req).await
    }

    /// 获取数据密钥列表
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/120151>
    pub async fn list_data_keys(
        &self,
        request: ListDataKeysRequest,
    ) -> SdkResult<SdkResponse<ListDataKeysResponse>> {
        let req = new_sdk_request("ListDataKeys", request);
        self.execute(req).await
    }

    /// 获取数据密钥列表详情
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/120152>
    pub async fn list_data_key_detail(
        &self,
        request: ListDataKeyDetailRequest,
    ) -> SdkResult<SdkResponse<ListDataKeyDetailResponse>> {
        let req = new_sdk_request("ListDataKeyDetail", request);
        self.execute(req).await
    }

    /// 导入数据密钥
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/120153>
    pub async fn import_data_key(
        &self,
        request: ImportDataKeyRequest,
    ) -> SdkResult<SdkResponse<ImportDataKeyResponse>> {
        let req = new_sdk_request("ImportDataKey", request);
        self.execute(req).await
    }

    /// 获取数据密钥明文
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/120154>
    pub async fn get_data_key_plaintext(
        &self,
        request: GetDataKeyPlaintextRequest,
    ) -> SdkResult<SdkResponse<GetDataKeyPlaintextResponse>> {
        let req = new_sdk_request("GetDataKeyPlaintext", request);
        self.execute(req).await
    }

    /// 下载数据密钥密文
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/120155>
    pub async fn get_data_key_ciphertext_blob(
        &self,
        request: GetDataKeyCiphertextBlobRequest,
    ) -> SdkResult<SdkResponse<GetDataKeyCiphertextBlobResponse>> {
        let req = new_sdk_request("GetDataKeyCiphertextBlob", request);
        self.execute(req).await
    }

    /// 批量启用数据密钥
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/120156>
    pub async fn enable_data_keys(
        &self,
        request: EnableDataKeysRequest,
    ) -> SdkResult<SdkResponse<EnableDataKeysResponse>> {
        let req = new_sdk_request("EnableDataKeys", request);
        self.execute(req).await
    }

    /// 启用数据密钥
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/120157>
    pub async fn enable_data_key(
        &self,
        request: EnableDataKeyRequest,
    ) -> SdkResult<SdkResponse<EnableDataKeyResponse>> {
        let req = new_sdk_request("EnableDataKey", request);
        self.execute(req).await
    }

    /// 批量禁用数据密钥
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/120158>
    pub async fn disable_data_keys(
        &self,
        request: DisableDataKeysRequest,
    ) -> SdkResult<SdkResponse<DisableDataKeysResponse>> {
        let req = new_sdk_request("DisableDataKeys", request);
        self.execute(req).await
    }

    /// 禁用数据密钥
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/120159>
    pub async fn disable_data_key(
        &self,
        request: DisableDataKeyRequest,
    ) -> SdkResult<SdkResponse<DisableDataKeyResponse>> {
        let req = new_sdk_request("DisableDataKey", request);
        self.execute(req).await
    }

    /// 导入密钥材料
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/38496>
    pub async fn import_key_material(
        &self,
        request: ImportKeyMaterialRequest,
    ) -> SdkResult<SdkResponse<ImportKeyMaterialResponse>> {
        let req = new_sdk_request("ImportKeyMaterial", request);
        self.execute(req).await
    }

    /// 获取导入主密钥材料参数
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/38497>
    pub async fn get_parameters_for_import(
        &self,
        request: GetParametersForImportRequest,
    ) -> SdkResult<SdkResponse<GetParametersForImportResponse>> {
        let req = new_sdk_request("GetParametersForImport", request);
        self.execute(req).await
    }

    /// 批量获取数据密钥属性信息
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/120160>
    pub async fn describe_data_keys(
        &self,
        request: DescribeDataKeysRequest,
    ) -> SdkResult<SdkResponse<DescribeDataKeysResponse>> {
        let req = new_sdk_request("DescribeDataKeys", request);
        self.execute(req).await
    }

    /// 删除导入的密钥材料
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/38498>
    pub async fn delete_imported_key_material(
        &self,
        request: DeleteImportedKeyMaterialRequest,
    ) -> SdkResult<SdkResponse<DeleteImportedKeyMaterialResponse>> {
        let req = new_sdk_request("DeleteImportedKeyMaterial", request);
        self.execute(req).await
    }

    /// 取消计划删除数据密钥
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/120162>
    pub async fn cancel_data_key_deletion(
        &self,
        request: CancelDataKeyDeletionRequest,
    ) -> SdkResult<SdkResponse<CancelDataKeyDeletionResponse>> {
        let req = new_sdk_request("CancelDataKeyDeletion", request);
        self.execute(req).await
    }

    /// 获取数据密钥属性信息
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/120161>
    pub async fn describe_data_key(
        &self,
        request: DescribeDataKeyRequest,
    ) -> SdkResult<SdkResponse<DescribeDataKeyResponse>> {
        let req = new_sdk_request("DescribeDataKey", request);
        self.execute(req).await
    }

    /// 立即轮转指定密钥
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/135527>
    pub async fn rotate_key(
        &self,
        request: RotateKeyRequest,
    ) -> SdkResult<SdkResponse<RotateKeyResponse>> {
        let req = new_sdk_request("RotateKey", request);
        self.execute(req).await
    }

    /// 修改主密钥描述信息
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/34412>
    pub async fn update_key_description(
        &self,
        request: UpdateKeyDescriptionRequest,
    ) -> SdkResult<SdkResponse<UpdateKeyDescriptionResponse>> {
        let req = new_sdk_request("UpdateKeyDescription", request);
        self.execute(req).await
    }

    /// 修改别名
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/34413>
    pub async fn update_alias(
        &self,
        request: UpdateAliasRequest,
    ) -> SdkResult<SdkResponse<UpdateAliasResponse>> {
        request.validate()?;
        let req = new_sdk_request("UpdateAlias", request);
        self.execute(req).await
    }

    /// 密文刷新（使用目标 CMK 重新加密）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/34414>
    pub async fn re_encrypt(
        &self,
        request: ReEncryptRequest,
    ) -> SdkResult<SdkResponse<ReEncryptResponse>> {
        let req = new_sdk_request("ReEncrypt", request);
        self.execute(req).await
    }

    /// 获取主密钥 ID 列表
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/34415>
    pub async fn list_keys(
        &self,
        request: ListKeysRequest,
    ) -> SdkResult<SdkResponse<ListKeysResponse>> {
        let req = new_sdk_request("ListKeys", request);
        self.execute(req).await
    }

    /// 获取主密钥属性信息列表
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/34416>
    pub async fn list_key_detail(
        &self,
        request: ListKeyDetailRequest,
    ) -> SdkResult<SdkResponse<ListKeyDetailResponse>> {
        let req = new_sdk_request("ListKeyDetail", request);
        self.execute(req).await
    }

    /// 取消密钥归档
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/47984>
    pub async fn cancel_key_archive(
        &self,
        request: crate::CancelKeyArchiveRequest,
    ) -> SdkResult<SdkResponse<crate::CancelKeyArchiveResponse>> {
        let req = new_sdk_request("CancelKeyArchive", request);
        self.execute(req).await
    }

    /// 查询服务状态
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/34417>
    pub async fn get_service_status(
        &self,
        request: crate::GetServiceStatusRequest,
    ) -> SdkResult<SdkResponse<crate::GetServiceStatusResponse>> {
        let req = new_sdk_request("GetServiceStatus", request);
        self.execute(req).await
    }

    /// 密钥归档
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/47985>
    pub async fn archive_key(
        &self,
        request: crate::ArchiveKeyRequest,
    ) -> SdkResult<SdkResponse<crate::ArchiveKeyResponse>> {
        let req = new_sdk_request("ArchiveKey", request);
        self.execute(req).await
    }

    /// 查询密钥轮换状态
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/34418>
    pub async fn get_key_rotation_status(
        &self,
        request: crate::GetKeyRotationStatusRequest,
    ) -> SdkResult<SdkResponse<crate::GetKeyRotationStatusResponse>> {
        let req = new_sdk_request("GetKeyRotationStatus", request);
        self.execute(req).await
    }

    /// 生成数据密钥
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/34419>
    pub async fn generate_data_key(
        &self,
        request: crate::GenerateDataKeyRequest,
    ) -> SdkResult<SdkResponse<crate::GenerateDataKeyResponse>> {
        request.validate()?;
        let req = new_sdk_request("GenerateDataKey", request);
        self.execute(req).await
    }

    /// 加密（明文最大 4KB）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/34420>
    pub async fn encrypt(
        &self,
        request: crate::EncryptRequest,
    ) -> SdkResult<SdkResponse<crate::EncryptResponse>> {
        let req = new_sdk_request("Encrypt", request);
        self.execute(req).await
    }

    /// 后量子密码算法加密
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/90741>
    pub async fn post_quantum_crypto_encrypt(
        &self,
        request: crate::PostQuantumCryptoEncryptRequest,
    ) -> SdkResult<SdkResponse<crate::PostQuantumCryptoEncryptResponse>> {
        let req = new_sdk_request("PostQuantumCryptoEncrypt", request);
        self.execute(req).await
    }

    /// 批量启用主密钥
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/34421>
    pub async fn enable_keys(
        &self,
        request: crate::EnableKeysRequest,
    ) -> SdkResult<SdkResponse<crate::EnableKeysResponse>> {
        let req = new_sdk_request("EnableKeys", request);
        self.execute(req).await
    }

    /// 后量子密码算法解密
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/90742>
    pub async fn post_quantum_crypto_decrypt(
        &self,
        request: crate::PostQuantumCryptoDecryptRequest,
    ) -> SdkResult<SdkResponse<crate::PostQuantumCryptoDecryptResponse>> {
        let req = new_sdk_request("PostQuantumCryptoDecrypt", request);
        self.execute(req).await
    }

    /// 开启密钥轮换
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/34422>
    pub async fn enable_key_rotation(
        &self,
        request: crate::EnableKeyRotationRequest,
    ) -> SdkResult<SdkResponse<crate::EnableKeyRotationResponse>> {
        let req = new_sdk_request("EnableKeyRotation", request);
        self.execute(req).await
    }

    /// 启用主密钥
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/34423>
    pub async fn enable_key(
        &self,
        request: crate::EnableKeyRequest,
    ) -> SdkResult<SdkResponse<crate::EnableKeyResponse>> {
        let req = new_sdk_request("EnableKey", request);
        self.execute(req).await
    }

    /// 批量禁用主密钥
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/34424>
    pub async fn disable_keys(
        &self,
        request: crate::DisableKeysRequest,
    ) -> SdkResult<SdkResponse<crate::DisableKeysResponse>> {
        let req = new_sdk_request("DisableKeys", request);
        self.execute(req).await
    }

    /// 禁止密钥轮换
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/34425>
    pub async fn disable_key_rotation(
        &self,
        request: crate::DisableKeyRotationRequest,
    ) -> SdkResult<SdkResponse<crate::DisableKeyRotationResponse>> {
        let req = new_sdk_request("DisableKeyRotation", request);
        self.execute(req).await
    }

    /// 禁用主密钥
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/34426>
    pub async fn disable_key(
        &self,
        request: crate::DisableKeyRequest,
    ) -> SdkResult<SdkResponse<crate::DisableKeyResponse>> {
        let req = new_sdk_request("DisableKey", request);
        self.execute(req).await
    }

    /// 获取多个主密钥属性
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/34427>
    pub async fn describe_keys(
        &self,
        request: crate::DescribeKeysRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeKeysResponse>> {
        let req = new_sdk_request("DescribeKeys", request);
        self.execute(req).await
    }

    /// 获取主密钥属性
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/34428>
    pub async fn describe_key(
        &self,
        request: crate::DescribeKeyRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeKeyResponse>> {
        let req = new_sdk_request("DescribeKey", request);
        self.execute(req).await
    }

    /// 解密
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/34429>
    pub async fn decrypt(
        &self,
        request: crate::DecryptRequest,
    ) -> SdkResult<SdkResponse<crate::DecryptResponse>> {
        let req = new_sdk_request("Decrypt", request);
        self.execute(req).await
    }

    /// 创建主密钥
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/34430>
    pub async fn create_key(
        &self,
        request: crate::CreateKeyRequest,
    ) -> SdkResult<SdkResponse<crate::CreateKeyResponse>> {
        request.validate()?;
        let req = new_sdk_request("CreateKey", request);
        self.execute(req).await
    }

    /// CMK 计划删除
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/35985>
    pub async fn schedule_key_deletion(
        &self,
        request: crate::ScheduleKeyDeletionRequest,
    ) -> SdkResult<SdkResponse<crate::ScheduleKeyDeletionResponse>> {
        request.validate()?;
        let req = new_sdk_request("ScheduleKeyDeletion", request);
        self.execute(req).await
    }

    /// 取消 CMK 计划删除
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/35986>
    pub async fn cancel_key_deletion(
        &self,
        request: crate::CancelKeyDeletionRequest,
    ) -> SdkResult<SdkResponse<crate::CancelKeyDeletionResponse>> {
        let req = new_sdk_request("CancelKeyDeletion", request);
        self.execute(req).await
    }

    /// 列出当前地域支持的加密方式
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/42143>
    pub async fn list_algorithms(
        &self,
        request: crate::ListAlgorithmsRequest,
    ) -> SdkResult<SdkResponse<crate::ListAlgorithmsResponse>> {
        let req = new_sdk_request("ListAlgorithms", request);
        self.execute(req).await
    }

    /// 获取可提供 KMS 服务的地域列表
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/47795>
    pub async fn get_regions(
        &self,
        request: crate::GetRegionsRequest,
    ) -> SdkResult<SdkResponse<crate::GetRegionsResponse>> {
        let req = new_sdk_request("GetRegions", request);
        self.execute(req).await
    }

    /// 使用非对称密钥验签
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/52064>
    pub async fn verify_by_asymmetric_key(
        &self,
        request: crate::VerifyByAsymmetricKeyRequest,
    ) -> SdkResult<SdkResponse<crate::VerifyByAsymmetricKeyResponse>> {
        let req = new_sdk_request("VerifyByAsymmetricKey", request);
        self.execute(req).await
    }

    /// 非对称密钥签名
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/52065>
    pub async fn sign_by_asymmetric_key(
        &self,
        request: crate::SignByAsymmetricKeyRequest,
    ) -> SdkResult<SdkResponse<crate::SignByAsymmetricKeyResponse>> {
        let req = new_sdk_request("SignByAsymmetricKey", request);
        self.execute(req).await
    }

    /// 后量子密码算法验签
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/90739>
    pub async fn post_quantum_crypto_verify(
        &self,
        request: crate::PostQuantumCryptoVerifyRequest,
    ) -> SdkResult<SdkResponse<crate::PostQuantumCryptoVerifyResponse>> {
        let req = new_sdk_request("PostQuantumCryptoVerify", request);
        self.execute(req).await
    }

    /// 后量子密码算法签名
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/90740>
    pub async fn post_quantum_crypto_sign(
        &self,
        request: crate::PostQuantumCryptoSignRequest,
    ) -> SdkResult<SdkResponse<crate::PostQuantumCryptoSignResponse>> {
        let req = new_sdk_request("PostQuantumCryptoSign", request);
        self.execute(req).await
    }

    /// 获取非对称密钥公钥
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/42140>
    pub async fn get_public_key(
        &self,
        request: crate::GetPublicKeyRequest,
    ) -> SdkResult<SdkResponse<crate::GetPublicKeyResponse>> {
        let req = new_sdk_request("GetPublicKey", request);
        self.execute(req).await
    }

    /// SM2 非对称解密
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/42141>
    pub async fn asymmetric_sm2_decrypt(
        &self,
        request: crate::AsymmetricSm2DecryptRequest,
    ) -> SdkResult<SdkResponse<crate::AsymmetricSm2DecryptResponse>> {
        let req = new_sdk_request("AsymmetricSm2Decrypt", request);
        self.execute(req).await
    }

    /// RSA 非对称解密
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/42142>
    pub async fn asymmetric_rsa_decrypt(
        &self,
        request: crate::AsymmetricRsaDecryptRequest,
    ) -> SdkResult<SdkResponse<crate::AsymmetricRsaDecryptResponse>> {
        let req = new_sdk_request("AsymmetricRsaDecrypt", request);
        self.execute(req).await
    }

    /// 使用白盒密钥加密
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/43433>
    pub async fn encrypt_by_white_box(
        &self,
        request: crate::EncryptByWhiteBoxRequest,
    ) -> SdkResult<SdkResponse<crate::EncryptByWhiteBoxResponse>> {
        let req = new_sdk_request("EncryptByWhiteBox", request);
        self.execute(req).await
    }

    /// 批量启用白盒密钥
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/43434>
    pub async fn enable_white_box_keys(
        &self,
        request: crate::EnableWhiteBoxKeysRequest,
    ) -> SdkResult<SdkResponse<crate::EnableWhiteBoxKeysResponse>> {
        let req = new_sdk_request("EnableWhiteBoxKeys", request);
        self.execute(req).await
    }

    /// 启用白盒密钥
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/43435>
    pub async fn enable_white_box_key(
        &self,
        request: crate::EnableWhiteBoxKeyRequest,
    ) -> SdkResult<SdkResponse<crate::EnableWhiteBoxKeyResponse>> {
        let req = new_sdk_request("EnableWhiteBoxKey", request);
        self.execute(req).await
    }

    /// 批量禁用白盒密钥
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/43436>
    pub async fn disable_white_box_keys(
        &self,
        request: crate::DisableWhiteBoxKeysRequest,
    ) -> SdkResult<SdkResponse<crate::DisableWhiteBoxKeysResponse>> {
        let req = new_sdk_request("DisableWhiteBoxKeys", request);
        self.execute(req).await
    }

    /// 禁用白盒密钥
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/43437>
    pub async fn disable_white_box_key(
        &self,
        request: crate::DisableWhiteBoxKeyRequest,
    ) -> SdkResult<SdkResponse<crate::DisableWhiteBoxKeyResponse>> {
        let req = new_sdk_request("DisableWhiteBoxKey", request);
        self.execute(req).await
    }

    /// 获取白盒密钥服务状态
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/43438>
    pub async fn describe_white_box_service_status(
        &self,
        request: crate::DescribeWhiteBoxServiceStatusRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeWhiteBoxServiceStatusResponse>> {
        let req = new_sdk_request("DescribeWhiteBoxServiceStatus", request);
        self.execute(req).await
    }

    /// 获取白盒密钥列表
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/43439>
    pub async fn describe_white_box_key_details(
        &self,
        request: crate::DescribeWhiteBoxKeyDetailsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeWhiteBoxKeyDetailsResponse>> {
        let req = new_sdk_request("DescribeWhiteBoxKeyDetails", request);
        self.execute(req).await
    }

    /// 展示白盒密钥信息
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/43440>
    pub async fn describe_white_box_key(
        &self,
        request: crate::DescribeWhiteBoxKeyRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeWhiteBoxKeyResponse>> {
        let req = new_sdk_request("DescribeWhiteBoxKey", request);
        self.execute(req).await
    }

    /// 获取白盒解密密钥
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/43441>
    pub async fn describe_white_box_decrypt_key(
        &self,
        request: crate::DescribeWhiteBoxDecryptKeyRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeWhiteBoxDecryptKeyResponse>> {
        let req = new_sdk_request("DescribeWhiteBoxDecryptKey", request);
        self.execute(req).await
    }

    /// 删除白盒密钥（须先禁用）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/43442>
    pub async fn delete_white_box_key(
        &self,
        request: crate::DeleteWhiteBoxKeyRequest,
    ) -> SdkResult<SdkResponse<crate::DeleteWhiteBoxKeyResponse>> {
        let req = new_sdk_request("DeleteWhiteBoxKey", request);
        self.execute(req).await
    }

    /// 创建白盒密钥
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/43443>
    pub async fn create_white_box_key(
        &self,
        request: crate::CreateWhiteBoxKeyRequest,
    ) -> SdkResult<SdkResponse<crate::CreateWhiteBoxKeyResponse>> {
        request.validate()?;
        let req = new_sdk_request("CreateWhiteBoxKey", request);
        self.execute(req).await
    }

    /// 覆盖白盒密钥设备指纹
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/45805>
    pub async fn overwrite_white_box_device_fingerprints(
        &self,
        request: crate::OverwriteWhiteBoxDeviceFingerprintsRequest,
    ) -> SdkResult<SdkResponse<crate::OverwriteWhiteBoxDeviceFingerprintsResponse>> {
        let req = new_sdk_request("OverwriteWhiteBoxDeviceFingerprints", request);
        self.execute(req).await
    }

    /// 获取白盒密钥设备指纹列表
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/45806>
    pub async fn describe_white_box_device_fingerprints(
        &self,
        request: crate::DescribeWhiteBoxDeviceFingerprintsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeWhiteBoxDeviceFingerprintsResponse>> {
        let req = new_sdk_request("DescribeWhiteBoxDeviceFingerprints", request);
        self.execute(req).await
    }

    /// 创建 KMS 实例（购买开通服务）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/573/140190>
    pub async fn create_kms_instance(
        &self,
        request: crate::CreateKmsInstanceRequest,
    ) -> SdkResult<SdkResponse<crate::CreateKmsInstanceResponse>> {
        let req = new_sdk_request("CreateKmsInstance", request);
        self.execute(req).await
    }
}
