//! Bucket GetMeta（聚合 HEAD + 多项配置 GET）

use crate::{
    CosError, CosResponse, CosResult,
    bucket::{BucketGetMetadataResult, BucketService},
    is_not_found_error,
};

impl<'a> BucketService<'a> {
    /// 聚合获取存储桶元数据与常用配置
    ///
    /// SDK 高级封装（非独立 REST）：先 [`head`](Self::head)，再依次拉取加密 / ACL /
    /// Website / Logging / CORS / Versioning / Lifecycle / 智能分层 / Tagging /
    /// Object Lock / Replication。单项配置不存在（HTTP 404）时对应字段为 `None`。
    ///
    /// # Arguments
    /// * `bucket_name` - 使用自定义域名时必须传入桶名（`<name>-<APPID>`）；标准
    ///   `*.cos.*.myqcloud.com` / `*.cosrapid.*` 域名可省略，从 Host 解析。
    pub async fn get_meta(&self, bucket_name: Option<&str>) -> CosResult<BucketGetMetadataResult> {
        let bucket_url = self.client.bucket_url()?;
        let host = bucket_url
            .host_str()
            .ok_or_else(|| CosError::InvalidConfig("bucket_url missing host".into()))?;

        let head = self.head().await?;

        let (name, location) = if let Some((name, region)) = parse_standard_bucket_host(host) {
            (name, region)
        } else {
            let name = bucket_name.filter(|n| is_bucket_appid(n)).ok_or_else(|| {
                CosError::InvalidParameter(
                    "custom domain requires bucket_name as <name>-<APPID>".into(),
                )
            })?;
            let location = head
                .data
                .region
                .as_ref()
                .map(|r| r.to_string())
                .filter(|s| !s.is_empty())
                .ok_or_else(|| {
                    CosError::InvalidConfig(
                        "custom domain Head Bucket missing x-cos-bucket-region".into(),
                    )
                })?;
            (name.to_string(), location)
        };

        let mut meta = BucketGetMetadataResult {
            bucket_url: format!("https://{name}.cos.{location}.myqcloud.com"),
            bucket_name: name,
            location,
            maz: head.data.az_type.as_deref() == Some("MAZ"),
            ofs: head.data.arch.as_deref() == Some("OFS"),
            ..Default::default()
        };

        meta.encryption = optional_config(self.get_encryption()).await?;
        meta.acl = optional_config(self.get_acl()).await?;
        meta.website = optional_config(self.get_website()).await?;
        meta.logging = optional_config(self.get_logging()).await?;
        meta.cors = optional_config(self.get_cors()).await?;
        meta.versioning = optional_config(self.get_versioning()).await?;
        meta.lifecycle = optional_config(self.get_lifecycle()).await?;
        meta.intelligent_tiering = optional_config(self.list_intelligent_tiering()).await?;
        meta.tagging = optional_config(self.get_tagging()).await?;
        meta.object_lock = optional_config(self.get_object_lock()).await?;
        meta.replication = optional_config(self.get_replication()).await?;

        Ok(meta)
    }
}

async fn optional_config<T>(
    fut: impl std::future::Future<Output = CosResult<CosResponse<T>>>,
) -> CosResult<Option<T>> {
    match fut.await {
        Ok(resp) => Ok(Some(resp.data)),
        Err(e) if is_not_found_error(&e) => Ok(None),
        Err(e) => Err(e),
    }
}

/// 标准 COS/CI Host 时解析 `(bucket, region)`
fn parse_standard_bucket_host(host: &str) -> Option<(String, String)> {
    let host = host.split(':').next().unwrap_or(host);
    let parts: Vec<&str> = host.split('.').collect();
    // {bucket}.{cos|cosrapid|...}.{region}.myqcloud.com
    if parts.len() < 5 {
        return None;
    }
    let svc = parts[1];
    if !matches!(
        svc,
        "cos" | "cosrapid" | "cos-internal" | "cos-website" | "ci" | "file"
    ) {
        return None;
    }
    let domain = parts[3..].join(".");
    if domain != "myqcloud.com" && domain != "tencentcos.cn" {
        return None;
    }
    Some((parts[0].to_string(), parts[2].to_string()))
}

fn is_bucket_appid(name: &str) -> bool {
    // <name>-<APPID>，APPID 为数字
    let Some((prefix, appid)) = name.rsplit_once('-') else {
        return false;
    };
    !prefix.is_empty()
        && !appid.is_empty()
        && appid.chars().all(|c| c.is_ascii_digit())
        && prefix
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_standard_bucket_host() {
        let (b, r) =
            parse_standard_bucket_host("examplebucket-1250000000.cos.ap-guangzhou.myqcloud.com")
                .unwrap();
        assert_eq!(b, "examplebucket-1250000000");
        assert_eq!(r, "ap-guangzhou");

        let (b, r) = parse_standard_bucket_host(
            "examplebucket-x--1250000000.cosrapid.ap-shanghai.myqcloud.com",
        )
        .unwrap();
        assert_eq!(b, "examplebucket-x--1250000000");
        assert_eq!(r, "ap-shanghai");

        assert!(parse_standard_bucket_host("cdn.example.com").is_none());
    }

    #[test]
    fn test_is_bucket_appid() {
        assert!(is_bucket_appid("examplebucket-1250000000"));
        assert!(is_bucket_appid("examplebucket-x--1250000000"));
        assert!(!is_bucket_appid("examplebucket"));
        assert!(!is_bucket_appid("-1250000000"));
    }
}
