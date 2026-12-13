use tencent_cloud_common::Region;

/// 解析容器服务（TKE）接入域名。
///
/// - `None`：就近地域接入 `tke.tencentcloudapi.com`（仅非金融区）
/// - `Some(region)`：`tke.{region}.tencentcloudapi.com`
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/31853>
pub fn get_domain(region: &Option<Region>) -> String {
    match region {
        Some(region) => format!("tke.{}.tencentcloudapi.com", region.as_str()),
        None => "tke.tencentcloudapi.com".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_domain() {
        assert_eq!(
            get_domain(&Some(Region::Beijing)),
            "tke.ap-beijing.tencentcloudapi.com"
        );
        assert_eq!(get_domain(&None), "tke.tencentcloudapi.com");
        assert_eq!(
            get_domain(&Some(Region::Custom("ap-mars".to_string()))),
            "tke.ap-mars.tencentcloudapi.com"
        );
    }
}
