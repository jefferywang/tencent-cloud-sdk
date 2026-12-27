use tencent_cloud_common::Region;

/// 解析云点播（VOD）接入域名。
///
/// - `None`：就近地域接入 `vod.tencentcloudapi.com`（仅非金融区）
/// - `Some(region)`：`vod.{region}.tencentcloudapi.com`
///
/// 金融区（`ap-shanghai-fsi` / `ap-shenzhen-fsi`）与非金融区隔离，访问金融区时
/// 必须指定对应地域域名，且应与请求 `Region` 一致。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31755>
pub fn get_domain(region: &Option<Region>) -> String {
    tencent_cloud_common::cloud_api_domain("vod", region)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_domain() {
        assert_eq!(
            get_domain(&Some(Region::Beijing)),
            "vod.ap-beijing.tencentcloudapi.com"
        );

        assert_eq!(get_domain(&None), "vod.tencentcloudapi.com");

        assert_eq!(
            get_domain(&Some(Region::ShanghaiFSI)),
            "vod.ap-shanghai-fsi.tencentcloudapi.com"
        );

        assert_eq!(
            get_domain(&Some(Region::ShenzhenFSI)),
            "vod.ap-shenzhen-fsi.tencentcloudapi.com"
        );

        assert_eq!(
            get_domain(&Some(Region::Custom("ap-mars".to_string()))),
            "vod.ap-mars.tencentcloudapi.com"
        );
    }
}
