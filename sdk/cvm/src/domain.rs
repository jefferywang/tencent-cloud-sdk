use tencent_cloud_common::Region;

/// 解析云服务器（CVM）接入域名。
///
/// - `None`：就近地域接入 `cvm.tencentcloudapi.com`（仅非金融区）
/// - `Some(region)`：`cvm.{region}.tencentcloudapi.com`
///
/// 金融区（`ap-shanghai-fsi` / `ap-shenzhen-fsi`）与非金融区隔离，访问金融区时
/// 必须指定对应地域域名，且应与请求 `Region` 一致。
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15691>
pub fn get_domain(region: &Option<Region>) -> String {
    match region {
        Some(region) => format!("cvm.{}.tencentcloudapi.com", region.as_str()),
        None => "cvm.tencentcloudapi.com".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_domain() {
        assert_eq!(
            get_domain(&Some(Region::Beijing)),
            "cvm.ap-beijing.tencentcloudapi.com"
        );

        assert_eq!(get_domain(&None), "cvm.tencentcloudapi.com");

        assert_eq!(
            get_domain(&Some(Region::ShanghaiFSI)),
            "cvm.ap-shanghai-fsi.tencentcloudapi.com"
        );

        assert_eq!(
            get_domain(&Some(Region::ShenzhenFSI)),
            "cvm.ap-shenzhen-fsi.tencentcloudapi.com"
        );

        assert_eq!(
            get_domain(&Some(Region::Custom("ap-mars".to_string()))),
            "cvm.ap-mars.tencentcloudapi.com"
        );
    }
}
