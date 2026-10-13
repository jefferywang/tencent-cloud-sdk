use crate::Region;

/// COS 基础 URL 配置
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
    pub bucket_url: Option<String>,
    /// Service 操作的基础 URL
    /// 格式: `https://service.cos.myqcloud.com`
    pub service_url: Option<String>,
    /// Batch 操作的基础 URL
    pub batch_url: Option<String>,
    /// CI（万象）操作的基础 URL
    /// 格式: `https://{bucket-name}-{appid}.ci.{region}.myqcloud.com`
    pub ci_url: Option<String>,
    /// 异步拉取（FetchURL）操作的基础 URL
    /// 格式: `https://{bucket-name}-{appid}.cos.{region}.myqcloud.com`
    pub fetch_url: Option<String>,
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
            bucket_url: Some(format!(
                "{}://{}.cos.{}.myqcloud.com",
                scheme, bucket_name, region
            )),
            service_url: Some(format!("{}://service.cos.myqcloud.com", scheme)),
            batch_url: None,
            ci_url: Some(format!(
                "{}://{}.ci.{}.myqcloud.com",
                scheme, bucket_name, region
            )),
            fetch_url: Some(format!(
                "{}://{}.cos.{}.myqcloud.com",
                scheme, bucket_name, region
            )),
        }
    }

    /// 创建仅包含 Service URL 的配置（用于列举 Bucket）
    pub fn service_only(secure: bool) -> Self {
        let scheme = if secure { "https" } else { "http" };
        Self {
            bucket_url: None,
            service_url: Some(format!("{}://service.cos.myqcloud.com", scheme)),
            batch_url: None,
            ci_url: None,
            fetch_url: None,
        }
    }
}

impl Default for BaseUrl {
    fn default() -> Self {
        Self {
            bucket_url: None,
            service_url: Some("https://service.cos.myqcloud.com".to_string()),
            batch_url: None,
            ci_url: None,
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
            base.bucket_url,
            Some("https://examplebucket-1250000000.cos.ap-guangzhou.myqcloud.com".to_string())
        );
        assert_eq!(
            base.service_url,
            Some("https://service.cos.myqcloud.com".to_string())
        );
        assert_eq!(base.batch_url, None);
        assert_eq!(
            base.ci_url,
            Some("https://examplebucket-1250000000.ci.ap-guangzhou.myqcloud.com".to_string())
        );
        assert_eq!(
            base.fetch_url,
            Some("https://examplebucket-1250000000.cos.ap-guangzhou.myqcloud.com".to_string())
        );
    }

    #[test]
    fn test_new_service_only() {
        let base = BaseUrl::service_only(true);
        assert_eq!(base.bucket_url, None);
        assert_eq!(
            base.service_url,
            Some("https://service.cos.myqcloud.com".to_string())
        );
    }

    #[test]
    fn test_new_default() {
        let base = BaseUrl::default();
        assert_eq!(base.bucket_url, None);
        assert_eq!(
            base.service_url,
            Some("https://service.cos.myqcloud.com".to_string())
        );
    }
}
