use tencent_cloud_common::Region;

pub fn get_domain(region: &Option<Region>) -> String {
    match region {
        Some(region) => format!("captcha.{}.tencentcloudapi.com", region.as_str()),
        None => "captcha.tencentcloudapi.com".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_domain() {
        assert_eq!(
            get_domain(&Some(Region::Beijing)),
            "captcha.ap-beijing.tencentcloudapi.com"
        );

        assert_eq!(get_domain(&None), "captcha.tencentcloudapi.com");

        assert_eq!(
            get_domain(&Some(Region::Custom("ap-mars".to_string()))),
            "captcha.ap-mars.tencentcloudapi.com"
        );
    }
}
