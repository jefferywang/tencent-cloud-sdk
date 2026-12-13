use tencent_cloud_common::Region;

/// 解析轻量应用服务器（Lighthouse）接入域名。
///
/// - `None`：就近地域接入 `lighthouse.tencentcloudapi.com`（仅非金融区）
/// - `Some(region)`：`lighthouse.{region}.tencentcloudapi.com`
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/47579>
pub fn get_domain(region: &Option<Region>) -> String {
    match region {
        Some(region) => format!("lighthouse.{}.tencentcloudapi.com", region.as_str()),
        None => "lighthouse.tencentcloudapi.com".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_domain() {
        assert_eq!(
            get_domain(&Some(Region::Beijing)),
            "lighthouse.ap-beijing.tencentcloudapi.com"
        );
        assert_eq!(get_domain(&None), "lighthouse.tencentcloudapi.com");
        assert_eq!(
            get_domain(&Some(Region::Custom("ap-mars".to_string()))),
            "lighthouse.ap-mars.tencentcloudapi.com"
        );
    }
}
