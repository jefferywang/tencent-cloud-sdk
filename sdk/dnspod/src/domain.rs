use tencent_cloud_common::Region;

/// 解析 DNSPod 接入域名。
///
/// - `None`：就近接入 `dnspod.tencentcloudapi.com`
/// - `Some(region)`：`dnspod.{region}.tencentcloudapi.com`
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/56188>
pub fn get_domain(region: &Option<Region>) -> String {
    tencent_cloud_common::cloud_api_domain("dnspod", region)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_domain() {
        assert_eq!(
            get_domain(&Some(Region::Beijing)),
            "dnspod.ap-beijing.tencentcloudapi.com"
        );

        assert_eq!(get_domain(&None), "dnspod.tencentcloudapi.com");

        assert_eq!(
            get_domain(&Some(Region::Custom("ap-mars".to_string()))),
            "dnspod.ap-mars.tencentcloudapi.com"
        );
    }
}
