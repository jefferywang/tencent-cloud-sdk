use std::time::{Duration, Instant};

use http::{HeaderMap, Method, StatusCode};
use reqwest::Response;
use tencent_cloud_common::{Credential, HttpClient, HttpClientOptions, shared_http_client};
use url::Url;

#[cfg(feature = "vector")]
use crate::cos_vector_bucket_domain;
use crate::{
    BaseUrl, CosConfig, CosError, CosRequest, CosResponse, CosResult, FromHttpResponse, Region,
    RequestParts, ci_domain, cos_batch_domain, cos_bucket_domain, cos_fetch_domain,
    cos_rapid_bucket_domain, cos_rapid_service_domain, cos_vector_domain,
    helper::{simplify_object_key, url_encode_path},
    pic_domain,
};

/// 可在多个 [`CosClient`] 之间共享的凭证句柄（复用 [`tencent_cloud_common::CredentialHandle`]）。
///
/// 通过任一客户端的 [`CosClient::set_credential`] 更新后，持有同一句柄的客户端会立即看到新凭证。
pub use tencent_cloud_common::CredentialHandle;

/// COS 客户端 - SDK 核心入口
///
/// 通过 `CosClient::builder()` 构建，提供 Service、Bucket、Object、Batch 等服务 API。
///
/// # 凭证热更新
///
/// 构造时传入 [`Credential`]（内部包装为独立 [`CredentialHandle`]），或传入已有 handle 以便共享。
/// [`Clone`] 后的客户端与原实例共享同一凭证槽。
///
/// ```
/// use tencent_cloud_cos::{CosClient, Credential};
///
/// # fn demo() -> tencent_cloud_cos::CosResult<()> {
/// let client = CosClient::builder()
///     .credential(Credential::new("AKIDxxx", "xxx"))
///     .build()?;
/// let handle = client.credential_handle();
/// let shared = CosClient::builder().credential_handle(handle).build()?;
///
/// client.set_credential(Credential::new("AKIDnew", "new"))?;
/// // `shared` 与 `client.clone()` 的后续请求也会使用新凭证
/// # let _ = shared;
/// # Ok(())
/// # }
/// ```
///
/// 两次分别传入 `Credential` 会得到两份独立 handle。需要同步刷新时，必须共享同一个 handle。
/// 完整说明见 [`CredentialHandle`]。
///
/// # 切换 Bucket
///
/// 每个 [`CosClient`] 绑定一份 [`BaseUrl`]。对象、存储桶和 CI 请求都使用当前实例上的域名。
/// 需要访问另一个 bucket 时，用 [`clone_with_bucket`](Self::clone_with_bucket) 克隆出新客户端。
/// 返回的客户端与原实例共享 HTTP 连接池和凭证槽，bucket 域名彼此独立。
/// [`Clone`] 只会复制当时的 [`BaseUrl`]，不会跟着原客户端之后的换桶一起变。
#[derive(Debug, Clone)]
pub struct CosClient {
    pub(crate) http_client: reqwest::Client,
    pub(crate) credential: CredentialHandle,
    pub(crate) base_url: BaseUrl,
    pub(crate) config: CosConfig,
}

/// [`CosClient`] 构建器
///
/// 至少需要设置 [`credential`](Self::credential)（或
/// [`credential_handle`](Self::credential_handle)）；未设置 [`base_url`](Self::base_url)
/// 时使用空的 [`BaseUrl`]（仅适合随后再配置域名，或只调用账号级 Service API）。
pub struct CosClientBuilder {
    credential: Option<CredentialHandle>,
    base_url: Option<BaseUrl>,
    config: CosConfig,
    http_client: Option<HttpClient>,
    proxy: Option<String>,
}

impl CosClientBuilder {
    /// 设置认证凭证（内部包装为独立的 [`CredentialHandle`]）。
    ///
    /// 若要与其他客户端共享热更新，请改用 [`credential_handle`](Self::credential_handle)。
    pub fn credential(mut self, credential: Credential) -> Self {
        self.credential = Some(credential.into_handle());
        self
    }

    /// 注入已有 [`CredentialHandle`]，便于多个客户端共享热更新。
    ///
    /// 与 [`credential`](Self::credential) 写入同一个槽。传入 handle 后，
    /// 对该客户端或其他共享方调用 [`CosClient::set_credential`]，所有共享方都会看到新凭证。
    pub fn credential_handle(mut self, handle: CredentialHandle) -> Self {
        self.credential = Some(handle);
        self
    }

    /// 设置基础 URL
    pub fn base_url(mut self, base_url: BaseUrl) -> Self {
        self.base_url = Some(base_url);
        self
    }

    /// 设置配置
    pub fn config(mut self, config: CosConfig) -> Self {
        self.config = config;
        self
    }

    /// 设置是否启用 CRC64 校验（默认开启）
    ///
    /// 详见 [`CosConfig::enable_crc`](crate::CosConfig::enable_crc)。
    pub fn enable_crc(mut self, enable: bool) -> Self {
        self.config.enable_crc = enable;
        self
    }

    /// 设置重试次数
    pub fn retry_count(mut self, count: u32) -> Self {
        self.config.retry_count = count;
        self
    }

    /// 设置建立连接（含 TLS）的超时
    pub fn connect_timeout(mut self, timeout: std::time::Duration) -> Self {
        self.config.connect_timeout = timeout;
        self
    }

    /// 设置读超时：两次成功读取响应体之间的最长等待
    ///
    /// 详见 [`CosConfig::read_timeout`](crate::CosConfig::read_timeout)。
    pub fn read_timeout(mut self, timeout: std::time::Duration) -> Self {
        self.config.read_timeout = timeout;
        self
    }

    /// 设置整次请求超时（含读完整个响应体）
    ///
    /// 默认不限制总时长。大文件传输请使用 [`connect_timeout`](Self::connect_timeout)
    /// 与 [`read_timeout`](Self::read_timeout)。
    pub fn timeout(mut self, timeout: std::time::Duration) -> Self {
        self.config.timeout = Some(timeout);
        self
    }

    /// 设置签名有效期
    pub fn sign_expire(mut self, expire: std::time::Duration) -> Self {
        self.config.sign_expire = expire;
        self
    }

    /// 设置重试间隔（首次重试前的等待时间，后续按指数退避增长）
    pub fn retry_interval(mut self, interval: std::time::Duration) -> Self {
        self.config.retry_interval = interval;
        self
    }

    /// 设置整次调用的重试预算。
    ///
    /// 详见 [`CosConfig::max_elapsed`](crate::CosConfig::max_elapsed)。
    pub fn max_elapsed(mut self, max_elapsed: std::time::Duration) -> Self {
        self.config.max_elapsed = Some(max_elapsed);
        self
    }

    /// 注入自定义 HTTP 客户端。
    ///
    /// 未注入时，[`build`](Self::build) 会按 [`CosConfig`] 与 [`proxy`](Self::proxy)
    /// 复用进程内共享客户端。注入后，[`CosConfig`] 中的超时、User-Agent 以及
    /// [`proxy`](Self::proxy) 都不会再作用到该客户端；请在注入前自行配好。与
    /// [`proxy`](Self::proxy) 同时设置时，[`build`](Self::build) 返回配置错误。
    pub fn http_client(mut self, http_client: HttpClient) -> Self {
        self.http_client = Some(http_client);
        self
    }

    /// 设置代理。
    ///
    /// 仅在 SDK 自行构建 HTTP 客户端时生效。若同时注入 [`http_client`](Self::http_client)，
    /// [`build`](Self::build) 会返回配置错误。
    pub fn proxy(mut self, proxy: impl Into<String>) -> Self {
        self.proxy = Some(proxy.into());
        self
    }

    /// 构建 CosClient
    pub fn build(self) -> CosResult<CosClient> {
        let credential = self
            .credential
            .ok_or_else(|| CosError::InvalidConfig("credential is required".into()))?;

        let base_url = self.base_url.unwrap_or_default();

        if self.http_client.is_some() && self.proxy.is_some() {
            return Err(CosError::InvalidConfig(
                "proxy cannot be combined with a custom http_client; configure the proxy on the injected client"
                    .into(),
            ));
        }

        let http_client = if let Some(http_client) = self.http_client {
            http_client.as_reqwest().clone()
        } else {
            shared_http_client(&HttpClientOptions {
                connect_timeout: Some(self.config.connect_timeout),
                read_timeout: Some(self.config.read_timeout),
                timeout: self.config.timeout,
                proxy: self.proxy,
                user_agent: Some(self.config.user_agent.clone()),
                redirect_none: true,
            })
            .map_err(CosError::http)?
            .as_reqwest()
            .clone()
        };

        Ok(CosClient {
            http_client,
            credential,
            base_url,
            config: self.config,
        })
    }
}

impl CosClient {
    /// 创建 Builder
    pub fn builder() -> CosClientBuilder {
        CosClientBuilder {
            credential: None,
            base_url: None,
            config: CosConfig::default(),
            http_client: None,
            proxy: None,
        }
    }

    /// 获取 Service 服务
    pub fn service(&self) -> crate::service::ServiceService<'_> {
        crate::service::ServiceService { client: self }
    }

    /// 获取 Bucket 服务
    pub fn bucket(&self) -> crate::bucket::BucketService<'_> {
        crate::bucket::BucketService { client: self }
    }

    /// 获取 Object 服务
    pub fn object(&self) -> crate::object::ObjectService<'_> {
        crate::object::ObjectService { client: self }
    }

    /// 获取批量处理（Batch）服务
    ///
    /// 需在 [`BaseUrl`] 中配置 `batch_url`（`{uin}.cos-control.{region}.myqcloud.com`）。
    /// `appid` 会作为 `x-cos-appid` 写入该服务下的全部请求。
    #[cfg(feature = "batch")]
    pub fn batch(&self, appid: impl Into<String>) -> crate::batch::BatchService<'_> {
        crate::batch::BatchService {
            client: self,
            appid: appid.into(),
        }
    }

    /// 获取数据万象（CI）服务
    ///
    /// 需在 [`BaseUrl`] 中配置 `ci_url`（`{bucket}.ci.{region}.myqcloud.com`），
    /// [`BaseUrl::from_bucket_info`] 会自动设置。
    #[cfg(feature = "ci")]
    pub fn ci(&self) -> crate::ci::CiService<'_> {
        crate::ci::CiService { client: self }
    }

    /// 获取向量存储（Vector）服务
    ///
    /// 需在 [`BaseUrl`] 中配置 `vector_url`（`vectors.{region}.coslake.com`），
    /// [`BaseUrl::from_bucket_info`] / [`BaseUrl::vector_only`] /
    /// [`BaseUrl::with_vector`] 会设置。
    #[cfg(feature = "vector")]
    pub fn vector(&self) -> crate::vector::VectorService<'_> {
        crate::vector::VectorService { client: self }
    }

    /// 获取 Bucket URL
    pub fn bucket_url(&self) -> CosResult<&Url> {
        self.base_url
            .bucket_url
            .as_ref()
            .ok_or_else(|| CosError::InvalidConfig("bucket_url is not configured".into()))
    }

    /// 获取 Service URL
    pub fn service_url(&self) -> &Url {
        static DEFAULT: std::sync::LazyLock<Url> =
            std::sync::LazyLock::new(|| Url::parse("https://service.cos.myqcloud.com").unwrap());
        self.base_url.service_url.as_ref().unwrap_or(&DEFAULT)
    }

    /// 获取 CI URL
    pub fn ci_url(&self) -> CosResult<&Url> {
        self.base_url
            .ci_url
            .as_ref()
            .ok_or_else(|| CosError::InvalidConfig("ci_url is not configured".into()))
    }

    /// 获取图片处理 pic 域名 URL
    pub fn pic_url(&self) -> CosResult<&Url> {
        self.base_url
            .pic_url
            .as_ref()
            .ok_or_else(|| CosError::InvalidConfig("pic_url is not configured".into()))
    }

    /// 获取 Fetch URL
    pub fn fetch_url(&self) -> CosResult<&Url> {
        self.base_url
            .fetch_url
            .as_ref()
            .ok_or_else(|| CosError::InvalidConfig("fetch_url is not configured".into()))
    }

    /// 获取批量处理 URL
    pub fn batch_url(&self) -> CosResult<&Url> {
        self.base_url
            .batch_url
            .as_ref()
            .ok_or_else(|| CosError::InvalidConfig("batch_url is not configured".into()))
    }

    /// 获取向量存储账号级 URL
    pub fn vector_url(&self) -> CosResult<&Url> {
        self.base_url
            .vector_url
            .as_ref()
            .ok_or_else(|| CosError::InvalidConfig("vector_url is not configured".into()))
    }

    /// 更新凭证（用于临时密钥刷新）
    ///
    /// 不需要 `&mut self`。通过 [`Clone`] 得到的客户端、以及通过
    /// [`credential_handle`](Self::credential_handle) /
    /// [`CosClientBuilder::credential_handle`](crate::CosClientBuilder::credential_handle)
    /// 共享同一句柄的客户端，都会在后续请求中使用新凭证。
    /// 已经发出的请求继续使用签名当时的快照。
    pub fn set_credential(&self, credential: Credential) -> CosResult<()> {
        self.credential.replace(credential);
        Ok(())
    }

    /// 获取当前凭证快照（克隆）
    ///
    /// 本方法不检查过期时间。签名路径会在临时凭证到期后拒绝继续使用旧密钥。
    pub fn credential(&self) -> CosResult<Credential> {
        Ok(self.credential.snapshot())
    }

    /// 获取可共享的凭证句柄
    ///
    /// 可交给另一个 [`CosClientBuilder::credential_handle`](crate::CosClientBuilder::credential_handle)，
    /// 之后任意一方 [`set_credential`](Self::set_credential)，共享方的后续请求都会使用新凭证。
    pub fn credential_handle(&self) -> CredentialHandle {
        self.credential.clone()
    }

    /// 读取当前凭证快照，供签名使用
    fn credential_snapshot(&self) -> CosResult<Credential> {
        self.credential
            .valid_snapshot()
            .map_err(CosError::Credential)
    }

    /// 克隆当前客户端，并把副本切换到指定 Bucket。
    ///
    /// 返回的客户端与原实例共享 HTTP 连接池和凭证槽。bucket、CI、pic、fetch、vector
    /// 域名按新桶重新配置，规则与 [`set_bucket_url`](Self::set_bucket_url) 相同。
    /// 原客户端的 [`BaseUrl`] 保持不变。
    ///
    /// `service_url` 与 `batch_url` 会从原客户端复制。需要改账号级域名时，继续调用
    /// 对应的 `set_*` 方法，或在构建时传入完整 [`BaseUrl`]。
    ///
    /// # 示例
    ///
    /// ```
    /// use tencent_cloud_cos::{BaseUrl, CosClient, Credential, Region};
    ///
    /// # fn demo() -> tencent_cloud_cos::CosResult<()> {
    /// let client = CosClient::builder()
    ///     .credential(Credential::new("AKIDxxx", "xxx"))
    ///     .base_url(BaseUrl::from_bucket_info(
    ///         "bucket-a-1250000000",
    ///         Region::Shanghai,
    ///         true,
    ///     )?)
    ///     .build()?;
    ///
    /// let other = client.clone_with_bucket("bucket-b-1250000000", Region::Guangzhou, true)?;
    /// assert_eq!(
    ///     client.bucket_url()?.host_str(),
    ///     Some("bucket-a-1250000000.cos.ap-shanghai.myqcloud.com")
    /// );
    /// assert_eq!(
    ///     other.bucket_url()?.host_str(),
    ///     Some("bucket-b-1250000000.cos.ap-guangzhou.myqcloud.com")
    /// );
    /// # Ok(())
    /// # }
    /// ```
    pub fn clone_with_bucket(
        &self,
        bucket_name: &str,
        region: Region,
        secure: bool,
    ) -> CosResult<Self> {
        let mut cloned = self.clone();
        cloned.set_bucket_url(bucket_name, region, secure)?;
        Ok(cloned)
    }

    /// 更新 Bucket URL（同时更新 CI / Fetch / Vector URL）
    ///
    /// 需要 `&mut self`。共享引用或 `Arc` 中的客户端请改用
    /// [`clone_with_bucket`](Self::clone_with_bucket)。
    pub fn set_bucket_url(
        &mut self,
        bucket_name: &str,
        region: Region,
        secure: bool,
    ) -> CosResult<()> {
        let scheme = if secure { "https" } else { "http" };
        let bucket_url = cos_bucket_domain(scheme, bucket_name, &region)?;
        let ci_url = ci_domain(scheme, bucket_name, &region)?;
        let pic_url = pic_domain(scheme, bucket_name, &region)?;
        let fetch_url = cos_fetch_domain(scheme, &region)?;
        let vector_url = cos_vector_domain(scheme, &region)?;
        self.base_url.bucket_url = Some(bucket_url);
        self.base_url.ci_url = Some(ci_url);
        self.base_url.pic_url = Some(pic_url);
        self.base_url.fetch_url = Some(fetch_url);
        self.base_url.vector_url = Some(vector_url);
        Ok(())
    }

    /// 构建指向 Fetch（异步拉取）的完整 URL（如 `/{bucket}/`、`/{bucket}/{taskId}`）
    pub(crate) fn make_fetch_url(&self, path: &str) -> CosResult<Url> {
        let base = self.fetch_url()?;
        let path = path.trim_start_matches('/');
        let url_str = format!("{}/{}", base.as_str().trim_end_matches('/'), path);
        Ok(Url::parse(&url_str)?)
    }

    /// 切换为 Rapid Bucket URL（同时设置 Rapid Service URL，并清空 CI / pic / fetch / vector）
    ///
    /// `bucket_name` 须为 Rapid 完整桶名，如 `examplebucket-x--1250000000`。
    pub fn set_rapid_bucket_url(
        &mut self,
        bucket_name: &str,
        region: Region,
        secure: bool,
    ) -> CosResult<()> {
        let scheme = if secure { "https" } else { "http" };
        let bucket_url = cos_rapid_bucket_domain(scheme, bucket_name, &region)?;
        let service_url = cos_rapid_service_domain(scheme, &region)?;
        self.base_url.bucket_url = Some(bucket_url);
        self.base_url.service_url = Some(service_url);
        self.base_url.ci_url = None;
        self.base_url.pic_url = None;
        self.base_url.fetch_url = None;
        self.base_url.vector_url = None;
        Ok(())
    }

    /// 更新批量处理 URL
    pub fn set_batch_url(&mut self, uin: &str, region: Region, secure: bool) -> CosResult<()> {
        let scheme = if secure { "https" } else { "http" };
        self.base_url.batch_url = Some(cos_batch_domain(scheme, uin, &region)?);
        Ok(())
    }

    /// 更新向量存储账号级 URL
    pub fn set_vector_url(&mut self, region: Region, secure: bool) -> CosResult<()> {
        let scheme = if secure { "https" } else { "http" };
        self.base_url.vector_url = Some(cos_vector_domain(scheme, &region)?);
        Ok(())
    }

    /// 构建指向 Batch 的完整 URL（如 `/jobs`、`/jobs/{id}`）
    #[cfg(feature = "batch")]
    pub(crate) fn make_batch_url(&self, path: &str) -> CosResult<Url> {
        let base = self.batch_url()?;
        let path = path.trim_start_matches('/');
        let url_str = format!("{}/{}", base.as_str().trim_end_matches('/'), path);
        Ok(Url::parse(&url_str)?)
    }

    /// 构建指向向量存储账号级 Host 的完整 URL（如 `/CreateVectorBucket`）
    #[cfg(feature = "vector")]
    pub(crate) fn make_vector_url(&self, path: &str) -> CosResult<Url> {
        let base = self.vector_url()?;
        let path = path.trim_start_matches('/');
        let url_str = format!("{}/{}", base.as_str().trim_end_matches('/'), path);
        Ok(Url::parse(&url_str)?)
    }

    /// 构建指向向量存储桶级 Host 的完整 URL（如 `/_native/_list_namespaces`）
    ///
    /// Host 为 `{bucket}.vectors.{region}.coslake.com`，由账号级 `vector_url` 推导。
    #[cfg(feature = "vector")]
    pub(crate) fn make_vector_bucket_url(&self, bucket: &str, path: &str) -> CosResult<Url> {
        let base = self.vector_url()?;
        let host = base
            .host_str()
            .ok_or_else(|| CosError::InvalidConfig("vector_url host is missing".into()))?;
        let path = path.trim_start_matches('/');
        // Prefer structured builder when host matches `vectors.{region}.coslake.com`.
        if let Some(region_str) = host
            .strip_prefix("vectors.")
            .and_then(|rest| rest.strip_suffix(".coslake.com"))
        {
            let region: Region = region_str
                .parse()
                .map_err(|e| CosError::InvalidConfig(format!("invalid vector region: {e}")))?;
            let mut url = cos_vector_bucket_domain(base.scheme(), bucket, &region)?;
            url.set_path(path);
            return Ok(url);
        }
        // Custom / unknown vector endpoint: prefix bucket onto the configured host.
        let url_str = format!("{}://{bucket}.{host}/{path}", base.scheme());
        Ok(Url::parse(&url_str)?)
    }

    /// 构建指向 CI 的完整 URL（如 `/virus/detect`）
    #[cfg(feature = "ci")]
    pub(crate) fn make_ci_url(&self, path: &str) -> CosResult<Url> {
        let base = self.ci_url()?;
        let path = path.trim_start_matches('/');
        let url_str = format!("{}/{}", base.as_str().trim_end_matches('/'), path);
        Ok(Url::parse(&url_str)?)
    }

    /// 构建账号级 CI URL（`ci.{region}.myqcloud.com`，如 `/cibuckets`）
    ///
    /// 由桶级 Host `{bucket}.ci.{region}.myqcloud.com` 推导。
    #[cfg(any(feature = "ci", test))]
    pub(crate) fn make_ci_account_url(&self, path: &str) -> CosResult<Url> {
        let base = self.ci_url()?;
        let mut url = base.clone();
        if let Some(host) = url.host_str().map(str::to_string)
            && let Some(idx) = host.find(".ci.")
        {
            url.set_host(Some(&host[idx + 1..]))?;
        }
        let path = path.trim_start_matches('/');
        url.set_path(path);
        url.set_query(None);
        Ok(url)
    }

    /// 构建 MetaInsight URL（`{appid}.ci.{region}.myqcloud.com`）
    ///
    /// 由桶级 Host `{bucket}-{appid}.ci.{region}.myqcloud.com` 提取 APPID。
    #[cfg(any(feature = "ci", test))]
    pub(crate) fn make_metainsight_url(&self, path: &str) -> CosResult<Url> {
        let base = self.ci_url()?;
        let mut url = base.clone();
        if let Some(host) = url.host_str().map(str::to_string)
            && let Some(idx) = host.find(".ci.")
        {
            let bucket = &host[..idx];
            let suffix = &host[idx..];
            let appid = bucket.rsplit_once('-').map(|(_, id)| id).unwrap_or(bucket);
            if appid.is_empty() || !appid.chars().all(|c| c.is_ascii_digit()) {
                return Err(CosError::InvalidConfig(format!(
                    "cannot derive MetaInsight APPID from CI host '{host}'"
                )));
            }
            url.set_host(Some(&format!("{appid}{suffix}")))?;
        }
        let path = path.trim_start_matches('/');
        url.set_path(path);
        url.set_query(None);
        Ok(url)
    }

    /// 构建指向 pic 域名的完整 URL（样式管理等）
    #[cfg(feature = "ci")]
    pub(crate) fn make_pic_url(&self, path: &str) -> CosResult<Url> {
        let base = self.pic_url()?;
        let path = path.trim_start_matches('/');
        if path.is_empty() {
            return Ok(base.clone());
        }
        let url_str = format!("{}/{}", base.as_str().trim_end_matches('/'), path);
        Ok(Url::parse(&url_str)?)
    }

    /// 构建指向 Bucket 的完整 URL
    ///
    /// 如果启用了 `object_key_simplify_check`，会自动简化路径中的 `.` 和 `..`
    pub fn make_bucket_url(&self, path: &str) -> CosResult<Url> {
        let base = self.bucket_url()?;
        let clean_path = if self.config.object_key_simplify_check {
            simplify_object_key(path.trim_start_matches('/'))
        } else {
            path.trim_start_matches('/').to_string()
        };
        let encoded_path = url_encode_path(&clean_path);
        let url_str = format!("{}/{}", base.as_str().trim_end_matches('/'), encoded_path);
        Ok(Url::parse(&url_str)?)
    }

    /// 获取对象的访问 URL（不带签名）
    ///
    /// 仅返回对象的完整 URL，不包含任何签名参数
    pub fn object_url(&self, key: &str) -> CosResult<String> {
        Ok(self.make_bucket_url(key)?.to_string())
    }

    /// 从 URL、HTTP 方法和可选选项构建 [`CosRequest`]。
    ///
    /// 绝大多数 API 方法的样板代码都是「解析 options → 组装 CosRequest」这一步，
    /// 此 helper 将其收敛到一处。对于需要覆盖 body（如 `put`）或附加 stream
    /// （如 `put_file`）的场景，调用方可在返回值上进一步调整。
    pub(crate) fn build_request<T: crate::RequestOptions>(
        &self,
        url: Url,
        method: Method,
        opt: Option<&T>,
    ) -> CosResult<CosRequest> {
        let RequestParts {
            headers,
            query,
            body,
            ..
        } = RequestParts::from_options(opt)?;

        Ok(CosRequest::builder()
            .url(url)
            .method(method)
            .headers(headers)
            .query(query)
            .maybe_body(body)
            .build())
    }

    /// 无选项版本的 [`build_request`](Self::build_request)，只需 URL 和方法。
    pub(crate) fn simple_request(&self, url: Url, method: Method) -> CosRequest {
        CosRequest::builder().url(url).method(method).build()
    }

    /// 执行请求并通过 [`FromHttpResponse`] 一次性解析响应
    pub(crate) async fn execute<R: FromHttpResponse>(
        &self,
        req: CosRequest,
    ) -> CosResult<CosResponse<R>> {
        CosResponse::parse(self.send(&req).await?).await
    }

    /// 执行流式请求（不重试）并通过 [`FromHttpResponse`] 解析响应
    ///
    /// 用于 `stream` body：请求体无法克隆重放，只签名并发送一次。
    pub(crate) async fn execute_streaming<R: FromHttpResponse>(
        &self,
        req: CosRequest,
    ) -> CosResult<CosResponse<R>> {
        CosResponse::parse(self.send_streaming(req).await?).await
    }

    /// 发送无签名请求（不带 Authorization / security-token）
    ///
    /// 用于 OPTIONS 预检请求等浏览器自动发起、不携带签名的场景。
    pub(crate) async fn send_unsigned(&self, req: &CosRequest) -> CosResult<Response> {
        let request = reqwest::Request::try_from(req)?;
        self.http_client
            .execute(request)
            .await
            .map_err(CosError::http)
    }

    /// 发送请求（带重试）
    ///
    /// - 每次尝试都重新签名，防止长时间重试后签名过期
    /// - 区分 HTTP 幂等性：幂等方法（GET/HEAD/PUT/DELETE/OPTIONS）以及
    ///   [`CosRequest::retry_server_errors`] 为 `true` 的请求，在 5xx、429 与网络错误时重试；
    ///   其余非幂等方法（POST 等）仅在收到 `429 Too Many Requests` 或连接建立前失败（`is_connect`）时重试
    /// - 支持解析 `Retry-After` 响应头，退避采用带 Equal Jitter 的指数退避并限制最大等待上限
    /// - 若设置了 [`CosConfig::max_elapsed`]，重试等待受剩余预算限制；预算耗尽后返回当前结果
    /// - 当前正在进行的请求不会被该预算中途打断，大文件上传可完成后再决定是否重试
    /// - 最后一次的 5xx/429 响应原样返回，由 `CosResponse` 统一解析为 `CosError::Server`
    #[cfg_attr(
        feature = "tracing",
        tracing::instrument(
            name = "cos.send",
            skip_all,
            fields(method = %req.method, url = %req.url),
        )
    )]
    pub(crate) async fn send(&self, req: &CosRequest) -> CosResult<Response> {
        #[cfg(feature = "tracing")]
        {
            let content_type = req
                .headers
                .as_ref()
                .and_then(|h| h.get("content-type"))
                .and_then(|v| v.to_str().ok());
            tracing::trace!(
                query = ?req.query,
                headers = ?req.headers.as_ref().map(crate::telemetry::redact_headers),
                body = %req
                    .body
                    .as_deref()
                    .map(|b| crate::telemetry::body_log(content_type, b))
                    .unwrap_or_else(|| "<none>".to_string()),
                "COS 请求"
            );
        }

        let retry_server_errors = is_idempotent_method(&req.method) || req.retry_server_errors;
        let mut attempt = 0;
        let started = Instant::now();
        loop {
            let credential = self.credential_snapshot()?;
            let request = req.to_signed_request(&credential, self.config.sign_expire)?;
            let can_retry = attempt < self.config.retry_count;
            let result = self.http_client.execute(request).await;

            let retry_now = match &result {
                Ok(resp) => can_retry && should_retry_status(resp.status(), retry_server_errors),
                Err(e) => can_retry && should_retry_error(e, retry_server_errors),
            };
            if retry_now {
                let delay_override = match &result {
                    Ok(resp) => parse_retry_after(resp.headers()),
                    Err(_) => None,
                };
                attempt += 1;
                let delay = delay_override.unwrap_or_else(|| self.retry_delay(attempt));
                if self.wait_before_retry(started, delay).await {
                    #[cfg(feature = "tracing")]
                    match &result {
                        Ok(resp) => tracing::warn!(
                            status = %resp.status(),
                            attempt,
                            "COS 服务端返回可重试状态码，准备重试"
                        ),
                        Err(e) => tracing::warn!(error = %e, attempt, "COS 请求失败，准备重试"),
                    }
                    continue;
                }
            }

            #[cfg(feature = "tracing")]
            match &result {
                Ok(resp) => tracing::debug!(status = %resp.status(), "COS 响应已返回"),
                Err(e) => tracing::error!(error = %e, "COS 请求最终失败"),
            }
            return result.map_err(CosError::http);
        }
    }

    /// 发送流式请求：只签名并发送一次，不重试。
    ///
    /// 流式 body（`reqwest::Body`）无法克隆重放，无法像 [`send`](Self::send) 那样在
    /// 重试循环中重新签名、重建请求，因此这里消费请求、单次发送。
    pub(crate) async fn send_streaming(&self, req: CosRequest) -> CosResult<Response> {
        #[cfg(feature = "tracing")]
        tracing::trace!(method = %req.method, url = %req.url, query = ?req.query, "COS 流式请求");

        let credential = self.credential_snapshot()?;
        let request = req.into_signed_request(&credential, self.config.sign_expire)?;
        let resp = self
            .http_client
            .execute(request)
            .await
            .map_err(CosError::http)?;

        #[cfg(feature = "tracing")]
        tracing::debug!(status = %resp.status(), "COS 流式响应已返回");

        Ok(resp)
    }

    /// 发送 POST Object 表单请求（带重试）
    ///
    /// POST Object 使用独立的 policy 签名机制，不走统一的 Authorization 签名。
    /// 每次重试都重新计算 policy + 签名并构建新 form。
    ///
    /// - 仅在 `429 Too Many Requests` 或连接建立前失败（`is_connect`）时重试，遵循 `Retry-After` 与指数退避 + Jitter
    /// - 若设置了 [`CosConfig::max_elapsed`]，重试等待受剩余预算限制；预算耗尽后返回当前结果
    /// - 当前正在进行的表单上传不会被该预算中途打断
    /// - 返回的响应需由调用方检查状态码。POST Object 使用
    ///   [`CosResponse::parse_post_object`]，以便把 `success_action_redirect` 的 303 视为成功
    #[cfg_attr(
        feature = "tracing",
        tracing::instrument(
            name = "cos.send_post_form",
            skip_all,
            fields(url = %url),
        )
    )]
    pub(crate) async fn send_post_form<F, Fut>(
        &self,
        url: Url,
        mut build_form: F,
    ) -> CosResult<Response>
    where
        F: FnMut(Credential, crate::AuthTime) -> Fut,
        Fut: std::future::Future<Output = CosResult<reqwest::multipart::Form>>,
    {
        #[cfg(feature = "tracing")]
        tracing::trace!("POST Object 表单请求");

        let mut attempt = 0;
        let started = Instant::now();
        loop {
            let credential = self.credential_snapshot()?;
            let auth_time = crate::AuthTime::new(self.config.sign_expire);
            let form = build_form(credential, auth_time).await?;

            let request = self
                .http_client
                .post(url.clone())
                .multipart(form)
                .build()
                .map_err(CosError::http)?;

            let can_retry = attempt < self.config.retry_count;
            let result = self.http_client.execute(request).await;

            let retry_now = match &result {
                Ok(resp) => can_retry && should_retry_status(resp.status(), false),
                Err(e) => can_retry && should_retry_error(e, false),
            };
            if retry_now {
                let delay_override = match &result {
                    Ok(resp) => parse_retry_after(resp.headers()),
                    Err(_) => None,
                };
                attempt += 1;
                let delay = delay_override.unwrap_or_else(|| self.retry_delay(attempt));
                if self.wait_before_retry(started, delay).await {
                    #[cfg(feature = "tracing")]
                    match &result {
                        Ok(resp) => tracing::warn!(
                            status = %resp.status(),
                            attempt,
                            "POST 表单请求被限流，准备重试"
                        ),
                        Err(e) => {
                            tracing::warn!(error = %e, attempt, "POST 表单请求连接失败，准备重试")
                        }
                    }
                    continue;
                }
            }

            #[cfg(feature = "tracing")]
            match &result {
                Ok(resp) => tracing::debug!(status = %resp.status(), "POST 表单响应已返回"),
                Err(e) => tracing::error!(error = %e, "POST 表单请求最终失败"),
            }
            return result.map_err(CosError::http);
        }
    }

    /// 第 `attempt` 次重试前的等待时间：
    /// `min(retry_interval * 2^(attempt - 1), MAX_RETRY_DELAY)` 并施加 Equal Jitter（`[base/2, base]`）。
    fn retry_delay(&self, attempt: u32) -> Duration {
        compute_retry_delay(self.config.retry_interval, attempt)
    }

    /// 在预算内等待下一次重试。预算耗尽时返回 `false`，调用方应返回当前结果。
    async fn wait_before_retry(&self, started: Instant, delay: Duration) -> bool {
        let Some(delay) = cap_retry_delay(started, self.config.max_elapsed, delay) else {
            return false;
        };
        tokio::time::sleep(delay).await;
        cap_retry_delay(started, self.config.max_elapsed, Duration::ZERO).is_some()
    }
}

/// 单次重试最大等待时间上限，避免大 `retry_count` 导致退避时间失控。
const MAX_RETRY_DELAY: Duration = Duration::from_secs(30);

/// 判断 HTTP 方法是否幂等（GET/HEAD/PUT/DELETE/OPTIONS）。
fn is_idempotent_method(method: &Method) -> bool {
    matches!(
        *method,
        Method::GET | Method::HEAD | Method::PUT | Method::DELETE | Method::OPTIONS
    )
}

/// 判断响应状态码是否可重试：
/// - `429 Too Many Requests` 表示被限流未执行，任意方法均可重试
/// - `5xx` 仅在请求方法幂等时重试
fn should_retry_status(status: StatusCode, idempotent: bool) -> bool {
    status == StatusCode::TOO_MANY_REQUESTS || (idempotent && status.is_server_error())
}

/// 判断传输层错误是否可重试：
/// - 幂等方法所有网络错误均可重试
/// - 非幂等方法仅在连接建立前失败（`is_connect`）时重试
fn should_retry_error(err: &reqwest::Error, idempotent: bool) -> bool {
    idempotent || err.is_connect()
}

/// 按整次调用预算截断重试等待。
///
/// `max_elapsed` 为 `None` 时不限制。预算已耗尽时返回 `None`。
/// 等待时间超过剩余预算时，截成剩余时间。当前正在进行的请求不受该预算打断。
fn cap_retry_delay(
    started: Instant,
    max_elapsed: Option<Duration>,
    delay: Duration,
) -> Option<Duration> {
    let Some(max_elapsed) = max_elapsed else {
        return Some(delay);
    };
    let elapsed = started.elapsed();
    if elapsed >= max_elapsed {
        return None;
    }
    Some(delay.min(max_elapsed - elapsed))
}

/// 解析响应头中的 `Retry-After`（支持十进制秒数），并限制不超过 [`MAX_RETRY_DELAY`]。
fn parse_retry_after(headers: &HeaderMap) -> Option<Duration> {
    let raw = headers
        .get(http::header::RETRY_AFTER)?
        .to_str()
        .ok()?
        .trim();
    let secs = raw.parse::<u64>().ok()?;
    Some(Duration::from_secs(secs).min(MAX_RETRY_DELAY))
}

/// 计算带上限与 Equal Jitter（`[base / 2, base]`）的指数退避时间。
fn compute_retry_delay(base_interval: Duration, attempt: u32) -> Duration {
    let shift = attempt.saturating_sub(1).min(31);
    let factor = 1u32.checked_shl(shift).unwrap_or(u32::MAX);
    let capped = base_interval.saturating_mul(factor).min(MAX_RETRY_DELAY);
    if capped.is_zero() {
        return Duration::ZERO;
    }
    let half = capped / 2;
    let span_nanos = (capped - half).as_nanos() as u64;
    if span_nanos == 0 {
        return capped;
    }
    let mut bytes = [0u8; 8];
    let rand_u64 = if getrandom::fill(&mut bytes).is_ok() {
        u64::from_ne_bytes(bytes)
    } else {
        span_nanos / 2
    };
    half + Duration::from_nanos(rand_u64 % (span_nanos + 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_client(credential: Credential) -> CosClient {
        CosClient::builder().credential(credential).build().unwrap()
    }

    #[test]
    fn custom_http_client_without_proxy_builds() {
        CosClient::builder()
            .credential(Credential::new("id", "key"))
            .http_client(HttpClient::new())
            .build()
            .expect("custom client without proxy should build");
    }

    #[test]
    fn proxy_without_custom_client_builds() {
        CosClient::builder()
            .credential(Credential::new("id", "key"))
            .proxy("http://127.0.0.1:8080")
            .build()
            .expect("proxy without custom client should build");
    }

    #[test]
    fn custom_http_client_rejects_proxy() {
        let err = CosClient::builder()
            .credential(Credential::new("id", "key"))
            .http_client(HttpClient::new())
            .proxy("http://127.0.0.1:8080")
            .build()
            .unwrap_err();
        match err {
            CosError::InvalidConfig(message) => {
                assert!(message.contains("custom http_client"), "{message}");
            }
            other => panic!("expected InvalidConfig, got {other:?}"),
        }
    }

    #[test]
    fn clone_with_bucket_rebinds_urls_and_keeps_original() {
        let client = CosClient::builder()
            .credential(Credential::new("id", "key"))
            .base_url(
                crate::BaseUrl::from_bucket_info("bucket-a-1250000000", Region::Shanghai, true)
                    .unwrap(),
            )
            .build()
            .unwrap();

        let other = client
            .clone_with_bucket("bucket-b-1250000000", Region::Guangzhou, true)
            .unwrap();

        assert_eq!(
            client.bucket_url().unwrap().as_str(),
            "https://bucket-a-1250000000.cos.ap-shanghai.myqcloud.com/"
        );
        assert_eq!(
            other.bucket_url().unwrap().as_str(),
            "https://bucket-b-1250000000.cos.ap-guangzhou.myqcloud.com/"
        );
        assert_eq!(
            other.ci_url().unwrap().as_str(),
            "https://bucket-b-1250000000.ci.ap-guangzhou.myqcloud.com/"
        );
        assert_eq!(
            other.pic_url().unwrap().as_str(),
            "https://bucket-b-1250000000.pic.ap-guangzhou.myqcloud.com/"
        );
        assert_eq!(client.service_url().as_str(), other.service_url().as_str());
        assert!(
            client
                .credential_handle()
                .is_same_slot(&other.credential_handle())
        );

        client
            .set_credential(Credential::new("id-2", "key-2"))
            .unwrap();
        assert_eq!(other.credential().unwrap().secret_id(), "id-2");
    }

    #[test]
    fn clone_with_bucket_rejects_invalid_bucket_name() {
        let client = CosClient::builder()
            .credential(Credential::new("id", "key"))
            .base_url(
                crate::BaseUrl::from_bucket_info("bucket-a-1250000000", Region::Shanghai, true)
                    .unwrap(),
            )
            .build()
            .unwrap();

        let err = client
            .clone_with_bucket("bad bucket", Region::Guangzhou, true)
            .unwrap_err();
        match err {
            CosError::InvalidConfig(message) => {
                assert!(message.contains("bucket_name"), "{message}");
            }
            other => panic!("expected InvalidConfig, got {other:?}"),
        }
        assert_eq!(
            client.bucket_url().unwrap().as_str(),
            "https://bucket-a-1250000000.cos.ap-shanghai.myqcloud.com/"
        );
    }

    #[test]
    fn test_clone_shares_credential_slot() {
        let client = test_client(Credential::new("id-1", "key-1"));
        let cloned = client.clone();

        client
            .set_credential(Credential::new("id-2", "key-2"))
            .unwrap();

        assert_eq!(cloned.credential().unwrap().secret_id(), "id-2");
        assert_eq!(cloned.credential().unwrap().secret_key(), "key-2");
        assert!(
            client
                .credential_handle()
                .is_same_slot(&cloned.credential_handle())
        );
    }

    #[test]
    fn test_builder_credential_handle_shares_slot() {
        let handle = Credential::new("id-1", "key-1").into_handle();
        let a = CosClient::builder()
            .credential_handle(handle.clone())
            .build()
            .unwrap();
        let b = CosClient::builder()
            .credential_handle(handle)
            .build()
            .unwrap();

        a.set_credential(Credential::new("id-2", "key-2")).unwrap();
        assert_eq!(b.credential().unwrap().secret_id(), "id-2");
    }

    #[test]
    fn expired_credential_rejected_for_signing() {
        let handle = Credential::new("id", "key").into_handle();
        handle.replace_expiring(Credential::new("id", "key"), 1);
        let client = CosClient::builder()
            .credential_handle(handle)
            .build()
            .unwrap();
        assert_eq!(client.credential().unwrap().secret_id(), "id");
        let err = client
            .credential_snapshot()
            .expect_err("expired credential should fail signing snapshot");
        match err {
            CosError::Credential(tencent_cloud_common::SdkError::CredentialExpired {
                expired_time,
                ..
            }) => assert_eq!(expired_time, 1),
            other => panic!("expected CredentialExpired, got {other:?}"),
        }
    }

    #[test]
    fn test_make_ci_account_url() {
        let client = CosClient::builder()
            .credential(Credential::new("id", "key"))
            .base_url(
                crate::BaseUrl::from_bucket_info(
                    "examplebucket-1250000000",
                    Region::Guangzhou,
                    true,
                )
                .unwrap(),
            )
            .build()
            .unwrap();
        let url = client.make_ci_account_url("cibuckets").unwrap();
        assert_eq!(
            url.as_str(),
            "https://ci.ap-guangzhou.myqcloud.com/cibuckets"
        );
        let mi = client.make_metainsight_url("dataset").unwrap();
        assert_eq!(
            mi.as_str(),
            "https://1250000000.ci.ap-guangzhou.myqcloud.com/dataset"
        );
    }

    #[test]
    fn test_retry_policy_idempotency_and_status() {
        assert!(is_idempotent_method(&Method::GET));
        assert!(is_idempotent_method(&Method::HEAD));
        assert!(is_idempotent_method(&Method::PUT));
        assert!(is_idempotent_method(&Method::DELETE));
        assert!(is_idempotent_method(&Method::OPTIONS));
        assert!(!is_idempotent_method(&Method::POST));

        // 幂等方法重试 5xx 与 429，不重试 400
        assert!(should_retry_status(StatusCode::INTERNAL_SERVER_ERROR, true));
        assert!(should_retry_status(StatusCode::TOO_MANY_REQUESTS, true));
        assert!(!should_retry_status(StatusCode::BAD_REQUEST, true));

        // 非幂等方法仅重试 429，不重试 5xx
        assert!(should_retry_status(StatusCode::TOO_MANY_REQUESTS, false));
        assert!(!should_retry_status(
            StatusCode::INTERNAL_SERVER_ERROR,
            false
        ));
    }

    #[test]
    fn cap_retry_delay_unlimited_when_unset() {
        let started = Instant::now();
        assert_eq!(
            cap_retry_delay(started, None, Duration::from_secs(8)),
            Some(Duration::from_secs(8))
        );
    }

    #[test]
    fn cap_retry_delay_stops_when_budget_exhausted() {
        let started = Instant::now() - Duration::from_secs(2);
        assert_eq!(
            cap_retry_delay(
                started,
                Some(Duration::from_secs(1)),
                Duration::from_millis(10)
            ),
            None
        );
    }

    #[test]
    fn test_parse_retry_after() {
        let mut headers = HeaderMap::new();
        assert_eq!(parse_retry_after(&headers), None);

        headers.insert(http::header::RETRY_AFTER, "3".parse().unwrap());
        assert_eq!(parse_retry_after(&headers), Some(Duration::from_secs(3)));

        // 超过上限时封顶到 MAX_RETRY_DELAY
        headers.insert(http::header::RETRY_AFTER, "999".parse().unwrap());
        assert_eq!(parse_retry_after(&headers), Some(MAX_RETRY_DELAY));

        headers.insert(http::header::RETRY_AFTER, "not-a-number".parse().unwrap());
        assert_eq!(parse_retry_after(&headers), None);
    }

    #[test]
    fn test_compute_retry_delay_bounds_and_cap() {
        let base = Duration::from_millis(200);
        for _ in 0..32 {
            let d1 = compute_retry_delay(base, 1);
            assert!(d1 >= Duration::from_millis(100) && d1 <= Duration::from_millis(200));

            let d3 = compute_retry_delay(base, 3);
            assert!(d3 >= Duration::from_millis(400) && d3 <= Duration::from_millis(800));

            // 极大 attempt 不会溢出且不超过 MAX_RETRY_DELAY
            let d_huge = compute_retry_delay(base, 100);
            assert!(d_huge >= MAX_RETRY_DELAY / 2 && d_huge <= MAX_RETRY_DELAY);
        }
    }
}
