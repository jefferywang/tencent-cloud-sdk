# tencent-cloud-common-derive

`tencent-cloud-common` 使用的派生宏。业务代码通过 [`tencent-cloud-common`](https://docs.rs/tencent-cloud-common) 引入 [`GetClientToken`](https://docs.rs/tencent-cloud-common/latest/tencent_cloud_common/trait.GetClientToken.html)，不必直接依赖本 crate。

## `#[derive(GetClientToken)]`

为带有 `client_token` 字段的请求类型实现 `GetClientToken`。字段类型支持 `String` 与 `Option<String>`。
