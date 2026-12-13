use tencent_cloud_common::Region;

/// 解析 EdgeOne（TEO）接入域名。
///
/// - `None`：就近接入 `teo.tencentcloudapi.com`
/// - `Some(region)`：`teo.{region}.tencentcloudapi.com`
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80742>
pub fn get_domain(region: &Option<Region>) -> String {
    match region {
        Some(region) => format!("teo.{}.tencentcloudapi.com", region.as_str()),
        None => "teo.tencentcloudapi.com".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_domain() {
        assert_eq!(
            get_domain(&Some(Region::Beijing)),
            "teo.ap-beijing.tencentcloudapi.com"
        );

        assert_eq!(get_domain(&None), "teo.tencentcloudapi.com");

        assert_eq!(
            get_domain(&Some(Region::Custom("ap-mars".to_string()))),
            "teo.ap-mars.tencentcloudapi.com"
        );
    }
}
