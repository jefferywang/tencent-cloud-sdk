use url::Url;

use crate::Region;

/// 构建 COS bucket 域名：`{scheme}://{bucket}.cos.{region}.myqcloud.com`
pub(crate) fn cos_bucket_domain(scheme: &str, bucket_name: &str, region: &Region) -> Url {
    Url::parse(&format!(
        "{}://{}.cos.{}.myqcloud.com",
        scheme, bucket_name, region
    ))
    .expect("cos bucket domain must be a valid URL")
}

/// 构建 CI 域名：`{scheme}://{bucket}.ci.{region}.myqcloud.com`
pub(crate) fn ci_domain(scheme: &str, bucket_name: &str, region: &Region) -> Url {
    Url::parse(&format!(
        "{}://{}.ci.{}.myqcloud.com",
        scheme, bucket_name, region
    ))
    .expect("ci domain must be a valid URL")
}

/// 构建图片处理（pic）域名：`{scheme}://{bucket}.pic.{region}.myqcloud.com`
pub(crate) fn pic_domain(scheme: &str, bucket_name: &str, region: &Region) -> Url {
    Url::parse(&format!(
        "{}://{}.pic.{}.myqcloud.com",
        scheme, bucket_name, region
    ))
    .expect("pic domain must be a valid URL")
}

/// 构建 Service 域名：`{scheme}://service.cos.myqcloud.com`
fn service_domain(scheme: &str) -> Url {
    Url::parse(&format!("{}://service.cos.myqcloud.com", scheme))
        .expect("service domain must be a valid URL")
}

/// 构建批量处理域名：`{scheme}://{uin}.cos-control.{region}.myqcloud.com`
pub(crate) fn cos_batch_domain(scheme: &str, uin: &str, region: &Region) -> Url {
    Url::parse(&format!(
        "{}://{}.cos-control.{}.myqcloud.com",
        scheme, uin, region
    ))
    .expect("cos batch domain must be a valid URL")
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
/// let base_url = BaseUrl::from_bucket_info("examplebucket-1250000000", Region::Guangzhou, true);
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
    /// 格式: `https://{bucket-name}-{appid}.cos.{region}.myqcloud.com`
    pub bucket_url: Option<Url>,
    /// Service 操作的基础 URL
    /// 格式: `https://service.cos.myqcloud.com`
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
    /// 异步拉取（FetchURL）操作的基础 URL
    /// 格式: `https://{bucket-name}-{appid}.cos.{region}.myqcloud.com`
    pub fetch_url: Option<Url>,
}

impl BaseUrl {
    /// 从存储桶名称和区域创建 BaseUrl
    ///
    /// # Arguments
    /// * `bucket_name` - 存储桶名称（包含 appid），如 "examplebucket-1250000000"
    /// * `region` - 地域，如 "ap-guangzhou"
    /// * `secure` - 是否使用 HTTPS
    pub fn from_bucket_info(bucket_name: impl Into<String>, region: Region, secure: bool) -> Self {
        let scheme = if secure { "https" } else { "http" };
        let bucket_name = bucket_name.into();
        Self {
            bucket_url: Some(cos_bucket_domain(scheme, &bucket_name, &region)),
            service_url: Some(service_domain(scheme)),
            batch_url: None,
            ci_url: Some(ci_domain(scheme, &bucket_name, &region)),
            pic_url: Some(pic_domain(scheme, &bucket_name, &region)),
            fetch_url: Some(cos_bucket_domain(scheme, &bucket_name, &region)),
        }
    }

    /// 创建仅包含 Service URL 的配置（用于列举 Bucket）
    pub fn service_only(secure: bool) -> Self {
        let scheme = if secure { "https" } else { "http" };
        Self {
            bucket_url: None,
            service_url: Some(service_domain(scheme)),
            batch_url: None,
            ci_url: None,
            pic_url: None,
            fetch_url: None,
        }
    }

    /// 设置批量处理 URL（`{uin}.cos-control.{region}.myqcloud.com`）
    ///
    /// # Arguments
    /// * `uin` - 主账号 UIN（或已授权账号 UIN）
    /// * `region` - 地域
    /// * `secure` - 是否使用 HTTPS
    pub fn with_batch(mut self, uin: impl Into<String>, region: Region, secure: bool) -> Self {
        let scheme = if secure { "https" } else { "http" };
        self.batch_url = Some(cos_batch_domain(scheme, &uin.into(), &region));
        self
    }

    /// 仅包含 Batch URL 的配置（用于批量处理 API）
    pub fn batch_only(uin: impl Into<String>, region: Region, secure: bool) -> Self {
        let scheme = if secure { "https" } else { "http" };
        Self {
            bucket_url: None,
            service_url: Some(service_domain(scheme)),
            batch_url: Some(cos_batch_domain(scheme, &uin.into(), &region)),
            ci_url: None,
            pic_url: None,
            fetch_url: None,
        }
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
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_from_bucket_info() {
        let base = BaseUrl::from_bucket_info("examplebucket-1250000000", Region::Guangzhou, true);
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
            Some("https://examplebucket-1250000000.cos.ap-guangzhou.myqcloud.com/")
        );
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
            .with_batch("100000000001", Region::Chengdu, true);
        assert_eq!(
            base.batch_url.as_ref().map(|u| u.as_str()),
            Some("https://100000000001.cos-control.ap-chengdu.myqcloud.com/")
        );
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
