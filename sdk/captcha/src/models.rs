use bon::Builder;
use serde::{Deserialize, Serialize};

/// 验证码返回码与错误信息
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct CaptchaResponse<T> {
    /// 验证码返回码
    pub captcha_code: i64,

    /// 验证码返回信息
    pub captcha_msg: String,

    /// 验证码返回数据
    #[serde(flatten)]
    pub data: Option<T>,
}

/// 查询安全验证码应用APPID信息请求
#[derive(Debug, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
pub struct DescribeCaptchaAppIdInfoRequest {
    /// 验证码应用ID
    captcha_app_id: u64,
}

/// 查询安全验证码应用APPID信息返回
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct DescribeCaptchaAppIdInfoResponse {
    /// 界面风格
    scheme_color: String,

    /// 语言
    language: i64,

    /// 场景
    scene_type: i64,

    /// 防控风险等级
    evil_intercept_grade: i64,

    /// 智能验证
    smart_verify: i64,

    /// 智能引擎
    smart_engine: i64,

    /// 验证码类型
    cap_type: i64,

    /// 应用名称
    app_name: String,

    /// 域名限制
    domain_limit: String,

    /// 邮件告警
    mail_alarm: Option<Vec<String>>,

    /// 流量控制
    traffic_threshold: i64,

    /// 加密key
    encrypt_key: String,

    /// 是否全屏
    top_full_screen: i64,
}

/// 安全验证码分类查询数据接口请求
#[derive(Debug, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
pub struct DescribeCaptchaDataRequest {
    /// 验证码应用ID
    captcha_app_id: u64,

    /// 查询开始时间，示例值：20220206
    start: u64,

    /// 查询结束时间，示例值：20220201
    end: u64,

    /// 查询类型，示例值：1
    r#type: u8,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct CaptchaQueryData {
    /// 数量，示例值：95
    cnt: i64,

    /// 时间，示例值：20210206
    date: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct DescribeCaptchaDataResponse {
    data: Vec<CaptchaQueryData>,
}

/// 安全验证码查询请求数据概况请求
#[derive(Debug, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
pub struct DescribeCaptchaDataSumRequest {
    /// 验证码应用ID
    captcha_app_id: u64,

    /// 查询开始时间，示例值：20220206
    start: u64,

    /// 查询结束时间，示例值：20220201
    end: u64,
}

/// 安全验证码查询请求数据概况返回
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct DescribeCaptchaDataSumResponse {
    /// 请求总量
    get_sum: u64,

    /// 请求验证成功量
    vfy_succ_sum: u64,

    /// 请求验证量
    vfy_sum: u64,

    /// 拦截攻击量
    attack_sum: u64,

    /// 票据校验总量
    check_ticket_sum: u64,

    /// 票据验证通过量
    ticket_throughput_sum: u64,

    /// 票据验证拦截量
    ticket_intercept_sum: u64,
}

/// 安全验证码小程序插件分类查询数据接口请求
#[derive(Debug, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
pub struct DescribeCaptchaMiniDataRequest {
    /// 验证码应用ID
    captcha_app_id: u64,

    /// 查询开始时间，示例值：20220206
    start: u64,

    /// 查询结束时间，示例值：20220201
    end: u64,

    /// 查询类型 安全验证码小程序插件分类查询数据接口，请求量type=0、通过量type=1、
    /// 验证量type=2、拦截量type=3 小时级查询（五小时左右延迟）
    r#type: u8,
}

/// 安全验证码小程序插件分类查询数据接口返回
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct DescribeCaptchaMiniDataResponse {
    data: Vec<CaptchaQueryData>,
}

/// 安全验证码小程序插件查询请求数据概况请求
#[derive(Debug, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
pub struct DescribeCaptchaMiniDataSumRequest {
    /// 验证码应用ID
    captcha_app_id: u64,

    /// 查询开始时间，示例值：20220206
    start: u64,

    /// 查询结束时间，示例值：20220201
    end: u64,
}

/// 安全验证码小程序插件查询请求数据概况返回
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct DescribeCaptchaMiniDataSumResponse {
    /// 请求总量
    get_sum: u64,

    /// 请求验证成功量
    vfy_succ_sum: u64,

    /// 请求验证量
    vfy_sum: u64,

    /// 拦截攻击量
    attack_sum: u64,

    /// 票据校验总量
    check_ticket_sum: u64,

    /// 票据验证通过量
    ticket_throughput_sum: u64,

    /// 票据验证拦截量
    ticket_intercept_sum: u64,
}

/// 安全验证码小程序插件分类查询数据接口请求
#[derive(Debug, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
pub struct DescribeCaptchaMiniOperDataRequest {
    /// 验证码应用ID
    captcha_app_id: u64,

    /// 查询开始时间，示例值：20220206
    start: u64,

    /// 查询结束时间，示例值：20220201
    #[serde(skip_serializing_if = "Option::is_none")]
    end: Option<u64>,

    /// 查询类型
    r#type: u8,
}

/// 安全验证码小程序插件分类查询数据接口返回
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct DescribeCaptchaMiniOperDataResponse {
    data: CaptchaOperDataRes,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct CaptchaOperDataRes {
    /// 验证码加载耗时数据返回
    oper_data_load_time_unit_array: Option<Vec<CaptchaOperDataLoadTimeUnit>>,

    /// 验证码拦截情况数据返回
    oper_data_intercept_unit_array: Option<Vec<CaptchaOperDataInterceptUnit>>,

    /// 验证码尝试次数数据返回
    oper_data_try_times_unit_array: Option<Vec<CaptchaOperDataTryTimesUnit>>,

    /// 验证码尝试次数分布数据返回
    oper_data_try_times_distribute_unit_array: Option<Vec<CaptchaOperDataTryTimesDistributeUnit>>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct CaptchaOperDataLoadTimeUnit {
    /// 时间
    date_key: String,

    /// Market加载时间
    market_load_time: f64,

    /// AppId加载时间
    app_id_load_time: f64,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct CaptchaOperDataInterceptUnit {
    /// 时间
    date_key: String,

    /// 停止验证数量
    all_stop_cnt: f64,

    /// 图片停止加载数量
    pic_stop_cnt: f64,

    /// 策略拦截数量
    strategy_stop_cnt: f64,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct CaptchaOperDataTryTimesUnit {
    /// 时间
    date_key: String,

    /// 平均尝试次数
    cnt_per_pass: Vec<f64>,

    /// market平均尝试次数
    market_cnt_per_pass: f64,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct CaptchaOperDataTryTimesDistributeUnit {
    /// 尝试次数
    try_count: u64,

    /// 用户请求数量
    user_count: u64,
}

/// 安全验证码用户操作数据查询请求
#[derive(Debug, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
pub struct DescribeCaptchaOperDataRequest {
    /// 验证码应用ID
    captcha_app_id: u64,

    /// 查询开始时间，示例值：20220206
    start: u64,

    /// 查询结束时间，示例值：20220201
    #[serde(skip_serializing_if = "Option::is_none")]
    end: Option<u64>,

    /// 查询类型
    r#type: u8,
}

/// 安全验证码用户操作数据查询返回
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct DescribeCaptchaOperDataResponse {
    data: CaptchaOperDataRes,
}

/// 安全验证码用户操作票据数据查询请求
#[derive(Debug, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
pub struct DescribeCaptchaTicketDataRequest {
    /// 验证码应用ID
    captcha_app_id: u64,

    /// 查询开始时间，示例值：20220206
    start: u64,

    /// 查询结束时间，示例值：20220201
    #[serde(skip_serializing_if = "Option::is_none")]
    end: Option<u64>,
}

/// 安全验证码用户操作数据查询返回
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct DescribeCaptchaTicketDataResponse {
    data: CaptchaTicketDataRes,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct CaptchaTicketDataRes {
    ticket_amount_array: Vec<TicketAmountUnit>,
    ticket_through_array: Vec<TicketThroughUnit>,
    ticket_intercept_array: Vec<TicketInterceptUnit>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct TicketAmountUnit {
    /// 时间
    date_key: String,

    /// 票据验证总量
    amount: u64,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct TicketThroughUnit {
    /// 时间
    date_key: String,

    /// 票据验证的通过量
    through: u64,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct TicketInterceptUnit {
    /// 时间
    date_key: String,

    /// 票据验证拦截量
    intercept: u64,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct DescribeCaptchaUserAllAppIdResponse {
    data: Vec<CaptchaUserAllAppId>,
}

/// 更新验证码应用APPId信息请求
#[derive(Debug, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
pub struct UpdateCaptchaAppIdInfoRequest {
    /// 验证码应用ID
    captcha_app_id: u64,

    /// 应用名称
    app_name: String,

    /// 域名限制
    domain_limit: String,

    /// 场景
    scene_type: i64,

    /// 验证码类型
    cap_type: i64,

    /// 防控风险等级
    evil_intercept_grade: i64,

    /// 智能验证
    smart_verify: i64,

    /// 智能引擎
    smart_engine: i64,

    /// 界面风格
    scheme_color: String,

    /// 语言
    captcha_language: i64,

    /// 邮件告警
    mail_alarm: String,

    /// 是否全屏
    top_full_screen: i64,

    /// 流量控制
    traffic_threshold: i64,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct CaptchaUserAllAppId {
    /// 验证码应用ID
    captcha_app_id: u64,

    /// 注册应用名称
    app_name: String,

    /// 腾讯云APPID
    tc_app_id: u64,

    /// 渠道信息
    channel_info: String,
}

// ============================================================================
// 控制台 v2.0 验证统计相关接口共享数据结构
// 文档：https://cloud.tencent.com/document/api/1110/40481#CaptchaStatisticObj
// ============================================================================

/// 验证码统计图对象（CaptchaStatisticObj）
///
/// 被 [`Client::get_request_statistics`]、[`Client::get_ticket_statistics`]、
/// [`Client::get_total_request_statistics`]、[`Client::get_total_ticket_statistics`] 共用。
#[derive(Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
pub struct CaptchaStatisticObj {
    /// 请求总量
    action_total: i64,

    /// 验证总量
    verify_total: i64,

    /// 验证通过总量
    verify_through_total: i64,

    /// 验证拦截总量
    verify_intercept_total: i64,

    /// 票据校验总量
    ticket_total: i64,

    /// 票据通过总量
    ticket_through_total: i64,

    /// 票据拦截总量
    ticket_intercept_total: i64,

    /// 请求趋势图（可能为 null）
    request_trend: Option<Vec<RequestTrendObj>>,

    /// 拦截率趋势图（可能为 null）
    intercept_per_trend: Option<Vec<InterceptPerTrendObj>>,

    /// 票据校验趋势图（可能为 null）
    ticket_check_trend: Option<Vec<TicketCheckTrendObj>>,
}

/// 验证码请求趋势图对象（RequestTrendObj）
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct RequestTrendObj {
    /// 时间参数
    ftime: String,
    /// 请求量
    request_action: i64,
    /// 验证量
    request_verify: i64,
    /// 通过量
    request_throughput: i64,
    /// 拦截量
    request_intercept: i64,
}

/// 拦截率趋势对象（InterceptPerTrendObj）
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct InterceptPerTrendObj {
    /// 时间参数
    ftime: String,
    /// 拦截率
    request_intercept_per: f64,
    /// 答案拦截率
    answer_intercept_per: f64,
    /// 策略拦截率
    policy_intercept_per: f64,
}

/// 验证码票据校验趋势对象（TicketCheckTrendObj）
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct TicketCheckTrendObj {
    /// 时间参数
    ftime: String,
    /// 票据校验量
    ticket_count: i64,
    /// 票据通过量
    ticket_throughput: i64,
    /// 票据拦截量
    ticket_intercept: i64,
}

/// `Data` 字段为嵌套对象的统计响应。
///
/// 4 个新统计接口都返回 `{"Data": null|<CaptchaStatisticObj>, ...}`，
/// 使用 [`CaptchaResponse`] 的 `flatten` 机制将 `data: Option<CaptchaStatisticDataResponse>`
/// 提到顶层后，就能直接读到 `Data` 字段。
#[derive(Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase")]
pub struct CaptchaStatisticDataResponse {
    /// 查询后数据块（可能为 null）
    data: Option<CaptchaStatisticObj>,
}

// ----------------------------------------------------------------------------
// GetRequestStatistics
// ----------------------------------------------------------------------------

/// 查询单个 CaptchaAppID 验证数据请求
#[derive(Debug, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
pub struct GetRequestStatisticsRequest {
    /// 验证码 AppId（注意：此接口要求 String 类型）
    #[builder(into)]
    captcha_app_id: String,

    /// 开始时间字符串，示例：`"2022-05-14 01:00"`
    #[builder(into)]
    start_time_str: String,

    /// 结束时间字符串，示例：`"2022-06-15 20:00"`
    #[builder(into)]
    end_time_str: String,

    /// 查询粒度（"1"=分钟，"2"=小时，"3"=天）
    #[builder(into)]
    dimension: String,
}

// ----------------------------------------------------------------------------
// GetTicketStatistics
// ----------------------------------------------------------------------------

/// 查询单个 CaptchaAppID 票据校验数据请求
#[derive(Debug, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
pub struct GetTicketStatisticsRequest {
    /// 验证码 AppId
    #[builder(into)]
    captcha_app_id: String,

    /// 开始时间字符串，示例：`"2022-05-14 01:00"`
    #[builder(into)]
    start_time_str: String,

    /// 结束时间字符串，示例：`"2022-06-15 20:00"`
    #[builder(into)]
    end_time_str: String,

    /// 查询粒度（"1"=分钟，"2"=小时，"3"=天）
    #[builder(into)]
    dimension: String,
}

// ----------------------------------------------------------------------------
// GetTotalRequestStatistics
// ----------------------------------------------------------------------------

/// 查询全部验证统计数据请求
#[derive(Debug, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
pub struct GetTotalRequestStatisticsRequest {
    /// 开始时间字符串，示例：`"2022-05-14 01:00"`
    #[builder(into)]
    start_time_str: String,

    /// 结束时间字符串，示例：`"2022-06-15 20:00"`
    #[builder(into)]
    end_time_str: String,

    /// 查询粒度（"1"=分钟，"2"=小时，"3"=天）
    #[builder(into)]
    dimension: String,
}

// ----------------------------------------------------------------------------
// GetTotalTicketStatistics
// ----------------------------------------------------------------------------

/// 查询全部票据校验统计数据请求
#[derive(Debug, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
pub struct GetTotalTicketStatisticsRequest {
    /// 开始时间字符串，示例：`"2022-05-14 01:00"`
    #[builder(into)]
    start_time_str: String,

    /// 结束时间字符串，示例：`"2022-06-15 20:00"`
    #[builder(into)]
    end_time_str: String,

    /// 查询粒度（"1"=分钟，"2"=小时，"3"=天）
    #[builder(into)]
    dimension: String,
}

// ============================================================================
// 服务器相关接口 - 核查验证码票据结果
// ============================================================================

/// 核查验证码票据结果(Web及APP)请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/1110/36926>
#[derive(Debug, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
pub struct DescribeCaptchaResultRequest {
    /// 验证码类型，固定填值 9（默认即 9）
    #[builder(default = 9)]
    captcha_type: i64,

    /// 前端回调函数返回的用户验证票据
    #[builder(into)]
    ticket: String,

    /// 业务侧获取到的验证码使用者的外网 IP
    #[builder(into)]
    user_ip: String,

    /// 前端回调函数返回的随机字符串
    #[builder(into)]
    randstr: String,

    /// 验证码应用 ID（控制台查看）
    captcha_app_id: u64,

    /// 验证码应用密钥（服务器端校验密钥，请妥善保密）
    #[builder(into)]
    app_secret_key: String,

    /// 预留字段
    #[serde(skip_serializing_if = "Option::is_none")]
    business_id: Option<i64>,

    /// 预留字段
    #[serde(skip_serializing_if = "Option::is_none")]
    scene_id: Option<i64>,

    /// mac 地址或设备唯一标识
    #[builder(into)]
    #[serde(skip_serializing_if = "Option::is_none")]
    mac_address: Option<String>,

    /// 手机设备号
    #[builder(into)]
    #[serde(skip_serializing_if = "Option::is_none")]
    imei: Option<String>,

    /// 是否返回前端获取验证码时间，取值 1 表示需要返回
    #[serde(skip_serializing_if = "Option::is_none")]
    need_get_captcha_time: Option<i64>,
}

/// 核查验证码票据结果(Web及APP)返回
#[derive(Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
pub struct DescribeCaptchaResultResponse {
    /// 无感验证模式下的验证结果：0=请求无恶意；100=请求有恶意
    evil_level: i64,

    /// 前端获取验证码时间（时间戳）
    get_captcha_time: i64,

    /// 拦截类型（可能为 null）
    evil_bitmap: Option<i64>,

    /// 提交验证码时间
    submit_captcha_time: i64,

    /// 设备风险大类（可能为 null）
    device_risk_category: Option<String>,

    /// 验证码评分
    #[serde(default)]
    score: i64,
}

// ----------------------------------------------------------------------------
// DescribeCaptchaRceResult
// ----------------------------------------------------------------------------

/// Rce 融合验证核查验证码票据结果(Web及APP)请求
///
/// 字段集合与 [`DescribeCaptchaResultRequest`] 完全一致；为类型安全单独建模。
///
/// 官方文档：<https://cloud.tencent.com/document/product/1110/102104>
#[derive(Debug, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
pub struct DescribeCaptchaRceResultRequest {
    /// 验证码类型，固定填值 9（默认即 9）
    #[builder(default = 9)]
    captcha_type: i64,
    #[builder(into)]
    ticket: String,
    #[builder(into)]
    user_ip: String,
    #[builder(into)]
    randstr: String,
    captcha_app_id: u64,
    #[builder(into)]
    app_secret_key: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    business_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    scene_id: Option<i64>,
    #[builder(into)]
    #[serde(skip_serializing_if = "Option::is_none")]
    mac_address: Option<String>,
    #[builder(into)]
    #[serde(skip_serializing_if = "Option::is_none")]
    imei: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    need_get_captcha_time: Option<i64>,
}

/// Rce 检测结果
#[derive(Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
pub struct RceResult {
    user_id: String,
    post_time: i64,
    associate_account: String,
    user_ip: String,
    risk_level: String,
    risk_type: Vec<i64>,
    const_id: String,
    risk_information: String,
}

/// Rce 融合验证核查验证码票据结果(Web及APP)返回
#[derive(Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
pub struct DescribeCaptchaRceResultResponse {
    evil_level: i64,
    get_captcha_time: i64,
    evil_bitmap: Option<i64>,
    submit_captcha_time: i64,
    /// rce 检测结果
    rce_result: Option<RceResult>,
    device_risk_category: Option<String>,
}

// ----------------------------------------------------------------------------
// DescribeCaptchaMiniResult
// ----------------------------------------------------------------------------

/// 核查验证码票据结果(小程序插件)请求
///
/// 注：小程序插件版**没有 `Randstr` 字段**（与 Web 版的关键差异）。
///
/// 官方文档：<https://cloud.tencent.com/document/product/1110/48499>
#[derive(Debug, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
pub struct DescribeCaptchaMiniResultRequest {
    /// 验证码类型，固定填值 9（默认即 9）
    #[builder(default = 9)]
    captcha_type: i64,
    #[builder(into)]
    ticket: String,
    #[builder(into)]
    user_ip: String,
    captcha_app_id: u64,
    #[builder(into)]
    app_secret_key: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    business_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    scene_id: Option<i64>,
    #[builder(into)]
    #[serde(skip_serializing_if = "Option::is_none")]
    mac_address: Option<String>,
    #[builder(into)]
    #[serde(skip_serializing_if = "Option::is_none")]
    imei: Option<String>,
}

// ----------------------------------------------------------------------------
// DescribeCaptchaMiniRiskResult (deprecated)
// ----------------------------------------------------------------------------

/// 核查验证码小程序插件票据接入风控结果（已停用）
///
/// 服务端已停用，请使用 [`DescribeCaptchaMiniResultRequest`] 或 [`DescribeCaptchaResultRequest`]。
///
/// 官方文档：<https://cloud.tencent.com/document/product/1110/50711>
#[derive(Debug, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
pub struct DescribeCaptchaMiniRiskResultRequest {
    /// 验证码类型，固定填值 9（默认即 9）
    #[builder(default = 9)]
    captcha_type: i64,
    #[builder(into)]
    ticket: String,
    #[builder(into)]
    user_ip: String,
    captcha_app_id: u64,
    #[builder(into)]
    app_secret_key: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    business_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    scene_id: Option<i64>,
    #[builder(into)]
    #[serde(skip_serializing_if = "Option::is_none")]
    mac_address: Option<String>,
    #[builder(into)]
    #[serde(skip_serializing_if = "Option::is_none")]
    imei: Option<String>,
    /// 验证场景：1=活动防刷，2=登录保护，3=注册保护
    #[serde(skip_serializing_if = "Option::is_none")]
    scene_code: Option<i64>,
    /// 用户操作来源的微信开放账号
    #[builder(into)]
    #[serde(skip_serializing_if = "Option::is_none")]
    we_chat_open_id: Option<String>,
}

/// 拦截策略返回信息
#[derive(Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
pub struct OutputManageMarketingRiskValue {
    user_id: String,
    post_time: i64,
    associate_account: String,
    user_ip: String,
    risk_level: String,
    risk_type: Vec<i64>,
}

/// 核查验证码小程序插件票据接入风控结果（已停用）返回
#[derive(Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase")]
pub struct DescribeCaptchaMiniRiskResultResponse {
    manage_marketing_risk_value: Option<OutputManageMarketingRiskValue>,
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
