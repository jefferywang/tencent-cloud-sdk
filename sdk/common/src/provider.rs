//! 环境变量、配置文件与默认凭证链。

use std::{
    env, fs,
    path::{Path, PathBuf},
    time::Duration,
};

use serde::Deserialize;

use crate::{
    Credential, CredentialHandle, SdkClient, SdkError, SdkRequest, SdkResult,
    refresh::{current_runtime, spawn_auto_refresh, unix_now},
};

/// `TENCENTCLOUD_SECRET_ID`
pub const ENV_SECRET_ID: &str = "TENCENTCLOUD_SECRET_ID";
/// `TENCENTCLOUD_SECRET_KEY`
pub const ENV_SECRET_KEY: &str = "TENCENTCLOUD_SECRET_KEY";
/// `TENCENTCLOUD_TOKEN`
pub const ENV_TOKEN: &str = "TENCENTCLOUD_TOKEN";
/// `TENCENTCLOUD_SESSION_TOKEN`
pub const ENV_SESSION_TOKEN: &str = "TENCENTCLOUD_SESSION_TOKEN";
/// `TENCENTCLOUD_CREDENTIALS_FILE`
pub const ENV_CREDENTIALS_FILE: &str = "TENCENTCLOUD_CREDENTIALS_FILE";

const CVM_METADATA_BASE: &str = "http://metadata.tencentyun.com/latest/meta-data/";
const STS_ENDPOINT: &str = "sts.tencentcloudapi.com";
const STS_VERSION: &str = "2018-08-13";
const PROFILE_RELOAD_SECS: u64 = 2;

/// 默认凭证链命中的来源。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CredentialSource {
    /// 环境变量
    Environment,
    /// 本地配置文件
    Profile,
    /// CVM 实例角色
    CvmRole,
    /// TKE OIDC
    TkeOidc,
}

/// 默认凭证链的加载结果。
#[derive(Debug, Clone)]
pub struct LoadedCredential {
    /// 当前凭证快照
    pub credential: Credential,
    /// 可注入客户端的共享句柄。CVM 角色与 TKE OIDC 会在后台自动刷新该句柄；配置文件会轮询重载。
    pub handle: CredentialHandle,
    /// 命中的来源
    pub source: CredentialSource,
    /// 临时凭证过期时间（Unix 秒）。长期密钥为 `None`。
    pub expired_time: Option<i64>,
}

/// 按默认凭证链加载凭证。
///
/// 查找顺序：
/// 1. 环境变量 `TENCENTCLOUD_SECRET_ID` / `TENCENTCLOUD_SECRET_KEY`
/// 2. 配置文件：`TENCENTCLOUD_CREDENTIALS_FILE`，否则 `~/.tencentcloud/credentials`，再否则 `/etc/tencentcloud/credentials`
/// 3. CVM 实例角色元数据
/// 4. TKE OIDC（`TKE_ROLE_ARN`、`TKE_PROVIDER_ID`、`TKE_WEB_IDENTITY_TOKEN_FILE`、`TKE_REGION`）
///
/// 环境变量中的临时密钥没有过期时间，SDK 不会自动刷新，需要调用方自行轮换。
/// 配置文件会在后台轮询重载；若文件写了 `expired_time`，到期后签名会返回 [`SdkError::CredentialExpired`]。
/// CVM 角色与 TKE OIDC 返回的临时密钥会写入 [`LoadedCredential::handle`]，并在到期前自动刷新。
/// 刷新失败会记到句柄的 [`CredentialHandle::last_refresh_error`]；到期后签名返回 [`SdkError::CredentialExpired`]。
/// 自动刷新和配置文件重载都需要当前线程处于 Tokio runtime 中。
///
/// ```no_run
/// use tencent_cloud_common::load_default_credentials;
///
/// # async fn demo() -> tencent_cloud_common::SdkResult<()> {
/// let loaded = load_default_credentials().await?;
/// let _client_handle = loaded.handle;
/// # Ok(())
/// # }
/// ```
pub async fn load_default_credentials() -> SdkResult<LoadedCredential> {
    load_default_credentials_with(ProviderEndpoints::default()).await
}

/// 与 [`load_default_credentials`] 相同，只返回可共享的 handle。
pub async fn load_default_credential_handle() -> SdkResult<CredentialHandle> {
    Ok(load_default_credentials().await?.handle)
}

pub(crate) fn credential_from_env() -> SdkResult<Credential> {
    match read_env_credential()? {
        Some(credential) => Ok(credential),
        None => Err(SdkError::CredentialNotFound(format!(
            "{ENV_SECRET_ID} / {ENV_SECRET_KEY} are not set"
        ))),
    }
}

#[derive(Clone)]
struct ProviderEndpoints {
    metadata_base: String,
    sts_endpoint: String,
}

impl Default for ProviderEndpoints {
    fn default() -> Self {
        Self {
            metadata_base: CVM_METADATA_BASE.to_string(),
            sts_endpoint: STS_ENDPOINT.to_string(),
        }
    }
}

async fn load_default_credentials_with(
    endpoints: ProviderEndpoints,
) -> SdkResult<LoadedCredential> {
    if let Some(credential) = read_env_credential()? {
        return Ok(static_loaded(credential, CredentialSource::Environment));
    }
    if let Some((path, parsed, content)) = read_profile_credential()? {
        let handle = parsed.credential.clone().into_handle();
        spawn_profile_reload(&handle, path, parsed.expired_time, content)?;
        return Ok(LoadedCredential {
            credential: parsed.credential,
            handle,
            source: CredentialSource::Profile,
            expired_time: parsed.expired_time,
        });
    }
    if let Some(loaded) = load_cvm_role(&endpoints.metadata_base).await? {
        return Ok(loaded);
    }
    if let Some(loaded) = load_tke_oidc(&endpoints.sts_endpoint).await? {
        return Ok(loaded);
    }
    Err(SdkError::CredentialNotFound(
        "no credential found in environment, profile, CVM role, or TKE OIDC".into(),
    ))
}

fn static_loaded(credential: Credential, source: CredentialSource) -> LoadedCredential {
    LoadedCredential {
        handle: credential.clone().into_handle(),
        credential,
        source,
        expired_time: None,
    }
}

fn read_env_credential() -> SdkResult<Option<Credential>> {
    let secret_id = env::var(ENV_SECRET_ID).ok();
    let secret_key = env::var(ENV_SECRET_KEY).ok();
    match (secret_id, secret_key) {
        (None, None) => Ok(None),
        (Some(id), Some(key)) if !id.is_empty() && !key.is_empty() => {
            let token = env::var(ENV_TOKEN)
                .ok()
                .filter(|v| !v.is_empty())
                .or_else(|| env::var(ENV_SESSION_TOKEN).ok().filter(|v| !v.is_empty()));
            Ok(Some(build_credential(id, key, token)))
        }
        (Some(_), Some(_)) => Err(SdkError::CredentialLoad(format!(
            "{ENV_SECRET_ID} or {ENV_SECRET_KEY} is empty"
        ))),
        _ => Err(SdkError::CredentialLoad(format!(
            "{ENV_SECRET_ID} and {ENV_SECRET_KEY} must both be set"
        ))),
    }
}

fn read_profile_credential() -> SdkResult<Option<(PathBuf, ProfileCredential, String)>> {
    let Some(path) = resolve_profile_path()? else {
        return Ok(None);
    };
    let (parsed, content) = read_profile_from_path(&path)?;
    Ok(Some((path, parsed, content)))
}

fn read_profile_from_path(path: &Path) -> SdkResult<(ProfileCredential, String)> {
    let content = fs::read_to_string(path).map_err(|e| {
        SdkError::CredentialLoad(format!("failed to read profile {}: {e}", path.display()))
    })?;
    let parsed = parse_profile_default(&content).ok_or_else(|| {
        SdkError::CredentialLoad(format!(
            "profile {} is missing secret_id/secret_key in [default]",
            path.display()
        ))
    })?;
    Ok((parsed, content))
}

fn spawn_profile_reload(
    handle: &CredentialHandle,
    path: PathBuf,
    expired_time: Option<i64>,
    initial_content: String,
) -> SdkResult<()> {
    if let Some(expired_time) = expired_time {
        handle.set_expired_time(expired_time);
    }
    let runtime = current_runtime("profile credential reload")?;
    let weak = handle.downgrade();
    runtime.spawn(async move {
        let mut last_content = initial_content;
        loop {
            tokio::time::sleep(Duration::from_secs(PROFILE_RELOAD_SECS)).await;
            let Some(handle) = weak.upgrade() else {
                break;
            };
            let content = match fs::read_to_string(&path) {
                Ok(content) => content,
                Err(err) => {
                    let message = format!("failed to read profile {}: {err}", path.display());
                    #[cfg(feature = "tracing")]
                    tracing::warn!(error = %message, "profile credential reload failed");
                    handle.record_refresh_error(message);
                    continue;
                }
            };
            if content == last_content {
                continue;
            }
            last_content = content.clone();
            match parse_profile_default(&content) {
                Some(parsed) => match parsed.expired_time {
                    Some(expired_time) => {
                        handle.replace_expiring(parsed.credential, expired_time);
                    }
                    None => handle.replace(parsed.credential),
                },
                None => {
                    let message = format!(
                        "profile {} is missing secret_id/secret_key in [default]",
                        path.display()
                    );
                    #[cfg(feature = "tracing")]
                    tracing::warn!(error = %message, "profile credential reload failed");
                    handle.record_refresh_error(message);
                }
            }
        }
    });
    Ok(())
}

fn resolve_profile_path() -> SdkResult<Option<PathBuf>> {
    if let Ok(path) = env::var(ENV_CREDENTIALS_FILE) {
        if path.is_empty() {
            return Err(SdkError::CredentialLoad(format!(
                "{ENV_CREDENTIALS_FILE} cannot be empty"
            )));
        }
        return Ok(Some(PathBuf::from(path)));
    }

    if let Some(home) = home_dir() {
        let path = home.join(".tencentcloud").join("credentials");
        if path.is_file() {
            return Ok(Some(path));
        }
    }

    let system = Path::new("/etc/tencentcloud/credentials");
    if system.is_file() {
        return Ok(Some(system.to_path_buf()));
    }
    Ok(None)
}

fn home_dir() -> Option<PathBuf> {
    env::var_os("HOME")
        .or_else(|| env::var_os("USERPROFILE"))
        .map(PathBuf::from)
}

struct ProfileCredential {
    credential: Credential,
    expired_time: Option<i64>,
}

fn parse_profile_default(content: &str) -> Option<ProfileCredential> {
    let mut in_default = false;
    let mut secret_id = None;
    let mut secret_key = None;
    let mut token = None;
    let mut expired_time = None;

    for raw in content.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            in_default = line[1..line.len() - 1]
                .trim()
                .eq_ignore_ascii_case("default");
            continue;
        }
        if !in_default {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        let value = value.trim().trim_matches('"').to_string();
        match key {
            "secret_id" => secret_id = Some(value),
            "secret_key" => secret_key = Some(value),
            "token" => token = Some(value).filter(|v| !v.is_empty()),
            "expired_time" => expired_time = value.parse::<i64>().ok(),
            _ => {}
        }
    }

    match (secret_id, secret_key) {
        (Some(id), Some(key)) if !id.is_empty() && !key.is_empty() => Some(ProfileCredential {
            credential: build_credential(id, key, token),
            expired_time,
        }),
        _ => None,
    }
}

fn build_credential(secret_id: String, secret_key: String, token: Option<String>) -> Credential {
    Credential::builder()
        .secret_id(secret_id)
        .secret_key(secret_key)
        .maybe_token(token)
        .build()
}

async fn load_cvm_role(metadata_base: &str) -> SdkResult<Option<LoadedCredential>> {
    let http = metadata_http_client()?;
    let role_url = format!(
        "{}cam/security-credentials/",
        ensure_trailing_slash(metadata_base)
    );
    let role_name = match http_get_text(&http, &role_url).await {
        Ok(name) if !name.trim().is_empty() => name.trim().to_string(),
        Ok(_) | Err(FetchError::NotFound) | Err(FetchError::Unreachable) => return Ok(None),
        Err(FetchError::Other(err)) => return Err(err),
    };

    let (credential, expired_time) =
        fetch_cvm_role_credential(&http, &role_url, &role_name).await?;
    let handle = credential.clone().into_handle();
    let metadata_base = metadata_base.to_string();
    spawn_auto_refresh(&handle, expired_time, move || {
        let metadata_base = metadata_base.clone();
        let role_name = role_name.clone();
        async move {
            let http = metadata_http_client()?;
            let role_url = format!(
                "{}cam/security-credentials/",
                ensure_trailing_slash(&metadata_base)
            );
            fetch_cvm_role_credential(&http, &role_url, &role_name).await
        }
    })?;

    Ok(Some(LoadedCredential {
        credential,
        handle,
        source: CredentialSource::CvmRole,
        expired_time: Some(expired_time),
    }))
}

async fn fetch_cvm_role_credential(
    http: &reqwest::Client,
    role_url: &str,
    role_name: &str,
) -> SdkResult<(Credential, i64)> {
    let body = http_get_text(http, &format!("{role_url}{role_name}"))
        .await
        .map_err(|e| match e {
            FetchError::Other(err) => err,
            FetchError::NotFound | FetchError::Unreachable => {
                SdkError::CredentialLoad(format!("CVM role {role_name} metadata unavailable"))
            }
        })?;
    let rsp: CvmRoleResponse = serde_json::from_str(&body)?;
    if rsp.code != "Success" {
        return Err(SdkError::CredentialLoad(format!(
            "CVM role {role_name} metadata code={}",
            rsp.code
        )));
    }
    Ok((
        Credential::builder()
            .secret_id(rsp.tmp_secret_id)
            .secret_key(rsp.tmp_secret_key)
            .token(rsp.token)
            .build(),
        rsp.expired_time,
    ))
}

async fn load_tke_oidc(sts_endpoint: &str) -> SdkResult<Option<LoadedCredential>> {
    let Some(config) = TkeOidcConfig::from_env()? else {
        return Ok(None);
    };
    let (credential, expired_time) = fetch_tke_oidc(&config, sts_endpoint).await?;
    let handle = credential.clone().into_handle();
    let sts_endpoint = sts_endpoint.to_string();
    spawn_auto_refresh(&handle, expired_time, move || {
        let sts_endpoint = sts_endpoint.clone();
        async move {
            let config = TkeOidcConfig::from_env()?.ok_or_else(|| {
                SdkError::CredentialLoad("TKE OIDC environment is no longer complete".into())
            })?;
            fetch_tke_oidc(&config, &sts_endpoint).await
        }
    })?;
    Ok(Some(LoadedCredential {
        credential,
        handle,
        source: CredentialSource::TkeOidc,
        expired_time: Some(expired_time),
    }))
}

#[derive(Clone)]
struct TkeOidcConfig {
    region: String,
    provider_id: String,
    token_file: String,
    role_arn: String,
}

impl TkeOidcConfig {
    fn from_env() -> SdkResult<Option<Self>> {
        let region = env::var("TKE_REGION").ok().filter(|v| !v.is_empty());
        let provider_id = env::var("TKE_PROVIDER_ID").ok().filter(|v| !v.is_empty());
        let token_file = env::var("TKE_WEB_IDENTITY_TOKEN_FILE")
            .ok()
            .filter(|v| !v.is_empty());
        let role_arn = env::var("TKE_ROLE_ARN").ok().filter(|v| !v.is_empty());
        match (region, provider_id, token_file, role_arn) {
            (None, None, None, None) => Ok(None),
            (Some(region), Some(provider_id), Some(token_file), Some(role_arn)) => Ok(Some(Self {
                region,
                provider_id,
                token_file,
                role_arn,
            })),
            _ => Err(SdkError::CredentialLoad(
                "TKE OIDC requires TKE_REGION, TKE_PROVIDER_ID, TKE_WEB_IDENTITY_TOKEN_FILE and TKE_ROLE_ARN".into(),
            )),
        }
    }
}

async fn fetch_tke_oidc(
    config: &TkeOidcConfig,
    sts_endpoint: &str,
) -> SdkResult<(Credential, i64)> {
    let token = fs::read_to_string(&config.token_file).map_err(|e| {
        SdkError::CredentialLoad(format!(
            "failed to read TKE_WEB_IDENTITY_TOKEN_FILE {}: {e}",
            config.token_file
        ))
    })?;
    let client = SdkClient::builder()
        .endpoint(sts_endpoint)
        .client_name("SDK_RUST_CREDENTIAL")
        .region(crate::Region::from(config.region.clone()))
        .build()?;
    let payload = AssumeRoleWithWebIdentityPayload {
        provider_id: config.provider_id.clone(),
        web_identity_token: token.trim().to_string(),
        role_arn: config.role_arn.clone(),
        role_session_name: format!("tencentcloud-rust-sdk-{}", unix_now()),
        duration_seconds: 7200,
    };
    let request = SdkRequest::builder()
        .service("sts")
        .action("AssumeRoleWithWebIdentity")
        .version(STS_VERSION)
        .payload(payload)
        .region(crate::Region::from(config.region.clone()))
        .skip_sign(true)
        .build();
    let response: crate::BaseResponse<StsCredentialResponse> = client.execute_raw(request).await?;
    let data = response.response.data.ok_or_else(|| {
        SdkError::CredentialLoad("AssumeRoleWithWebIdentity returned empty credentials".into())
    })?;
    Ok((
        Credential::builder()
            .secret_id(data.credentials.tmp_secret_id)
            .secret_key(data.credentials.tmp_secret_key)
            .token(data.credentials.token)
            .build(),
        data.expired_time,
    ))
}

fn metadata_http_client() -> SdkResult<reqwest::Client> {
    crate::http_transport::http_client_builder()
        .timeout(Duration::from_secs(2))
        .no_proxy()
        .build()
        .map_err(|err| crate::SdkError::http(err, None))
}

enum FetchError {
    NotFound,
    Unreachable,
    Other(SdkError),
}

async fn http_get_text(http: &reqwest::Client, url: &str) -> Result<String, FetchError> {
    let response = http
        .get(url)
        .send()
        .await
        .map_err(|_| FetchError::Unreachable)?;
    if response.status() == reqwest::StatusCode::NOT_FOUND {
        return Err(FetchError::NotFound);
    }
    if !response.status().is_success() {
        return Err(FetchError::Other(SdkError::CredentialLoad(format!(
            "GET {url} returned {}",
            response.status()
        ))));
    }
    response
        .text()
        .await
        .map_err(|e| FetchError::Other(crate::SdkError::http(e, None)))
}

fn ensure_trailing_slash(url: &str) -> String {
    if url.ends_with('/') {
        url.to_string()
    } else {
        format!("{url}/")
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct CvmRoleResponse {
    tmp_secret_id: String,
    tmp_secret_key: String,
    token: String,
    expired_time: i64,
    code: String,
}

#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "PascalCase")]
struct AssumeRoleWithWebIdentityPayload {
    provider_id: String,
    web_identity_token: String,
    role_arn: String,
    role_session_name: String,
    duration_seconds: u32,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct StsCredentialResponse {
    credentials: StsCredentials,
    expired_time: i64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct StsCredentials {
    token: String,
    tmp_secret_id: String,
    tmp_secret_key: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::sync::Mutex;

    static ENV_LOCK: Mutex<()> = Mutex::const_new(());

    fn clear_cred_env() {
        for key in [
            ENV_SECRET_ID,
            ENV_SECRET_KEY,
            ENV_TOKEN,
            ENV_SESSION_TOKEN,
            ENV_CREDENTIALS_FILE,
            "TKE_REGION",
            "TKE_PROVIDER_ID",
            "TKE_WEB_IDENTITY_TOKEN_FILE",
            "TKE_ROLE_ARN",
        ] {
            unsafe { env::remove_var(key) };
        }
    }

    #[test]
    fn parse_profile_reads_default_section() {
        let parsed = parse_profile_default(
            r#"
[other]
secret_id=AKIDother
secret_key=other

[default]
secret_id = "AKIDxxx"
secret_key = xxx
token = tmp
expired_time = 1893456000
"#,
        )
        .expect("profile");
        assert_eq!(parsed.credential.secret_id(), "AKIDxxx");
        assert_eq!(parsed.credential.secret_key(), "xxx");
        assert_eq!(parsed.credential.token(), Some("tmp"));
        assert_eq!(parsed.expired_time, Some(1_893_456_000));
    }

    #[test]
    fn from_env_reads_required_and_optional_token() {
        let _guard = ENV_LOCK.blocking_lock();
        clear_cred_env();
        unsafe {
            env::set_var(ENV_SECRET_ID, "AKIDenv");
            env::set_var(ENV_SECRET_KEY, "env-key");
            env::set_var(ENV_TOKEN, "env-token");
        }
        let cred = credential_from_env().expect("env credential");
        assert_eq!(cred.secret_id(), "AKIDenv");
        assert_eq!(cred.secret_key(), "env-key");
        assert_eq!(cred.token(), Some("env-token"));
        clear_cred_env();
    }

    #[tokio::test]
    async fn default_chain_prefers_environment() {
        let _guard = ENV_LOCK.lock().await;
        clear_cred_env();
        unsafe {
            env::set_var(ENV_SECRET_ID, "AKIDchain");
            env::set_var(ENV_SECRET_KEY, "chain-key");
        }
        let loaded = load_default_credentials_with(ProviderEndpoints {
            metadata_base: "http://127.0.0.1:1/".into(),
            sts_endpoint: "127.0.0.1:1".into(),
        })
        .await
        .expect("chain");
        assert_eq!(loaded.source, CredentialSource::Environment);
        assert_eq!(loaded.credential.secret_id(), "AKIDchain");
        clear_cred_env();
    }

    #[tokio::test]
    async fn default_chain_reads_profile_file() {
        let _guard = ENV_LOCK.lock().await;
        clear_cred_env();
        let dir = env::temp_dir().join(format!("tcc-cred-{}", unix_now()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("credentials");
        fs::write(
            &path,
            "[default]\nsecret_id=AKIDprofile\nsecret_key=profile-key\n",
        )
        .unwrap();
        unsafe { env::set_var(ENV_CREDENTIALS_FILE, &path) };
        let loaded = load_default_credentials_with(ProviderEndpoints {
            metadata_base: "http://127.0.0.1:1/".into(),
            sts_endpoint: "127.0.0.1:1".into(),
        })
        .await
        .expect("profile chain");
        assert_eq!(loaded.source, CredentialSource::Profile);
        assert_eq!(loaded.credential.secret_id(), "AKIDprofile");
        clear_cred_env();
        let _ = fs::remove_dir_all(dir);
    }

    #[tokio::test]
    async fn profile_file_reload_updates_handle() {
        let _guard = ENV_LOCK.lock().await;
        clear_cred_env();
        let dir = env::temp_dir().join(format!("tcc-cred-reload-{}", unix_now()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("credentials");
        fs::write(
            &path,
            "[default]\nsecret_id=AKIDprofile\nsecret_key=profile-key\n",
        )
        .unwrap();
        unsafe { env::set_var(ENV_CREDENTIALS_FILE, &path) };
        let loaded = load_default_credentials_with(ProviderEndpoints {
            metadata_base: "http://127.0.0.1:1/".into(),
            sts_endpoint: "127.0.0.1:1".into(),
        })
        .await
        .expect("profile chain");
        fs::write(
            &path,
            "[default]\nsecret_id=AKIDrotated\nsecret_key=rotated-key\ntoken=rotated-token\nexpired_time=1893456000\n",
        )
        .unwrap();
        let mut rotated = false;
        for _ in 0..20 {
            tokio::time::sleep(Duration::from_millis(250)).await;
            if loaded.handle.snapshot().secret_id() == "AKIDrotated" {
                rotated = true;
                break;
            }
        }
        assert!(rotated, "profile reload should pick up rotated secret_id");
        assert_eq!(loaded.handle.snapshot().secret_id(), "AKIDrotated");
        assert_eq!(loaded.handle.snapshot().token(), Some("rotated-token"));
        assert_eq!(loaded.handle.expired_time(), Some(1_893_456_000));
        clear_cred_env();
        let _ = fs::remove_dir_all(dir);
    }

    #[tokio::test]
    async fn default_chain_loads_cvm_role_from_metadata() {
        let _guard = ENV_LOCK.lock().await;
        clear_cred_env();
        let server = wiremock::MockServer::start().await;
        wiremock::Mock::given(wiremock::matchers::method("GET"))
            .and(wiremock::matchers::path(
                "/latest/meta-data/cam/security-credentials/",
            ))
            .respond_with(wiremock::ResponseTemplate::new(200).set_body_string("role-a"))
            .mount(&server)
            .await;
        wiremock::Mock::given(wiremock::matchers::method("GET"))
            .and(wiremock::matchers::path(
                "/latest/meta-data/cam/security-credentials/role-a",
            ))
            .respond_with(
                wiremock::ResponseTemplate::new(200).set_body_json(serde_json::json!({
                    "TmpSecretId": "AKIDrole",
                    "TmpSecretKey": "role-key",
                    "Token": "role-token",
                    "ExpiredTime": unix_now() + 1800,
                    "Code": "Success"
                })),
            )
            .mount(&server)
            .await;

        let loaded = load_default_credentials_with(ProviderEndpoints {
            metadata_base: format!("{}/latest/meta-data/", server.uri()),
            sts_endpoint: "127.0.0.1:1".into(),
        })
        .await
        .expect("cvm role");
        assert_eq!(loaded.source, CredentialSource::CvmRole);
        assert_eq!(loaded.credential.secret_id(), "AKIDrole");
        assert_eq!(loaded.credential.token(), Some("role-token"));
        assert!(loaded.handle.expired_time().is_some());
        clear_cred_env();
    }
}
