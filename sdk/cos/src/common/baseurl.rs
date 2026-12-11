use url::Url;

use crate::{CosError, CosResult, Region};

/// 校验拼接到域名中的分段（如 bucket 名称、uin、自定义 region）非空且不含非法 host 字符
fn validate_domain_segment(value: &str, name: &str) -> CosResult<()> {
    if value.is_empty()
        || value.bytes().any(|b| {
            b.is_ascii_whitespace() || matches!(b, b'/' | b'?' | b'#' | b'@' | b':' | b'\\')
        })
    {
        return Err(CosError::InvalidConfig(format!(
            "invalid {name} for COS domain: {value:?}"
        )));
    }
    Ok(())
}

/// 构建 COS bucket 域名：`{scheme}://{bucket}.cos.{region}.myqcloud.com`
pub(crate) fn cos_bucket_domain(
    scheme: &str,
    bucket_name: &str,
    region: &Region,
) -> CosResult<Url> {
    validate_domain_segment(bucket_name, "bucket_name")?;
    validate_domain_segment(region.as_str(), "region")?;
    Ok(Url::parse(&format!(
        "{scheme}://{bucket_name}.cos.{region}.myqcloud.com"
    ))?)
}

/// 构建 Rapid Bucket 域名：`{scheme}://{bucket}.cosrapid.{region}.myqcloud.com`
///
/// `bucket_name` 须为 Rapid 完整桶名，格式如 `examplebucket-x--1250000000`。
pub(crate) fn cos_rapid_bucket_domain(
    scheme: &str,
    bucket_name: &str,
    region: &Region,
) -> CosResult<Url> {
    validate_domain_segment(bucket_name, "bucket_name")?;
    validate_domain_segment(region.as_str(), "region")?;
    Ok(Url::parse(&format!(
        "{scheme}://{bucket_name}.cosrapid.{region}.myqcloud.com"
    ))?)
}

/// 构建 CI 域名：`{scheme}://{bucket}.ci.{region}.myqcloud.com`
pub(crate) fn ci_domain(scheme: &str, bucket_name: &str, region: &Region) -> CosResult<Url> {
    validate_domain_segment(bucket_name, "bucket_name")?;
    validate_domain_segment(region.as_str(), "region")?;
    Ok(Url::parse(&format!(
        "{scheme}://{bucket_name}.ci.{region}.myqcloud.com"
    ))?)
}

/// 构建图片处理（pic）域名：`{scheme}://{bucket}.pic.{region}.myqcloud.com`
pub(crate) fn pic_domain(scheme: &str, bucket_name: &str, region: &Region) -> CosResult<Url> {
    validate_domain_segment(bucket_name, "bucket_name")?;
    validate_domain_segment(region.as_str(), "region")?;
    Ok(Url::parse(&format!(
        "{scheme}://{bucket_name}.pic.{region}.myqcloud.com"
    ))?)
}

/// 构建 Service 域名：`{scheme}://service.cos.myqcloud.com`
fn service_domain(scheme: &str) -> Url {
    Url::parse(&format!("{scheme}://service.cos.myqcloud.com"))
        .expect("service domain must be a valid URL")
}

/// 构建 Rapid Service 域名：`{scheme}://service.cosrapid.{region}.myqcloud.com`
///
/// Rapid GetService 按地域列举，Host 必须带 Region。
pub(crate) fn cos_rapid_service_domain(scheme: &str, region: &Region) -> CosResult<Url> {
    validate_domain_segment(region.as_str(), "region")?;
    Ok(Url::parse(&format!(
        "{scheme}://service.cosrapid.{region}.myqcloud.com"
    ))?)
}

/// 构建批量处理域名：`{scheme}://{uin}.cos-control.{region}.myqcloud.com`
pub(crate) fn cos_batch_domain(scheme: &str, uin: &str, region: &Region) -> CosResult<Url> {
    validate_domain_segment(uin, "uin")?;
    validate_domain_segment(region.as_str(), "region")?;
    Ok(Url::parse(&format!(
        "{scheme}://{uin}.cos-control.{region}.myqcloud.com"
    ))?)
}

/// 构建异步拉取（Fetch）域名：`{scheme}://{region}.migration.myqcloud.com`
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/53420>
pub(crate) fn cos_fetch_domain(scheme: &str, region: &Region) -> CosResult<Url> {
    validate_domain_segment(region.as_str(), "region")?;
    Ok(Url::parse(&format!(
        "{scheme}://{region}.migration.myqcloud.com"
    ))?)
}

/// 构建向量存储账号级域名：`{scheme}://vectors.{region}.coslake.com`
pub(crate) fn cos_vector_domain(scheme: &str, region: &Region) -> CosResult<Url> {
    validate_domain_segment(region.as_str(), "region")?;
    Ok(Url::parse(&format!(
        "{scheme}://vectors.{region}.coslake.com"
    ))?)
}

/// 构建向量存储桶级域名：`{scheme}://{bucket}.vectors.{region}.coslake.com`
#[cfg(any(feature = "vector", test))]
pub(crate) fn cos_vector_bucket_domain(
    scheme: &str,
    bucket: &str,
    region: &Region,
) -> CosResult<Url> {
    validate_domain_segment(bucket, "bucket")?;
    validate_domain_segment(region.as_str(), "region")?;
    Ok(Url::parse(&format!(
        "{scheme}://{bucket}.vectors.{region}.coslake.com"
    ))?)
}

const DEFAULT_SERVICE_URL: &str = "https://service.cos.myqcloud.com";

/// COS 基础 URL 配置
///
/// URL 在构造时一次性解析为 [`Url`]，后续使用无需重复 parse。
///
/// 示例：
/// ```
/// use tencent_cloud_cos::BaseUrl;
/// use tencent_cloud_cos::Region;
///
/// // 从存储桶名称和区域创建 BaseUrl
/// let base_url = BaseUrl::from_bucket_info("examplebucket-1250000000", Region::Guangzhou, true).unwrap();
///
/// // Rapid Bucket（高性能桶）
/// let rapid = BaseUrl::from_rapid_bucket_info(
///     "examplebucket-x--1250000000",
///     Region::Guangzhou,
///     true,
/// ).unwrap();
///
/// // 创建仅包含 Service URL 的配置（用于列举 Bucket）
/// let base_url = BaseUrl::service_only(true);
///
/// // 默认 base url，即仅包含 Service URL 的配置（用于列举 Bucket）
/// let base_url = BaseUrl::default();
/// ```
#[derive(Debug, Clone)]
pub struct BaseUrl {
    /// Bucket 和 Object 操作的基础 URL
    ///
    /// - 经典 COS：`https://{bucket-name}-{appid}.cos.{region}.myqcloud.com`
    /// - Rapid：`https://{bucket-name}-x--{appid}.cosrapid.{region}.myqcloud.com`
    pub bucket_url: Option<Url>,
    /// Service 操作的基础 URL
    ///
    /// - 经典 COS：`https://service.cos.myqcloud.com`
    /// - Rapid：`https://service.cosrapid.{region}.myqcloud.com`
    pub service_url: Option<Url>,
    /// 批量处理（Batch）操作的基础 URL
    ///
    /// 格式: `https://{uin}.cos-control.{region}.myqcloud.com`
    pub batch_url: Option<Url>,
    /// CI（万象）操作的基础 URL
    /// 格式: `https://{bucket-name}-{appid}.ci.{region}.myqcloud.com`
    pub ci_url: Option<Url>,
    /// 图片样式等 pic 域名操作的基础 URL
    /// 格式: `https://{bucket-name}-{appid}.pic.{region}.myqcloud.com`
    pub pic_url: Option<Url>,
    /// 异步拉取（Fetch）操作的基础 URL
    ///
    /// 格式: `https://{region}.migration.myqcloud.com`
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/53421>
    pub fetch_url: Option<Url>,
    /// 向量存储账号级基础 URL
    ///
    /// 格式: `https://vectors.{region}.coslake.com`
    pub vector_url: Option<Url>,
}

impl BaseUrl {
    /// 从存储桶名称和区域创建 BaseUrl
    ///
    /// # Arguments
    /// * `bucket_name` - 存储桶名称（包含 appid），如 "examplebucket-1250000000"
    /// * `region` - 地域，如 "ap-guangzhou"
    /// * `secure` - 是否使用 HTTPS
    pub fn from_bucket_info(
        bucket_name: impl Into<String>,
        region: Region,
        secure: bool,
    ) -> CosResult<Self> {
        let scheme = if secure { "https" } else { "http" };
        let bucket_name = bucket_name.into();
        Ok(Self {
            bucket_url: Some(cos_bucket_domain(scheme, &bucket_name, &region)?),
            service_url: Some(service_domain(scheme)),
            batch_url: None,
            ci_url: Some(ci_domain(scheme, &bucket_name, &region)?),
            pic_url: Some(pic_domain(scheme, &bucket_name, &region)?),
            fetch_url: Some(cos_fetch_domain(scheme, &region)?),
            vector_url: Some(cos_vector_domain(scheme, &region)?),
        })
    }

    /// 从 Rapid Bucket 名称和区域创建 BaseUrl
    ///
    /// 设置：
    /// - [`Self::bucket_url`] → `{bucket}.cosrapid.{region}.myqcloud.com`
    /// - [`Self::service_url`] → `service.cosrapid.{region}.myqcloud.com`
    ///
    /// Rapid 不走 CI / pic / Fetch 域名，对应字段保持 `None`。
    ///
    /// # Arguments
    /// * `bucket_name` - Rapid 完整桶名，如 `examplebucket-x--1250000000`
    /// * `region` - 地域
    /// * `secure` - 是否使用 HTTPS
    pub fn from_rapid_bucket_info(
        bucket_name: impl Into<String>,
        region: Region,
        secure: bool,
    ) -> CosResult<Self> {
        let scheme = if secure { "https" } else { "http" };
        let bucket_name = bucket_name.into();
        Ok(Self {
            bucket_url: Some(cos_rapid_bucket_domain(scheme, &bucket_name, &region)?),
            service_url: Some(cos_rapid_service_domain(scheme, &region)?),
            batch_url: None,
            ci_url: None,
            pic_url: None,
            fetch_url: None,
            vector_url: None,
        })
    }

    /// 创建仅包含经典 COS Service URL 的配置（用于列举 Bucket）
    pub fn service_only(secure: bool) -> Self {
        let scheme = if secure { "https" } else { "http" };
        Self {
            bucket_url: None,
            service_url: Some(service_domain(scheme)),
            batch_url: None,
            ci_url: None,
            pic_url: None,
            fetch_url: None,
            vector_url: None,
        }
    }

    /// 创建仅包含 Rapid Service URL 的配置（用于 Rapid GetService）
    ///
    /// Rapid 列举按地域隔离，Host 为 `service.cosrapid.{region}.myqcloud.com`。
    pub fn rapid_service_only(region: Region, secure: bool) -> CosResult<Self> {
        let scheme = if secure { "https" } else { "http" };
        Ok(Self {
            bucket_url: None,
            service_url: Some(cos_rapid_service_domain(scheme, &region)?),
            batch_url: None,
            ci_url: None,
            pic_url: None,
            fetch_url: None,
            vector_url: None,
        })
    }

    /// 将当前配置切换为指定 Rapid Bucket（覆盖 `bucket_url` / `service_url`）
    ///
    /// 会清空 `ci_url` / `pic_url` / `fetch_url`（Rapid 不适用）；`batch_url` 保留不变。
    pub fn with_rapid_bucket(
        mut self,
        bucket_name: impl Into<String>,
        region: Region,
        secure: bool,
    ) -> CosResult<Self> {
        let scheme = if secure { "https" } else { "http" };
        let bucket_name = bucket_name.into();
        self.bucket_url = Some(cos_rapid_bucket_domain(scheme, &bucket_name, &region)?);
        self.service_url = Some(cos_rapid_service_domain(scheme, &region)?);
        self.ci_url = None;
        self.pic_url = None;
        self.fetch_url = None;
        self.vector_url = None;
        Ok(self)
    }

    /// 设置批量处理 URL（`{uin}.cos-control.{region}.myqcloud.com`）
    ///
    /// # Arguments
    /// * `uin` - 主账号 UIN（或已授权账号 UIN）
    /// * `region` - 地域
    /// * `secure` - 是否使用 HTTPS
    pub fn with_batch(
        mut self,
        uin: impl Into<String>,
        region: Region,
        secure: bool,
    ) -> CosResult<Self> {
        let scheme = if secure { "https" } else { "http" };
        self.batch_url = Some(cos_batch_domain(scheme, &uin.into(), &region)?);
        Ok(self)
    }

    /// 设置向量存储账号级 URL（`vectors.{region}.coslake.com`）
    pub fn with_vector(mut self, region: Region, secure: bool) -> CosResult<Self> {
        let scheme = if secure { "https" } else { "http" };
        self.vector_url = Some(cos_vector_domain(scheme, &region)?);
        Ok(self)
    }

    /// 仅包含 Batch URL 的配置（用于批量处理 API）
    pub fn batch_only(uin: impl Into<String>, region: Region, secure: bool) -> CosResult<Self> {
        let scheme = if secure { "https" } else { "http" };
        Ok(Self {
            bucket_url: None,
            service_url: Some(service_domain(scheme)),
            batch_url: Some(cos_batch_domain(scheme, &uin.into(), &region)?),
            ci_url: None,
            pic_url: None,
            fetch_url: None,
            vector_url: None,
        })
    }

    /// 仅包含向量存储账号级 URL 的配置
    pub fn vector_only(region: Region, secure: bool) -> CosResult<Self> {
        let scheme = if secure { "https" } else { "http" };
        Ok(Self {
            bucket_url: None,
            service_url: Some(service_domain(scheme)),
            batch_url: None,
            ci_url: None,
            pic_url: None,
            fetch_url: None,
            vector_url: Some(cos_vector_domain(scheme, &region)?),
        })
    }
}

impl Default for BaseUrl {
    fn default() -> Self {
        Self {
            bucket_url: None,
            service_url: Some(Url::parse(DEFAULT_SERVICE_URL).expect("default service url")),
            batch_url: None,
            ci_url: None,
            pic_url: None,
            fetch_url: None,
            vector_url: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_from_bucket_info() {
        let base =
            BaseUrl::from_bucket_info("examplebucket-1250000000", Region::Guangzhou, true).unwrap();
        assert_eq!(
            base.bucket_url.as_ref().map(|u| u.as_str()),
            Some("https://examplebucket-1250000000.cos.ap-guangzhou.myqcloud.com/")
        );
        assert_eq!(
            base.service_url.as_ref().map(|u| u.as_str()),
            Some("https://service.cos.myqcloud.com/")
        );
        assert!(base.batch_url.is_none());
        assert_eq!(
            base.ci_url.as_ref().map(|u| u.as_str()),
            Some("https://examplebucket-1250000000.ci.ap-guangzhou.myqcloud.com/")
        );
        assert_eq!(
            base.pic_url.as_ref().map(|u| u.as_str()),
            Some("https://examplebucket-1250000000.pic.ap-guangzhou.myqcloud.com/")
        );
        assert_eq!(
            base.fetch_url.as_ref().map(|u| u.as_str()),
            Some("https://ap-guangzhou.migration.myqcloud.com/")
        );
        assert_eq!(
            base.vector_url.as_ref().map(|u| u.as_str()),
            Some("https://vectors.ap-guangzhou.coslake.com/")
        );
    }

    #[test]
    fn test_vector_domains() {
        let account = cos_vector_domain("https", &Region::Guangzhou).unwrap();
        assert_eq!(
            account.as_str(),
            "https://vectors.ap-guangzhou.coslake.com/"
        );
        let bucket =
            cos_vector_bucket_domain("https", "examplebucket-1250000000", &Region::Guangzhou)
                .unwrap();
        assert_eq!(
            bucket.as_str(),
            "https://examplebucket-1250000000.vectors.ap-guangzhou.coslake.com/"
        );
        let only = BaseUrl::vector_only(Region::Shanghai, true).unwrap();
        assert_eq!(
            only.vector_url.as_ref().map(|u| u.as_str()),
            Some("https://vectors.ap-shanghai.coslake.com/")
        );
    }

    #[test]
    fn test_from_rapid_bucket_info() {
        let base =
            BaseUrl::from_rapid_bucket_info("examplebucket-x--1250000000", Region::Guangzhou, true)
                .unwrap();
        assert_eq!(
            base.bucket_url.as_ref().map(|u| u.as_str()),
            Some("https://examplebucket-x--1250000000.cosrapid.ap-guangzhou.myqcloud.com/")
        );
        assert_eq!(
            base.service_url.as_ref().map(|u| u.as_str()),
            Some("https://service.cosrapid.ap-guangzhou.myqcloud.com/")
        );
        assert!(base.batch_url.is_none());
        assert!(base.ci_url.is_none());
        assert!(base.pic_url.is_none());
        assert!(base.fetch_url.is_none());
    }

    #[test]
    fn test_rapid_service_only() {
        let base = BaseUrl::rapid_service_only(Region::Shanghai, true).unwrap();
        assert!(base.bucket_url.is_none());
        assert_eq!(
            base.service_url.as_ref().map(|u| u.as_str()),
            Some("https://service.cosrapid.ap-shanghai.myqcloud.com/")
        );
    }

    #[test]
    fn test_with_rapid_bucket() {
        let base = BaseUrl::from_bucket_info("examplebucket-1250000000", Region::Chengdu, true)
            .unwrap()
            .with_batch("100000000001", Region::Chengdu, true)
            .unwrap()
            .with_rapid_bucket("examplebucket-x--1250000000", Region::Guangzhou, true)
            .unwrap();
        assert_eq!(
            base.bucket_url.as_ref().map(|u| u.as_str()),
            Some("https://examplebucket-x--1250000000.cosrapid.ap-guangzhou.myqcloud.com/")
        );
        assert_eq!(
            base.service_url.as_ref().map(|u| u.as_str()),
            Some("https://service.cosrapid.ap-guangzhou.myqcloud.com/")
        );
        assert_eq!(
            base.batch_url.as_ref().map(|u| u.as_str()),
            Some("https://100000000001.cos-control.ap-chengdu.myqcloud.com/")
        );
        assert!(base.ci_url.is_none());
        assert!(base.pic_url.is_none());
        assert!(base.fetch_url.is_none());
    }

    #[test]
    fn test_new_service_only() {
        let base = BaseUrl::service_only(true);
        assert!(base.bucket_url.is_none());
        assert_eq!(
            base.service_url.as_ref().map(|u| u.as_str()),
            Some("https://service.cos.myqcloud.com/")
        );
    }

    #[test]
    fn test_with_batch() {
        let base = BaseUrl::from_bucket_info("examplebucket-1250000000", Region::Chengdu, true)
            .unwrap()
            .with_batch("100000000001", Region::Chengdu, true)
            .unwrap();
        assert_eq!(
            base.batch_url.as_ref().map(|u| u.as_str()),
            Some("https://100000000001.cos-control.ap-chengdu.myqcloud.com/")
        );
    }

    #[test]
    fn test_invalid_inputs_return_err_instead_of_panic() {
        assert!(BaseUrl::from_bucket_info("bad bucket", Region::Guangzhou, true).is_err());
        assert!(BaseUrl::from_bucket_info("", Region::Guangzhou, true).is_err());
        assert!(BaseUrl::from_bucket_info("evil.com/path", Region::Guangzhou, true).is_err());
        assert!(
            BaseUrl::from_bucket_info("ok-1250000000", Region::Custom("bad region".into()), true)
                .is_err()
        );
        assert!(BaseUrl::batch_only("bad uin", Region::Guangzhou, true).is_err());
        assert!(BaseUrl::vector_only(Region::Custom("bad/region".into()), true).is_err());
    }

    #[test]
    fn test_new_default() {
        let base = BaseUrl::default();
        assert!(base.bucket_url.is_none());
        assert_eq!(
            base.service_url.as_ref().map(|u| u.as_str()),
            Some("https://service.cos.myqcloud.com/")
        );
    }
}
