use bon::Builder;
use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Serialize, Serializer};
use tencent_cloud_cam::Policy;
use tencent_cloud_common::Credential;

fn serialize_policy_url_encoded<S: Serializer>(
    policy: &Policy,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    let encoded = policy.to_url_encoded().map_err(serde::ser::Error::custom)?;
    serializer.serialize_str(&encoded)
}

fn serialize_option_policy_url_encoded<S: Serializer>(
    policy: &Option<Policy>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    match policy {
        Some(p) => serialize_policy_url_encoded(p, serializer),
        None => serializer.serialize_none(),
    }
}

/// 获取当前调用者身份信息返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/1312/66098>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct GetCallerIdentityResponse {
    /// 当前调用者 ARN。示例值：`"qcs::sts:1000262***:federated-user/1000261***"`
    pub arn: String,

    /// 当前调用者所属主账号 Uin。示例值：`"1000262***"`
    pub account_id: String,

    /// 身份标识：
    /// 1. 调用者是云账号时，返回当前账号 Uin；
    /// 2. 调用者是角色时，返回 `roleId:roleSessionName`；
    /// 3. 调用者是联合身份时，返回 `uin:federatedUserName`。
    ///
    /// 示例值：`"1000261****:federatedUserName"`
    pub user_id: String,

    /// 密钥所属账号 Uin：
    /// 1. 调用者是云账号，返回当前账号 Uin；
    /// 2. 调用者是角色，返回申请角色密钥的账号 Uin。
    ///
    /// 示例值：`"1000261***"`
    pub principal_id: String,

    /// 身份类型。示例值：`"CAMUser"`（子账号）、`"CAMRole"`（角色）
    pub r#type: String,
}

/// 拉取 API 密钥列表请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/1312/48194>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct QueryApiKeyRequest {
    /// 待查询的账号 uin，不填默认查询当前账号 uin。示例值：`100020328651`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_uin: Option<u64>,
}

/// 拉取 API 密钥列表返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/1312/48194>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct QueryApiKeyResponse {
    /// 密钥 ID 列表。
    /// 示例值：`[{"SecretId":"AKID***","CreateTime":1575517111,"Status":2}]`
    pub id_keys: Vec<ApiKey>,
}

/// API 密钥信息（`QueryApiKey` 接口 `IdKeys` 列表项）。
///
/// 官方文档：<https://cloud.tencent.com/document/product/1312/48194>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ApiKey {
    /// 密钥 ID。示例值：`"AKID***"`
    pub secret_id: String,

    /// 创建时间，Unix 时间戳。示例值：`1575517111`
    pub create_time: i64,

    /// 状态。示例值：`2`
    pub status: i64,
}

/// 获取联合身份临时访问凭证请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/1312/48195>
#[derive(Debug, Clone, Serialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct GetFederationTokenRequest {
    /// 自定义调用方英文名称，由字母组成。示例值：`"readOnly"`
    #[builder(into)]
    pub name: String,

    /// CAM 策略语法（序列化时会自动转为 URL 编码后的 JSON）。
    /// 注意：不能包含 `principal` 元素。
    #[serde(serialize_with = "serialize_policy_url_encoded")]
    pub policy: Policy,

    /// 临时证书有效期，单位：秒。默认 `1800` 秒。
    /// 主账号最长 `7200` 秒，子账号最长 `129600` 秒。示例值：`1800`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_seconds: Option<u32>,
}

/// 获取联合身份临时访问凭证返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/1312/48195>
#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct GetFederationTokenResponse {
    /// 临时访问凭证
    pub credentials: Credentials,

    /// 临时访问凭证有效时间，Unix 时间戳，精确到秒。示例值：`1686664553`
    pub expired_time: i64,

    /// 临时访问凭证有效时间，ISO8601 格式的 UTC 时间。
    /// 注意：此字段可能返回 null，表示取不到有效值。示例值：`"2023-06-13T13:55:53Z"`
    pub expiration: Option<String>,
}

/// 临时证书（Credentials）
///
/// 被 `AssumeRole` / `AssumeRoleWithSAML` / `AssumeRoleWithWebIdentity` /
/// `GetFederationToken` / `GetSessionToken` 等接口共用。
///
/// `token` 与 `tmp_secret_key` 使用 [`SecretString`] 保护，避免通过 `Debug` 或
/// 意外序列化泄漏明文；需读取明文时可调用 [`Credentials::token`] /
/// [`Credentials::tmp_secret_key`]。
///
/// 官方文档：<https://cloud.tencent.com/document/product/1312/48198#Credentials>
#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Credentials {
    /// token，长度与绑定的策略有关，最长不超过 4096 字节。示例值：`"kTRt***"`
    pub token: SecretString,

    /// 临时证书密钥 ID，最长不超过 1024 字节。示例值：`"AKID***"`
    pub tmp_secret_id: String,

    /// 临时证书密钥 Key，最长不超过 1024 字节。示例值：`"Eo28***"`
    pub tmp_secret_key: SecretString,
}

impl Credentials {
    /// 返回临时证书密钥 ID（非敏感标识）。
    pub fn tmp_secret_id(&self) -> &str {
        &self.tmp_secret_id
    }

    /// 暴露临时证书密钥 Key 明文。
    ///
    /// **注意**：调用后不要将返回值长期保存或克隆到非 zeroize 容器中。
    pub fn tmp_secret_key(&self) -> &str {
        self.tmp_secret_key.expose_secret()
    }

    /// 暴露临时凭证 Token 明文。
    ///
    /// **注意**：调用后不要将返回值长期保存或克隆到非 zeroize 容器中。
    pub fn token(&self) -> &str {
        self.token.expose_secret()
    }
}

impl From<Credentials> for Credential {
    fn from(creds: Credentials) -> Self {
        Credential::builder()
            .secret_id(creds.tmp_secret_id)
            .secret_key(creds.tmp_secret_key)
            .token(creds.token)
            .build()
    }
}

impl From<&Credentials> for Credential {
    fn from(creds: &Credentials) -> Self {
        Credential::builder()
            .secret_id(creds.tmp_secret_id.clone())
            .secret_key(creds.tmp_secret_key.clone())
            .token(creds.token.clone())
            .build()
    }
}

/// 根据 SAML 断言申请角色临时访问凭证请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/1312/48196>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct AssumeRoleWithSAMLRequest {
    /// base64 编码的 SAML 断言信息。示例值：`"c2FtbCBhc3NlcnRpb24="`
    #[builder(into)]
    #[serde(rename = "SAMLAssertion")]
    pub saml_assertion: String,

    /// 扮演者访问描述名。示例值：`"qcs::cam::uin/7989***:saml-provider/OneLogin"`
    #[builder(into)]
    pub principal_arn: String,

    /// 角色访问描述名。示例值：`"qcs::cam::uin/7989***:roleName/OneLogin-Role"`
    #[builder(into)]
    pub role_arn: String,

    /// 会话名称
    #[builder(into)]
    pub role_session_name: String,

    /// 临时访问凭证有效期，单位：秒。默认 `7200` 秒，最长 `43200` 秒。示例值：`7200`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_seconds: Option<u32>,
}

/// 根据 SAML 断言申请角色临时访问凭证返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/1312/48196>
#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AssumeRoleWithSAMLResponse {
    /// 临时访问凭证
    pub credentials: Credentials,

    /// 临时访问凭证过期时间，Unix 时间戳，精确到秒。示例值：`1543914376`
    pub expired_time: i64,

    /// 临时访问凭证过期时间，ISO8601 格式的 UTC 时间。
    /// 注意：此字段可能返回 null，表示取不到有效值。示例值：`"2018-12-04T09:06:16Z"`
    pub expiration: Option<String>,
}

/// 申请扮演角色临时访问凭证请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/1312/48197>
#[derive(Debug, Clone, Serialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct AssumeRoleRequest {
    /// 角色的资源描述（ARN）。
    /// 示例值：`"qcs::cam::uin/12345678:roleName/testRoleName"`
    #[builder(into)]
    pub role_arn: String,

    /// 临时会话名称，长度 2–128，正则 `[\w+=,.@_-]*`。示例值：`"cts"`
    #[builder(into)]
    pub role_session_name: String,

    /// 凭证有效期，单位：秒。默认 `7200` 秒，最长 `43200` 秒。示例值：`7200`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_seconds: Option<u32>,

    /// CAM 策略语法（序列化时会自动转为 URL 编码后的 JSON），不能包含 `principal` 元素。
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "serialize_option_policy_url_encoded"
    )]
    pub policy: Option<Policy>,

    /// 角色外部 ID，长度 2–128，正则 `[\w+=,.@:/-]*`。
    #[builder(into)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_id: Option<String>,

    /// 会话标签列表，最多 50 个，不支持重复标签键。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<Tag>>,

    /// 调用者身份 uin。
    #[builder(into)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_identity: Option<String>,

    /// MFA 序列号，格式 `qcs::cam:uin/${ownerUin}::mfa/${mfaType}`（支持 softToken）。
    #[builder(into)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub serial_number: Option<String>,

    /// MFA 身份验证码。
    #[builder(into)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_code: Option<String>,
}

/// 申请扮演角色临时访问凭证返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/1312/48197>
#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AssumeRoleResponse {
    /// 临时访问凭证
    pub credentials: Credentials,

    /// 过期时间（Unix 时间戳，秒）。示例值：`1543914376`
    pub expired_time: i64,

    /// 过期时间（ISO 8601 UTC 格式）。
    /// 注意：此字段可能返回 null，表示取不到有效值。示例值：`"2018-12-04T09:06:16Z"`
    pub expiration: Option<String>,
}

/// 标签（Tag），被 [`AssumeRoleRequest`] 的 `Tags` 字段引用。
///
/// 官方文档：<https://cloud.tencent.com/document/product/1312/48198#Tag>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct Tag {
    /// 标签键，最长 128 个字符，区分大小写。示例值：`"department"`
    #[builder(into)]
    pub key: String,

    /// 标签值，最长 256 个字符，区分大小写。示例值：`"engineering"`
    #[builder(into)]
    pub value: String,
}

/// 获取 MFA 临时证书请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/1312/117839>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct GetSessionTokenRequest {
    /// MFA 序列号，与进行调用的 CAM 用户关联的 MFA 设备标识号。
    /// 格式：`qcs::cam:uin/${ownerUin}::mfa/${mfaType}`，`mfaType` 支持 `softToken`。
    /// 示例值：`"qcs::cam:uin/10001::mfa/softToken"`
    #[builder(into)]
    pub serial_number: String,

    /// MFA 身份验证码。示例值：`"482724"`
    #[builder(into)]
    pub token_code: String,

    /// 指定临时证书的有效期，单位：秒。默认 `1800` 秒。
    /// 主账号最长 `7200` 秒，子账号最长 `129600` 秒。示例值：`1800`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_seconds: Option<u32>,
}

/// 获取 MFA 临时证书返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/1312/117839>
#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct GetSessionTokenResponse {
    /// 临时访问凭证
    pub credentials: Credentials,

    /// 证书无效的时间，Unix 时间戳，精确到秒。示例值：`1744271441`
    pub expired_time: i64,

    /// 临时访问凭证的过期时间，ISO8601 格式的 UTC 时间。
    /// 注意：此字段可能返回 null，表示取不到有效值。示例值：`"2025-04-10T07:50:41Z"`
    pub expiration: Option<String>,
}

/// 申请 OIDC 角色临时访问凭证请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/1312/73070>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct AssumeRoleWithWebIdentityRequest {
    /// 身份提供商名称。示例值：`"OIDC"`
    #[builder(into)]
    pub provider_id: String,

    /// IdP 签发的 OIDC 令牌。示例值：`"eyJraWQiOiJkT****...CNOQ"`
    #[builder(into)]
    pub web_identity_token: String,

    /// 角色访问描述名。示例值：`"qcs::cam::uin/7989***:roleName/OneLogin-Role"`
    #[builder(into)]
    pub role_arn: String,

    /// 会话名称。示例值：`"test_OIDC"`
    #[builder(into)]
    pub role_session_name: String,

    /// 临时访问凭证有效期，单位：秒。默认 `7200` 秒，最长 `43200` 秒。示例值：`3600`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_seconds: Option<u32>,
}

/// 申请 OIDC 角色临时访问凭证返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/1312/73070>
#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AssumeRoleWithWebIdentityResponse {
    /// 临时访问凭证
    pub credentials: Credentials,

    /// 临时访问凭证过期时间，Unix 时间戳，精确到秒。示例值：`1543914376`
    pub expired_time: i64,

    /// 临时访问凭证过期时间，ISO8601 格式的 UTC 时间。
    /// 注意：此字段可能返回 null，表示取不到有效值。示例值：`"2018-12-04T09:06:16Z"`
    pub expiration: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_credentials_deserialize_and_redact_debug() {
        let json = r#"{
            "Token": "VERY_SENSITIVE_STS_TOKEN",
            "TmpSecretId": "AKID_PUBLIC_TMP_ID",
            "TmpSecretKey": "VERY_SENSITIVE_TMP_KEY"
        }"#;
        let creds: Credentials = serde_json::from_str(json).unwrap();
        assert_eq!(creds.tmp_secret_id(), "AKID_PUBLIC_TMP_ID");
        assert_eq!(creds.tmp_secret_key(), "VERY_SENSITIVE_TMP_KEY");
        assert_eq!(creds.token(), "VERY_SENSITIVE_STS_TOKEN");

        let debug_repr = format!("{creds:?}");
        assert!(debug_repr.contains("AKID_PUBLIC_TMP_ID"));
        assert!(!debug_repr.contains("VERY_SENSITIVE_TMP_KEY"));
        assert!(!debug_repr.contains("VERY_SENSITIVE_STS_TOKEN"));

        let common_cred_ref: Credential = (&creds).into();
        assert_eq!(common_cred_ref.secret_id(), "AKID_PUBLIC_TMP_ID");
        assert_eq!(common_cred_ref.secret_key(), "VERY_SENSITIVE_TMP_KEY");
        assert_eq!(common_cred_ref.token(), Some("VERY_SENSITIVE_STS_TOKEN"));

        let common_cred: Credential = creds.into();
        assert_eq!(common_cred.secret_id(), "AKID_PUBLIC_TMP_ID");
        assert_eq!(common_cred.secret_key(), "VERY_SENSITIVE_TMP_KEY");
        assert_eq!(common_cred.token(), Some("VERY_SENSITIVE_STS_TOKEN"));
    }

    #[test]
    fn test_request_policy_serializes_as_url_encoded() {
        let policy = Policy::builder()
            .statement(vec![
                tencent_cloud_cam::Statement::builder()
                    .effect(tencent_cloud_cam::Effect::Allow)
                    .action("cos:GetObject")
                    .resource("*")
                    .build(),
            ])
            .build();
        let expected = policy.to_url_encoded().unwrap();

        let fed_req = GetFederationTokenRequest::builder()
            .name("readOnly")
            .policy(policy.clone())
            .build();
        let fed_json = serde_json::to_value(&fed_req).unwrap();
        assert_eq!(fed_json["Policy"], expected);

        let assume_req = AssumeRoleRequest::builder()
            .role_arn("qcs::cam::uin/12345678:roleName/testRole")
            .role_session_name("session")
            .policy(policy)
            .build();
        let assume_json = serde_json::to_value(&assume_req).unwrap();
        assert_eq!(assume_json["Policy"], expected);

        let assume_without_policy = AssumeRoleRequest::builder()
            .role_arn("qcs::cam::uin/12345678:roleName/testRole")
            .role_session_name("session")
            .build();
        let assume_none_json = serde_json::to_value(&assume_without_policy).unwrap();
        assert!(assume_none_json.get("Policy").is_none());
    }
}
