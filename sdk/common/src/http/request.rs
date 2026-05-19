use bon::Builder;
use getset::Getters;
use serde::Serialize;

use crate::Region;

/// SdkRequest SDK 请求
#[derive(Debug, Builder, Getters)]
#[getset(get = "pub")]
pub struct SdkRequest<T: Serialize> {
    region: Option<Region>,

    #[builder(into)]
    service: String,

    #[builder(into)]
    action: String,

    #[builder(into)]
    version: String,

    payload: Option<T>,
}
