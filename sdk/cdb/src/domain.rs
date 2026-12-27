use tencent_cloud_common::Region;

/// 解析云数据库 MySQL（CDB）接入域名。
///
/// - `None`：就近地域接入 `cdb.tencentcloudapi.com`（仅非金融区）
/// - `Some(region)`：`cdb.{region}.tencentcloudapi.com`
///
/// 金融区（`ap-shanghai-fsi` / `ap-shenzhen-fsi`）与非金融区隔离，访问金融区时
/// 必须指定对应地域域名，且应与请求 `Region` 一致。
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15832>
pub fn get_domain(region: &Option<Region>) -> String {
    tencent_cloud_common::cloud_api_domain("cdb", region)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_domain() {
        assert_eq!(get_domain(&None), "cdb.tencentcloudapi.com");
        assert_eq!(
            get_domain(&Some(Region::Guangzhou)),
            "cdb.ap-guangzhou.tencentcloudapi.com"
        );
        assert_eq!(
            get_domain(&Some(Region::ShanghaiFSI)),
            "cdb.ap-shanghai-fsi.tencentcloudapi.com"
        );
    }
}
