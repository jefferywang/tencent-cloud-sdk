use bon::Builder;
use serde::{Deserialize, Serialize};

/// 验证码业务层响应（所有 captcha 接口共享的外层包装）。
///
/// 服务端响应在剥离 [`tencent_cloud_common::BaseResponse`] 的 `Response` 包装后，
/// 即为本结构。包含验证码业务码 `CaptchaCode`、错误信息 `CaptchaMsg`，以及
/// 通过 `flatten` 提到顶层的业务数据 `T`。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CaptchaResponse<T> {
    /// 验证码返回码（`0` 或 `1` 表示成功，其它为失败）。
    ///
    /// 失败时 SDK 会转成 [`tencent_cloud_common::SdkError::ApiError`]，
    /// `code` 为 `Captcha.<CaptchaCode>`。
    pub captcha_code: i64,

    /// 验证码返回信息描述
    pub captcha_msg: String,

    /// 验证码返回业务数据（已 flatten 到响应顶层）
    #[serde(flatten)]
    pub data: Option<T>,
}

/// 查询安全验证码应用APPID信息请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/1110/40480>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeCaptchaAppIdInfoRequest {
    /// 验证码应用注册 APPID。示例值：`199999409`
    pub captcha_app_id: u64,
}

/// 查询安全验证码应用APPID信息返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/1110/40480>
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeCaptchaAppIdInfoResponse {
    /// 界面风格。示例值：`"1a79ff"`
    pub scheme_color: String,

    /// 语言。示例值：`2052`
    pub language: i64,

    /// 场景。示例值：`0`
    pub scene_type: i64,

    /// 防控风险等级。示例值：`0`
    pub evil_intercept_grade: i64,

    /// 智能验证。示例值：`0`
    pub smart_verify: i64,

    /// 智能引擎。示例值：`0`
    pub smart_engine: i64,

    /// 验证码类型。示例值：`13`
    pub cap_type: i64,

    /// 应用名称。示例值：`"登录场景"`
    pub app_name: String,

    /// 域名限制。示例值：`"xxx"`
    pub domain_limit: String,

    /// 邮件告警（注意：此字段可能返回 null，表示取不到有效值）。
    /// 示例值：`["xxx@xxx.com"]`
    pub mail_alarm: Option<Vec<String>>,

    /// 流量控制。示例值：`0`
    pub traffic_threshold: i64,

    /// 加密 key。示例值：`"QiriRVK5Kg2IE3tNyVxCW9Zvv"`
    pub encrypt_key: String,

    /// 是否全屏。示例值：`-1`
    pub top_full_screen: i64,
}

/// 安全验证码分类查询数据接口请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/1110/40479>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeCaptchaDataRequest {
    /// 验证码应用 ID。示例值：`1854132229`
    pub captcha_app_id: u64,

    /// 查询开始时间（分钟级 `YYYYMMDDHHMM`）。示例值：`201911291859`
    pub start: u64,

    /// 查询结束时间（分钟级 `YYYYMMDDHHMM`）。示例值：`201911291901`
    pub end: u64,

    /// 查询类型：`0`=请求量、`1`=通过量、`2`=验证量、`3`=拦截量。示例值：`1`
    pub r#type: u8,
}

/// 验证码统计数据点（用于按时间维度返回的数据）。
///
/// 被 `DescribeCaptchaData` / `DescribeCaptchaMiniData` 等接口的 `Data` 字段引用。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CaptchaQueryData {
    /// 数量。示例值：`95`
    pub cnt: i64,

    /// 时间。示例值：`"201911291859"`
    pub date: String,
}

/// 安全验证码分类查询数据接口返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/1110/40479>
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeCaptchaDataResponse {
    /// 数据数组。示例值：`{"Cnt":1, "Date":"201911291859"}`
    pub data: Vec<CaptchaQueryData>,
}

/// 安全验证码查询请求数据概况请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/1110/40478>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeCaptchaDataSumRequest {
    /// 验证码应用 ID。示例值：`2010000`
    pub captcha_app_id: u64,

    /// 查询开始时间（天级 `YYYYMMDD`）。示例值：`20191201`
    pub start: u64,

    /// 查询结束时间（天级 `YYYYMMDD`）。示例值：`20191202`
    pub end: u64,
}

/// 安全验证码查询请求数据概况返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/1110/40478>
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeCaptchaDataSumResponse {
    /// 请求总量。示例值：`193`
    pub get_sum: u64,

    /// 请求验证成功量。示例值：`112`
    pub vfy_succ_sum: u64,

    /// 请求验证量。示例值：`110`
    pub vfy_sum: u64,

    /// 拦截攻击量。示例值：`13`
    pub attack_sum: u64,

    /// 票据校验总量。示例值：`100`
    pub check_ticket_sum: u64,

    /// 票据验证通过量。示例值：`90`
    pub ticket_throughput_sum: u64,

    /// 票据验证拦截量。示例值：`10`
    pub ticket_intercept_sum: u64,
}

/// 安全验证码小程序插件分类查询数据接口请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/1110/48472>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeCaptchaMiniDataRequest {
    /// 验证码应用 ID。示例值：`1854132229`
    pub captcha_app_id: u64,

    /// 查询开始时间（小时级 `YYYYMMDDHH`）。示例值：`2019112900`
    pub start: u64,

    /// 查询结束时间（小时级 `YYYYMMDDHH`）。示例值：`2019112902`
    pub end: u64,

    /// 查询类型：`0`=请求量、`1`=通过量、`2`=验证量、`3`=拦截量
    /// （小时级查询，约五小时延迟）。示例值：`1`
    pub r#type: u8,
}

/// 安全验证码小程序插件分类查询数据接口返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/1110/48472>
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeCaptchaMiniDataResponse {
    /// 数据数组。示例值：`{"Cnt":0, "Date":"2019112900"}`
    pub data: Vec<CaptchaQueryData>,
}

/// 安全验证码小程序插件查询请求数据概况请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/1110/48471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeCaptchaMiniDataSumRequest {
    /// 验证码应用 ID。示例值：`1854132229`
    pub captcha_app_id: u64,

    /// 查询开始时间（天级 `YYYYMMDD`）。示例值：`20220201`
    pub start: u64,

    /// 查询结束时间（天级 `YYYYMMDD`）。示例值：`20220201`
    pub end: u64,
}

/// 安全验证码小程序插件查询请求数据概况返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/1110/48471>
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeCaptchaMiniDataSumResponse {
    /// 请求总量。示例值：`57`
    pub get_sum: u64,

    /// 请求验证成功量。示例值：`0`
    pub vfy_succ_sum: u64,

    /// 请求验证量。示例值：`57`
    pub vfy_sum: u64,

    /// 拦截攻击量。示例值：`0`
    pub attack_sum: u64,

    /// 票据校验总量。示例值：`0`
    pub check_ticket_sum: u64,

    /// 票据验证通过量。示例值：`0`
    pub ticket_throughput_sum: u64,

    /// 票据验证拦截量。示例值：`0`
    pub ticket_intercept_sum: u64,
}

/// 安全验证码小程序插件用户操作数据查询请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/1110/48470>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeCaptchaMiniOperDataRequest {
    /// 验证码应用 ID。示例值：`201111111`
    pub captcha_app_id: u64,

    /// 查询开始时间。示例值：`20200909`
    pub start: u64,

    /// 查询结束时间（可选）。示例值：`20220313`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<u64>,

    /// 查询类型。示例值：`2`
    pub r#type: u8,
}

/// 安全验证码小程序插件用户操作数据查询返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/1110/48470>
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeCaptchaMiniOperDataResponse {
    /// 用户操作数据
    pub data: CaptchaOperDataRes,
}

/// 验证码用户操作数据响应内容。
///
/// 被 `DescribeCaptchaOperData` / `DescribeCaptchaMiniOperData` 接口的 `Data` 字段引用。
/// 不同 `Type` 参数下，对应数组会被填充，其它为 `None`。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CaptchaOperDataRes {
    /// 验证码加载耗时数据（`type=1` 时返回；可能为 null）
    pub oper_data_load_time_unit_array: Option<Vec<CaptchaOperDataLoadTimeUnit>>,

    /// 验证码拦截情况数据（`type=2` 时返回；可能为 null）
    pub oper_data_intercept_unit_array: Option<Vec<CaptchaOperDataInterceptUnit>>,

    /// 验证码尝试次数数据（`type=3` 时返回；可能为 null）
    pub oper_data_try_times_unit_array: Option<Vec<CaptchaOperDataTryTimesUnit>>,

    /// 验证码尝试次数分布数据（`type=4` 时返回；可能为 null）
    pub oper_data_try_times_distribute_unit_array:
        Option<Vec<CaptchaOperDataTryTimesDistributeUnit>>,
}

/// 验证码加载耗时数据点。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CaptchaOperDataLoadTimeUnit {
    /// 日期。示例值：`"20191202"`
    pub date_key: String,

    /// 行业（Market）平均加载耗时
    pub market_load_time: f64,

    /// 当前 AppId 加载耗时
    pub app_id_load_time: f64,
}

/// 验证码拦截情况数据点。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CaptchaOperDataInterceptUnit {
    /// 日期
    pub date_key: String,

    /// 总停止验证数量
    pub all_stop_cnt: f64,

    /// 图片停止加载数量
    pub pic_stop_cnt: f64,

    /// 策略拦截数量
    pub strategy_stop_cnt: f64,
}

/// 验证码尝试次数数据点。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CaptchaOperDataTryTimesUnit {
    /// 日期
    pub date_key: String,

    /// 通过尝试次数数组
    pub cnt_per_pass: Vec<f64>,

    /// 行业（Market）平均通过尝试次数
    pub market_cnt_per_pass: f64,
}

/// 验证码尝试次数分布数据点。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CaptchaOperDataTryTimesDistributeUnit {
    /// 尝试次数
    pub try_count: u64,

    /// 用户请求数量
    pub user_count: u64,
}

/// 安全验证码用户操作数据查询请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/1110/40477>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeCaptchaOperDataRequest {
    /// 验证码应用 ID。示例值：`201111111`
    pub captcha_app_id: u64,

    /// 查询开始时间。示例值：`20191129`
    pub start: u64,

    /// 查询结束时间（可选）。示例值：`20220313`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<u64>,

    /// 查询类型：`1`=加载耗时、`2`=拦截情况、`3`=一周通过平均尝试次数、`4`=尝试次数分布。
    /// 示例值：`1`
    pub r#type: u8,
}

/// 安全验证码用户操作数据查询返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/1110/40477>
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeCaptchaOperDataResponse {
    /// 用户操作数据
    pub data: CaptchaOperDataRes,
}

/// 安全验证码用户操作票据数据查询请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/1110/47983>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeCaptchaTicketDataRequest {
    /// 验证码应用 ID。示例值：`199999164`
    pub captcha_app_id: u64,

    /// 查询开始时间（`YYYYMMDD`）。示例值：`20200909`
    pub start: u64,

    /// 查询结束时间（可选，`YYYYMMDD`）。示例值：`20220313`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<u64>,
}

/// 安全验证码用户操作票据数据查询返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/1110/47983>
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeCaptchaTicketDataResponse {
    /// 验证码票据信息
    pub data: CaptchaTicketDataRes,
}

/// 验证码票据数据响应内容。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CaptchaTicketDataRes {
    /// 票据校验总量数组
    pub ticket_amount_array: Vec<TicketAmountUnit>,
    /// 票据校验通过量数组
    pub ticket_through_array: Vec<TicketThroughUnit>,
    /// 票据校验拦截量数组
    pub ticket_intercept_array: Vec<TicketInterceptUnit>,
}

/// 票据校验总量数据点。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct TicketAmountUnit {
    /// 日期。示例值：`"20200909"`
    pub date_key: String,

    /// 票据校验总量。示例值：`94`
    pub amount: u64,
}

/// 票据校验通过量数据点。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct TicketThroughUnit {
    /// 日期。示例值：`"20200909"`
    pub date_key: String,

    /// 票据校验通过量。示例值：`94`
    pub through: u64,
}

/// 票据校验拦截量数据点。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct TicketInterceptUnit {
    /// 日期。示例值：`"20200909"`
    pub date_key: String,

    /// 票据校验拦截量。示例值：`0`
    pub intercept: u64,
}

/// 获取用户全部 AppId 接口返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/1110/40476>
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeCaptchaUserAllAppIdResponse {
    /// 用户注册的所有 AppId 和应用名称
    pub data: Vec<CaptchaUserAllAppId>,
}

/// 更新验证码应用APPId信息请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/1110/40475>
///
/// 注意：除公共参数外，所有业务参数均为**必填**。
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct UpdateCaptchaAppIdInfoRequest {
    /// 验证码应用 ID。示例值：`199999409`
    pub captcha_app_id: u64,

    /// 应用名。示例值：`"登录场景"`
    pub app_name: String,

    /// 域名限制。示例值：`"login.com"`
    pub domain_limit: String,

    /// 场景类型。示例值：`3`
    pub scene_type: i64,

    /// 验证码类型。示例值：`2`
    pub cap_type: i64,

    /// 风险级别。示例值：`2`
    pub evil_intercept_grade: i64,

    /// 智能检测。示例值：`0`
    pub smart_verify: i64,

    /// 开启智能引擎。示例值：`0`
    pub smart_engine: i64,

    /// Web 风格（主题色）。示例值：`"#ffffff"`
    pub scheme_color: String,

    /// 语言。示例值：`2052`
    pub captcha_language: i64,

    /// 告警邮箱。示例值：`"login@login.com"`
    pub mail_alarm: String,

    /// 是否全屏。示例值：`0`
    pub top_full_screen: i64,

    /// 流量限制。示例值：`0`
    pub traffic_threshold: i64,
}

/// 单个 AppId 应用信息。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CaptchaUserAllAppId {
    /// 验证码应用 ID。示例值：`201111111`
    pub captcha_app_id: u64,

    /// 注册应用名称。示例值：`"短信验证"`
    pub app_name: String,

    /// 腾讯云 AppId。示例值：`125111111`
    pub tc_app_id: u64,

    /// 渠道信息。示例值：`"mini"`
    pub channel_info: String,
}

// ============================================================================
// 控制台 v2.0 验证统计相关接口共享数据结构
// 文档：https://cloud.tencent.com/document/api/1110/40481#CaptchaStatisticObj
// ============================================================================

/// 验证码统计图对象（CaptchaStatisticObj）
///
/// 被 [`crate::CaptchaClient::get_request_statistics`]、[`crate::CaptchaClient::get_ticket_statistics`]、
/// [`crate::CaptchaClient::get_total_request_statistics`]、[`crate::CaptchaClient::get_total_ticket_statistics`] 共用。
///
/// 官方文档：<https://cloud.tencent.com/document/api/1110/40481#CaptchaStatisticObj>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CaptchaStatisticObj {
    /// 请求总量。示例值：`0`
    pub action_total: i64,

    /// 验证总量。示例值：`0`
    pub verify_total: i64,

    /// 验证通过总量。示例值：`0`
    pub verify_through_total: i64,

    /// 验证拦截总量。示例值：`0`
    pub verify_intercept_total: i64,

    /// 票据校验总量。示例值：`0`
    pub ticket_total: i64,

    /// 票据通过总量。示例值：`0`
    pub ticket_through_total: i64,

    /// 票据拦截总量。示例值：`0`
    pub ticket_intercept_total: i64,

    /// 请求趋势图（注意：此字段可能返回 null，表示取不到有效值）
    pub request_trend: Option<Vec<RequestTrendObj>>,

    /// 拦截率趋势图（注意：此字段可能返回 null，表示取不到有效值）
    pub intercept_per_trend: Option<Vec<InterceptPerTrendObj>>,

    /// 票据校验趋势图（注意：此字段可能返回 null，表示取不到有效值）
    pub ticket_check_trend: Option<Vec<TicketCheckTrendObj>>,
}

/// 验证码请求趋势图对象（RequestTrendObj）
///
/// 官方文档：<https://cloud.tencent.com/document/api/1110/40481>
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct RequestTrendObj {
    /// 时间参数。示例值：`"2022-05-14"`
    pub ftime: String,
    /// 请求量。示例值：`0`
    pub request_action: i64,
    /// 验证量。示例值：`0`
    pub request_verify: i64,
    /// 通过量。示例值：`0`
    pub request_throughput: i64,
    /// 拦截量。示例值：`0`
    pub request_intercept: i64,
}

/// 拦截率趋势对象（InterceptPerTrendObj）
///
/// 官方文档：<https://cloud.tencent.com/document/api/1110/40481>
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct InterceptPerTrendObj {
    /// 时间参数。示例值：`"2022-05-15"`
    pub ftime: String,
    /// 拦截率。示例值：`0`
    pub request_intercept_per: f64,
    /// 答案拦截率。示例值：`0`
    pub answer_intercept_per: f64,
    /// 策略拦截率。示例值：`0`
    pub policy_intercept_per: f64,
}

/// 验证码票据校验趋势对象（TicketCheckTrendObj）
///
/// 官方文档：<https://cloud.tencent.com/document/api/1110/40481>
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct TicketCheckTrendObj {
    /// 时间参数。示例值：`"2022-05-14"`
    pub ftime: String,
    /// 票据校验量。示例值：`0`
    pub ticket_count: i64,
    /// 票据通过量。示例值：`0`
    pub ticket_throughput: i64,
    /// 票据拦截量。示例值：`0`
    pub ticket_intercept: i64,
}

/// `Data` 字段为嵌套对象的统计响应。
///
/// 4 个新统计接口都返回 `{"Data": null|<CaptchaStatisticObj>, ...}`，
/// 使用 [`CaptchaResponse`] 的 `flatten` 机制将本结构提到顶层后，可直接读到 `Data` 字段。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CaptchaStatisticDataResponse {
    /// 查询后数据块（注意：此字段可能返回 null，表示取不到有效值）
    pub data: Option<CaptchaStatisticObj>,
}

// ----------------------------------------------------------------------------
// GetRequestStatistics
// ----------------------------------------------------------------------------

/// 查询单个 CaptchaAppID 验证数据请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/1110/86633>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct GetRequestStatisticsRequest {
    /// 验证码 AppId（**此接口要求 String 类型**）。示例值：`"19901111"`
    #[builder(into)]
    pub captcha_app_id: String,

    /// 开始时间字符串。示例值：`"2022-05-14 01:00"`
    #[builder(into)]
    pub start_time_str: String,

    /// 结束时间字符串。示例值：`"2022-06-15 20:00"`
    #[builder(into)]
    pub end_time_str: String,

    /// 查询粒度。`"1"`=分钟、`"2"`=小时、`"3"`=天。示例值：`"3"`
    #[builder(into)]
    pub dimension: String,
}

// ----------------------------------------------------------------------------
// GetTicketStatistics
// ----------------------------------------------------------------------------

/// 查询单个 CaptchaAppID 票据校验数据请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/1110/82276>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct GetTicketStatisticsRequest {
    /// 验证码 AppId（**此接口要求 String 类型**）。示例值：`"199999164"`
    #[builder(into)]
    pub captcha_app_id: String,

    /// 开始时间字符串。示例值：`"2022-05-14 01:00"`
    #[builder(into)]
    pub start_time_str: String,

    /// 结束时间字符串。示例值：`"2022-06-15 20:00"`
    #[builder(into)]
    pub end_time_str: String,

    /// 查询粒度。`"1"`=分钟、`"2"`=小时、`"3"`=天。示例值：`"3"`
    #[builder(into)]
    pub dimension: String,
}

// ----------------------------------------------------------------------------
// GetTotalRequestStatistics
// ----------------------------------------------------------------------------

/// 查询全部验证统计数据请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/1110/86632>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct GetTotalRequestStatisticsRequest {
    /// 开始时间字符串。示例值：`"2022-05-14 01:00"`
    #[builder(into)]
    pub start_time_str: String,

    /// 结束时间字符串。示例值：`"2022-06-15 20:00"`
    #[builder(into)]
    pub end_time_str: String,

    /// 查询粒度。`"1"`=分钟、`"2"`=小时、`"3"`=天。示例值：`"3"`
    #[builder(into)]
    pub dimension: String,
}

// ----------------------------------------------------------------------------
// GetTotalTicketStatistics
// ----------------------------------------------------------------------------

/// 查询全部票据校验统计数据请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/1110/81517>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct GetTotalTicketStatisticsRequest {
    /// 开始时间字符串。示例值：`"2022-05-14 01:00"`
    #[builder(into)]
    pub start_time_str: String,

    /// 结束时间字符串。示例值：`"2022-06-15 20:00"`
    #[builder(into)]
    pub end_time_str: String,

    /// 查询粒度。`"1"`=分钟、`"2"`=小时、`"3"`=天。示例值：`"3"`
    #[builder(into)]
    pub dimension: String,
}

// ============================================================================
// 服务器相关接口 - 核查验证码票据结果
// ============================================================================

/// 核查验证码票据结果(Web及APP)请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/1110/36926>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeCaptchaResultRequest {
    /// 验证码类型，固定填值 `9`（默认即 9）
    #[builder(default = 9)]
    pub captcha_type: i64,

    /// 前端回调函数返回的用户验证票据
    #[builder(into)]
    pub ticket: String,

    /// 业务侧获取到的验证码使用者的外网 IP。示例值：`"127.0.0.1"`
    #[builder(into)]
    pub user_ip: String,

    /// 前端回调函数返回的随机字符串。示例值：`"@Vki"`
    #[builder(into)]
    pub randstr: String,

    /// 验证码应用 ID（登录验证码控制台，在验证列表的【密钥】列查看）。示例值：`199999164`
    pub captcha_app_id: u64,

    /// 验证码应用密钥（服务器端校验票据的密钥，请妥善保密，勿泄露给第三方）
    #[builder(into)]
    pub app_secret_key: String,

    /// 预留字段。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_id: Option<i64>,

    /// 预留字段。示例值：`3`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scene_id: Option<i64>,

    /// mac 地址或设备唯一标识。示例值：`"00:1A:2B:3C:4D:5E"`
    #[builder(into)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mac_address: Option<String>,

    /// 手机设备号。示例值：`"359880051234567"`
    #[builder(into)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub imei: Option<String>,

    /// 是否返回前端获取验证码时间，取值 `1` 表示需要返回。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub need_get_captcha_time: Option<i64>,
}

/// 核查验证码票据结果(Web及APP)返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/1110/36926>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeCaptchaResultResponse {
    /// 无感验证模式下的验证结果：`0`=请求无恶意；`100`=请求有恶意。示例值：`0`
    pub evil_level: i64,

    /// 前端获取验证码时间（时间戳格式）。示例值：`1583749870`
    pub get_captcha_time: i64,

    /// 拦截类型（注意：此字段可能返回 null，表示取不到有效值）。示例值：`0`
    pub evil_bitmap: Option<i64>,

    /// 提交验证码时间。示例值：`1583749870`
    pub submit_captcha_time: i64,

    /// 设备风险大类（注意：此字段可能返回 null，表示取不到有效值）。示例值：`"301"`
    pub device_risk_category: Option<String>,

    /// 验证码评分。示例值：`60`
    #[serde(default)]
    pub score: i64,
}

// ----------------------------------------------------------------------------
// DescribeCaptchaRceResult
// ----------------------------------------------------------------------------

/// Rce 融合验证核查验证码票据结果(Web及APP)请求
///
/// 字段集合与 [`DescribeCaptchaResultRequest`] 完全一致；为类型安全单独建模。
///
/// 官方文档：<https://cloud.tencent.com/document/product/1110/102104>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeCaptchaRceResultRequest {
    /// 验证码类型，固定填值 `9`（默认即 9）
    #[builder(default = 9)]
    pub captcha_type: i64,

    /// 前端回调函数返回的用户验证票据
    #[builder(into)]
    pub ticket: String,

    /// 业务侧获取到的验证码使用者的外网 IP。示例值：`"127.0.0.1"`
    #[builder(into)]
    pub user_ip: String,

    /// 前端回调函数返回的随机字符串。示例值：`"@Vki"`
    #[builder(into)]
    pub randstr: String,

    /// 验证码应用 ID。示例值：`199999164`
    pub captcha_app_id: u64,

    /// 验证码应用密钥
    #[builder(into)]
    pub app_secret_key: String,

    /// 预留字段
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_id: Option<i64>,

    /// 预留字段
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scene_id: Option<i64>,

    /// mac 地址或设备唯一标识
    #[builder(into)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mac_address: Option<String>,

    /// 手机设备号
    #[builder(into)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub imei: Option<String>,

    /// 是否返回前端获取验证码时间，取值 `1` 表示需要返回
    #[serde(skip_serializing_if = "Option::is_none")]
    pub need_get_captcha_time: Option<i64>,
}

/// Rce 检测结果
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RceResult {
    /// 用户 ID。示例值：`"700000888643"`
    pub user_id: String,
    /// 操作时间戳。示例值：`0`
    pub post_time: i64,
    /// 关联账号
    pub associate_account: String,
    /// 用户 IP。示例值：`"127.0.0.1"`
    pub user_ip: String,
    /// 风险等级。示例值：`"1"`
    pub risk_level: String,
    /// 风险类型数组。示例值：`[0]`
    pub risk_type: Vec<i64>,
    /// 设备唯一 ID（ConstId）。示例值：`"1"`
    pub const_id: String,
    /// 风险详情信息
    pub risk_information: String,
}

/// Rce 融合验证核查验证码票据结果(Web及APP)返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/1110/102104>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeCaptchaRceResultResponse {
    /// 无感验证模式下的验证结果：`0`=请求无恶意；`100`=请求有恶意。示例值：`0`
    pub evil_level: i64,
    /// 前端获取验证码时间（时间戳）。示例值：`1583749870`
    pub get_captcha_time: i64,
    /// 拦截类型（注意：此字段可能返回 null，表示取不到有效值）
    pub evil_bitmap: Option<i64>,
    /// 提交验证码时间。示例值：`1583749870`
    pub submit_captcha_time: i64,
    /// Rce 检测结果
    pub rce_result: Option<RceResult>,
    /// 设备风险大类（注意：此字段可能返回 null，表示取不到有效值）。示例值：`"301"`
    pub device_risk_category: Option<String>,
}

// ----------------------------------------------------------------------------
// DescribeCaptchaMiniResult
// ----------------------------------------------------------------------------

/// 核查验证码票据结果(小程序插件)请求
///
/// 注：小程序插件版**没有 `Randstr` 字段**（与 Web 版的关键差异）。
///
/// 官方文档：<https://cloud.tencent.com/document/product/1110/48499>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeCaptchaMiniResultRequest {
    /// 验证码类型，固定填值 `9`（默认即 9）
    #[builder(default = 9)]
    pub captcha_type: i64,

    /// 验证码返回给用户的票据
    #[builder(into)]
    pub ticket: String,

    /// 业务侧获取到的验证码使用者的外网 IP。示例值：`"127.0.0.1"`
    #[builder(into)]
    pub user_ip: String,

    /// 验证码应用 ID（登录验证码控制台，在验证列表的【密钥】列查看）。示例值：`199999164`
    pub captcha_app_id: u64,

    /// 验证码应用密钥
    #[builder(into)]
    pub app_secret_key: String,

    /// 业务 ID，区分多业务下的统计数据。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_id: Option<i64>,

    /// 场景 ID，区分业务下多场景的统计数据。示例值：`3`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scene_id: Option<i64>,

    /// mac 地址或设备唯一标识
    #[builder(into)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mac_address: Option<String>,

    /// 手机设备号
    #[builder(into)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub imei: Option<String>,
}

// ----------------------------------------------------------------------------
// DescribeCaptchaMiniRiskResult (deprecated)
// ----------------------------------------------------------------------------

/// 核查验证码小程序插件票据接入风控结果（已停用）
///
/// 服务端已停用，请使用 [`DescribeCaptchaMiniResultRequest`] 或 [`DescribeCaptchaResultRequest`]。
///
/// 官方文档：<https://cloud.tencent.com/document/product/1110/50711>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeCaptchaMiniRiskResultRequest {
    /// 验证码类型，固定填值 `9`（默认即 9）
    #[builder(default = 9)]
    pub captcha_type: i64,

    /// 验证码返回给用户的票据
    #[builder(into)]
    pub ticket: String,

    /// 业务侧获取到的验证码使用者的外网 IP。示例值：`"127.0.0.1"`
    #[builder(into)]
    pub user_ip: String,

    /// 验证码应用 APPID。示例值：`199999164`
    pub captcha_app_id: u64,

    /// 验证码应用密钥
    #[builder(into)]
    pub app_secret_key: String,

    /// 业务 ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_id: Option<i64>,

    /// 场景 ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scene_id: Option<i64>,

    /// mac 地址或设备唯一标识
    #[builder(into)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mac_address: Option<String>,

    /// 手机设备号
    #[builder(into)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub imei: Option<String>,

    /// 验证场景：`1`=活动防刷，`2`=登录保护，`3`=注册保护。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scene_code: Option<i64>,

    /// 用户操作来源的微信开放账号
    #[builder(into)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub we_chat_open_id: Option<String>,
}

/// 拦截策略返回信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/1110/50711>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct OutputManageMarketingRiskValue {
    /// 用户 ID
    pub user_id: String,
    /// 操作时间戳。示例值：`1606977595`
    pub post_time: i64,
    /// 关联账号
    pub associate_account: String,
    /// 用户 IP。示例值：`"127.0.0.1"`
    pub user_ip: String,
    /// 风险等级。示例值：`"pass"`
    pub risk_level: String,
    /// 风险类型数组
    pub risk_type: Vec<i64>,
}

/// 核查验证码小程序插件票据接入风控结果（已停用）返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/1110/50711>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeCaptchaMiniRiskResultResponse {
    /// 拦截策略返回信息（注意：此字段可能返回 null，表示取不到有效值）
    pub manage_marketing_risk_value: Option<OutputManageMarketingRiskValue>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Default, Deserialize, PartialEq)]
    #[serde(rename_all = "PascalCase", default)]
    struct DemoData {
        app_name: String,
    }

    #[test]
    fn test_response_with_data() {
        let json = r#"{"CaptchaCode":0,"CaptchaMsg":"OK","AppName":"hello"}"#;
        let resp: CaptchaResponse<DemoData> = serde_json::from_str(json).unwrap();
        assert_eq!(resp.captcha_code, 0);
        assert_eq!(
            resp.data.unwrap_or_default(),
            DemoData {
                app_name: "hello".into()
            }
        );
    }

    /// 修改/删除类接口：响应只有 CaptchaCode/CaptchaMsg，没有业务数据。
    /// 用 R=() 表达"无返回数据"语义。
    #[test]
    fn test_response_unit_no_data() {
        let json = r#"{"CaptchaCode":0,"CaptchaMsg":"OK"}"#;
        let resp: CaptchaResponse<()> = serde_json::from_str(json).unwrap();
        assert_eq!(resp.captcha_code, 0);
        // flatten + Option<()> 时，没有额外字段会得到 Some(())
        // 这里我们不关心具体是 Some 还是 None，调用方只关心错误码即可
        let _ = resp.data;
    }

    #[test]
    fn test_response_business_error_with_unit() {
        let json = r#"{"CaptchaCode":7,"CaptchaMsg":"appid not found"}"#;
        let resp: CaptchaResponse<()> = serde_json::from_str(json).unwrap();
        assert_eq!(resp.captcha_code, 7);
        assert_eq!(resp.captcha_msg, "appid not found");
    }

    /// 验证 `end: Option<u64>` 在不传时的序列化行为。
    ///
    /// 腾讯云 V3 期望不传字段时**字段不出现**，而不是 `"End": null`。
    #[test]
    fn test_optional_end_serialization() {
        let req = DescribeCaptchaTicketDataRequest::builder()
            .captcha_app_id(123)
            .start(20220101)
            .build();
        let json = serde_json::to_string(&req).unwrap();
        // 验证：end=None 时不应包含 "End" 字段
        assert!(
            !json.contains("End"),
            "端点序列化包含 End 字段（应跳过 None）: {json}"
        );
    }

    /// 验证 `end: Some(...)` 时正常出现。
    #[test]
    fn test_end_some_serialization() {
        let req = DescribeCaptchaTicketDataRequest::builder()
            .captcha_app_id(123)
            .start(20220101)
            .end(20220131)
            .build();
        let json = serde_json::to_string(&req).unwrap();
        assert!(json.contains(r#""End":20220131"#));
    }

    /// 验证 GetXxxStatistics 系列接口请求体正确序列化（CaptchaAppId 是 String！）
    #[test]
    fn test_get_request_statistics_serialization() {
        let req = GetRequestStatisticsRequest::builder()
            .captcha_app_id("19901111")
            .start_time_str("2022-05-14 01:00")
            .end_time_str("2022-06-15 20:00")
            .dimension("3")
            .build();
        let json = serde_json::to_string(&req).unwrap();
        assert!(json.contains(r#""CaptchaAppId":"19901111""#));
        assert!(json.contains(r#""StartTimeStr":"2022-05-14 01:00""#));
        assert!(json.contains(r#""Dimension":"3""#));
    }

    /// 验证 CaptchaStatisticDataResponse 正确反序列化（Data 嵌套对象）
    #[test]
    fn test_captcha_statistic_data_response_with_data() {
        let json = r#"{
            "CaptchaCode": 0,
            "CaptchaMsg": "success",
            "Data": {
                "ActionTotal": 100,
                "VerifyTotal": 90,
                "RequestTrend": [
                    {"Ftime":"2022-05-14","RequestAction":50,"RequestVerify":45,"RequestThroughput":40,"RequestIntercept":5}
                ]
            }
        }"#;
        let resp: CaptchaResponse<CaptchaStatisticDataResponse> =
            serde_json::from_str(json).unwrap();
        let data = resp.data.unwrap().data.unwrap();
        assert_eq!(data.action_total, 100);
        assert_eq!(data.verify_total, 90);
        assert_eq!(data.request_trend.unwrap().len(), 1);
    }

    /// 验证 Data 为 null 的情况（官方示例返回 `"Data": null`）
    #[test]
    fn test_captcha_statistic_data_response_null() {
        let json = r#"{"CaptchaCode":11000,"CaptchaMsg":"","Data":null}"#;
        let resp: CaptchaResponse<CaptchaStatisticDataResponse> =
            serde_json::from_str(json).unwrap();
        let data = resp.data.unwrap();
        assert!(data.data.is_none());
    }

    /// 验证 DescribeCaptchaResult 响应正确反序列化
    #[test]
    fn test_describe_captcha_result_response() {
        let json = r#"{
            "CaptchaCode": 1,
            "CaptchaMsg": "OK",
            "EvilLevel": 0,
            "GetCaptchaTime": 1729583235,
            "EvilBitmap": 0,
            "SubmitCaptchaTime": 1729583239,
            "Score": 60
        }"#;
        let resp: CaptchaResponse<DescribeCaptchaResultResponse> =
            serde_json::from_str(json).unwrap();
        let data = resp.data.unwrap();
        assert_eq!(data.evil_level, 0);
        assert_eq!(data.get_captcha_time, 1729583235);
        assert_eq!(data.score, 60);
    }

    /// 验证 DescribeCaptchaRceResult 响应正确反序列化（含 RceResult 子结构）
    #[test]
    fn test_describe_captcha_rce_result_response() {
        let json = r#"{
            "CaptchaCode": 1,
            "CaptchaMsg": "OK",
            "EvilLevel": 0,
            "GetCaptchaTime": 1729583235,
            "EvilBitmap": 0,
            "SubmitCaptchaTime": 1729583239,
            "RceResult": {
                "UserId": "700000888643",
                "PostTime": 0,
                "AssociateAccount": "",
                "UserIp": "127.0.0.1",
                "RiskLevel": "1",
                "RiskType": [0],
                "ConstId": "1",
                "RiskInformation": ""
            }
        }"#;
        let resp: CaptchaResponse<DescribeCaptchaRceResultResponse> =
            serde_json::from_str(json).unwrap();
        let data = resp.data.unwrap();
        let rce = data.rce_result.unwrap();
        assert_eq!(rce.user_id, "700000888643");
        assert_eq!(rce.risk_level, "1");
        assert_eq!(rce.risk_type, vec![0]);
    }

    /// 验证 DescribeCaptchaResultRequest 序列化跳过未设置的可选字段。
    #[test]
    fn test_describe_captcha_result_request_skip_none() {
        let req = DescribeCaptchaResultRequest::builder()
            .captcha_type(9)
            .ticket("test-ticket")
            .user_ip("127.0.0.1")
            .randstr("@Vki")
            .captcha_app_id(199999164)
            .app_secret_key("secret")
            .build();
        let json = serde_json::to_string(&req).unwrap();
        assert!(json.contains(r#""CaptchaType":9"#));
        assert!(json.contains(r#""Ticket":"test-ticket""#));
        // 未设置的可选字段应被跳过
        assert!(!json.contains("BusinessId"));
        assert!(!json.contains("SceneId"));
        assert!(!json.contains("MacAddress"));
        assert!(!json.contains("NeedGetCaptchaTime"));
    }

    /// 验证 `captcha_type` 默认值为 9（不调 setter 也能 build）
    #[test]
    fn test_captcha_type_default_is_9() {
        let req = DescribeCaptchaResultRequest::builder()
            .ticket("t")
            .user_ip("127.0.0.1")
            .randstr("r")
            .captcha_app_id(1)
            .app_secret_key("s")
            .build();
        let json = serde_json::to_string(&req).unwrap();
        assert!(
            json.contains(r#""CaptchaType":9"#),
            "默认 CaptchaType 应为 9: {json}"
        );
    }

    /// 验证 `captcha_type` 可被用户覆盖（万一未来腾讯云加新类型）
    #[test]
    fn test_captcha_type_can_be_overridden() {
        let req = DescribeCaptchaResultRequest::builder()
            .captcha_type(99)
            .ticket("t")
            .user_ip("127.0.0.1")
            .randstr("r")
            .captcha_app_id(1)
            .app_secret_key("s")
            .build();
        let json = serde_json::to_string(&req).unwrap();
        assert!(json.contains(r#""CaptchaType":99"#));
    }
}
