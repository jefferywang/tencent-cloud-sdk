use tencent_cloud_common::Region;

/// 解析 SSL 证书接入域名。
///
/// - `None`：就近接入 `ssl.tencentcloudapi.com`
/// - `Some(region)`：`ssl.{region}.tencentcloudapi.com`
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/41659>
pub fn get_domain(region: &Option<Region>) -> String {
    tencent_cloud_common::cloud_api_domain("ssl", region)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_domain() {
        assert_eq!(
            get_domain(&Some(Region::Beijing)),
            "ssl.ap-beijing.tencentcloudapi.com"
        );

        assert_eq!(get_domain(&None), "ssl.tencentcloudapi.com");

        assert_eq!(
            get_domain(&Some(Region::Custom("ap-mars".to_string()))),
            "ssl.ap-mars.tencentcloudapi.com"
        );
    }
}
