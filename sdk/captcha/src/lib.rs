mod api;
mod client;
mod domain;
mod models;

pub use client::*;
pub use models::*;
use serde::Serialize;
use tencent_cloud_common::SdkRequest;

// 验证码接口版本
const API_VERSION: &str = "2019-07-22";

// 服务名称
const SERVICE_NAME: &str = "captcha";

pub(crate) fn new_sdk_request<T: Serialize>(action: &str, payload: T) -> SdkRequest<T> {
    SdkRequest::builder()
        .action(action)
        .service(SERVICE_NAME)
        .version(API_VERSION)
        .payload(payload)
        .build()
}

pub(crate) fn new_sdk_request_no_payload<T: Serialize>(action: &str) -> SdkRequest<T> {
    SdkRequest::builder()
        .action(action)
        .service(SERVICE_NAME)
        .version(API_VERSION)
        .build()
}
