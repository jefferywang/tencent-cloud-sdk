use bon::Builder;
use getset::Getters;
use serde::Serialize;

use crate::Region;

/// SdkRequest SDK 请求
#[derive(Debug, Builder, Getters)]
#[getset(get = "pub")]
pub struct SdkRequest<T: Serialize> {
    pub region: Option<Region>,

    #[builder(into)]
    pub service: String,

    #[builder(into)]
    pub action: String,

    #[builder(into)]
    pub version: String,

    pub payload: Option<T>,

    #[builder(default = false)]
    pub skip_sign: bool,
}
