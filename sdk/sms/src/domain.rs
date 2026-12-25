use tencent_cloud_common::Region;

pub fn get_domain(region: &Option<Region>) -> String {
    tencent_cloud_common::cloud_api_domain("sms", region)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_domain() {
        assert_eq!(
            get_domain(&Some(Region::Beijing)),
            "sms.ap-beijing.tencentcloudapi.com"
        );

        assert_eq!(get_domain(&None), "sms.tencentcloudapi.com");

        assert_eq!(
            get_domain(&Some(Region::Custom("ap-mars".to_string()))),
            "sms.ap-mars.tencentcloudapi.com"
        );
    }
}
