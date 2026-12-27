use tencent_cloud_common::Region;

/// CLS AI 接口的公网接入域名。`ChatCompletions` 默认使用该域名。
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/130043>
pub const AI_ENDPOINT: &str = "cls.ai.tencentcloudapi.com";

/// CLS AI 接口的内网接入域名，仅限腾讯云 VPC 内访问。
///
/// 通过 [`crate::ClsClient::builder`] 的 `ai_endpoint(...)` 设置。
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/130043>
pub const AI_INTERNAL_ENDPOINT: &str = "cls.ai.internal.tencentcloudapi.com";

/// 解析日志服务（CLS）接入域名。
///
/// - `None`：就近地域接入 `cls.tencentcloudapi.com`（仅非金融区）
/// - `Some(region)`：`cls.{region}.tencentcloudapi.com`
///
/// 金融区（`ap-shanghai-fsi` / `ap-shenzhen-fsi`）与非金融区隔离，访问金融区时
/// 必须指定对应地域域名，且应与请求 `Region` 一致。
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56473>
pub fn get_domain(region: &Option<Region>) -> String {
    tencent_cloud_common::cloud_api_domain("cls", region)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_domain() {
        assert_eq!(get_domain(&None), "cls.tencentcloudapi.com");
        assert_eq!(
            get_domain(&Some(Region::Guangzhou)),
            "cls.ap-guangzhou.tencentcloudapi.com"
        );
        assert_eq!(
            get_domain(&Some(Region::ShanghaiFSI)),
            "cls.ap-shanghai-fsi.tencentcloudapi.com"
        );
    }
}
