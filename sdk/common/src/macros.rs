/// 获取 SDK 客户端名称
///
/// 最终的样式为 `tencent-cloud-rust-sdk/{pkg_name}/{version}`
///
/// # Examples
/// ```rust
/// use tencent_cloud_common::get_sdk_client_name;
///
/// let name = get_sdk_client_name!();
/// println!("name: {}", name);
///```
#[macro_export]
macro_rules! get_sdk_client_name {
    () => {
        format!(
            "tencent-cloud-rust-sdk/{}/{}",
            env!("CARGO_PKG_NAME")
                .strip_prefix("tencent-cloud-")
                .unwrap_or(env!("CARGO_PKG_NAME")),
            env!("CARGO_PKG_VERSION"),
        )
    };
}
