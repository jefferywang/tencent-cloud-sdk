use bon::Builder;
use serde::{Deserialize, Serialize};

// ============================================================================
// 短信统计相关接口
// ============================================================================

// ----------------------------------------------------------------------------
// CallbackStatusStatistics
// ----------------------------------------------------------------------------

/// 回执数据统计请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/382/55966>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CallbackStatusStatisticsRequest {
    /// 起始时间，格式 `yyyymmddhh`，精确到小时。示例值：`"2024090800"`
    #[builder(into)]
    pub begin_time: String,

    /// 结束时间，格式 `yyyymmddhh`，精确到小时。
    /// 注：EndTime 必须大于等于 BeginTime，且相差不超过 32 天。
    /// 示例值：`"2024090823"`
    #[builder(into)]
    pub end_time: String,

    /// 短信 SdkAppId，在短信控制台添加应用后生成的实际 SdkAppId。
    /// 示例值：`"1400006666"`
    #[builder(into)]
    pub sms_sdk_app_id: String,

    /// 最大上限。注：目前固定设置为 `0`
    #[builder(default = 0)]
    pub limit: u64,

    /// 偏移量。注：目前固定设置为 `0`
    #[builder(default = 0)]
    pub offset: u64,
}

/// 回执数据统计响应包体
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CallbackStatusStatistics {
    /// 收到回执的短信总条数。示例值：`1745`
    pub callback_count: i64,
    /// 短信请求成功条数。示例值：`1880`
    pub request_success_count: i64,
    /// 回执失败条数。示例值：`401`
    pub callback_fail_count: i64,
    /// 回执成功条数。示例值：`1344`
    pub callback_success_count: i64,
    /// 运营商内部错误条数
    pub internal_error_count: i64,
    /// 号码无效或空号条数
    pub invalid_number_count: i64,
    /// 停机、关机等错误条数
    pub shutdown_error_count: i64,
    /// 黑名单条数
    pub black_list_count: i64,
    /// 频率限制条数
    pub frequency_limit_count: i64,
}

/// 回执数据统计返回
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CallbackStatusStatisticsResponse {
    /// 回执数据统计响应包体
    pub callback_status_statistics: CallbackStatusStatistics,
}

// ----------------------------------------------------------------------------
// SendStatusStatistics
// ----------------------------------------------------------------------------

/// 发送短信数据统计请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/382/55965>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct SendStatusStatisticsRequest {
    /// 起始时间，格式 `yyyymmddhh`，精确到小时。示例值：`"2024090800"`
    #[builder(into)]
    pub begin_time: String,

    /// 结束时间，格式 `yyyymmddhh`，精确到小时。
    /// 注：EndTime 必须大于等于 BeginTime。示例值：`"2024090823"`
    #[builder(into)]
    pub end_time: String,

    /// 短信 SdkAppId。示例值：`"1400006666"`
    #[builder(into)]
    pub sms_sdk_app_id: String,

    /// 最大上限。注：目前固定设置为 `0`
    #[builder(default = 0)]
    pub limit: u64,

    /// 偏移量。注：目前固定设置为 `0`
    #[builder(default = 0)]
    pub offset: u64,
}

/// 发送数据统计响应包体
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SendStatusStatistics {
    /// 计费条数。示例值：`1880`
    pub fee_count: i64,
    /// 短信请求总数量。示例值：`1880`
    pub request_count: i64,
    /// 短信请求成功数量。示例值：`1880`
    pub request_success_count: i64,
}

/// 发送短信数据统计返回
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SendStatusStatisticsResponse {
    /// 发送数据统计响应包体
    pub send_status_statistics: SendStatusStatistics,
}

// ----------------------------------------------------------------------------
// SmsPackagesStatistics
// ----------------------------------------------------------------------------

/// 套餐包信息统计请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/382/55964>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct SmsPackagesStatisticsRequest {
    /// 短信 SdkAppId。示例值：`"1400006666"`
    #[builder(into)]
    pub sms_sdk_app_id: String,

    /// 最大上限（需要拉取的套餐包个数）。Limit 默认最大值为 500。示例值：`2`
    pub limit: u64,

    /// 偏移量。示例值：`0`
    pub offset: u64,

    /// 起始时间，格式 `yyyymmddhh`，精确到小时。
    /// 接口返回 BeginTime 到 EndTime 之间创建的套餐包统计信息。示例值：`"2024050113"`
    #[builder(into)]
    pub begin_time: String,

    /// 结束时间，格式 `yyyymmddhh`，精确到小时。
    /// EndTime 必须大于 BeginTime 且小于当前时间。示例值：`"2024050118"`
    #[builder(into)]
    pub end_time: String,
}

/// 套餐包统计数据
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SmsPackagesStatistics {
    /// 套餐包创建时间（Unix 时间戳）。示例值：`1617292800`
    pub package_create_time: i64,
    /// 套餐包生效时间（Unix 时间戳）。示例值：`1619884800`
    pub package_effective_time: i64,
    /// 套餐包过期时间（Unix 时间戳）。示例值：`1617292800`
    pub package_expired_time: i64,
    /// 套餐包总量（短信条数）。示例值：`1000`
    pub package_amount: i64,
    /// 套餐包当前使用量。示例值：`1000`
    pub current_usage: i64,
    /// 套餐包 ID。示例值：`1000791745`
    pub package_id: i64,
    /// 套餐包类型。示例值：`1`
    pub package_type: i64,
}

/// 套餐包信息统计返回
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SmsPackagesStatisticsResponse {
    /// 套餐包统计列表
    pub sms_packages_statistics_set: Vec<SmsPackagesStatistics>,
}

// ============================================================================
// 短信模板相关接口
// ============================================================================

// ----------------------------------------------------------------------------
// AddSmsTemplate
// ----------------------------------------------------------------------------

/// 添加短信模板请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/382/55974>
///
/// 注：个人认证用户不支持使用 API 申请短信正文模板，需登录控制台申请。
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct AddSmsTemplateRequest {
    /// 模板名称。示例值：`"验证码"`
    #[builder(into)]
    pub template_name: String,

    /// 模板内容。示例值：`"您的验证码是{1}"`
    #[builder(into)]
    pub template_content: String,

    /// 短信类型：`1`=营销短信，`2`=通知短信，`3`=验证码短信。示例值：`3`
    pub sms_type: i64,

    /// 是否国际/港澳台短信：`0`=国内短信，`1`=国际/港澳台短信。示例值：`0`
    pub international: i64,

    /// 模板备注，例如申请原因、使用场景等。示例值：`"业务验证码"`
    #[builder(into)]
    pub remark: String,
}

/// 添加短信模板响应包体
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AddTemplateStatus {
    /// 模板 ID。示例值：`"1110"`
    pub template_id: String,
}

/// 添加短信模板返回
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AddSmsTemplateResponse {
    /// 添加短信模板响应
    pub add_template_status: AddTemplateStatus,
}

// ----------------------------------------------------------------------------
// DeleteSmsTemplate
// ----------------------------------------------------------------------------

/// 删除短信模板请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/382/55973>
///
/// 注：个人认证用户不支持使用 API 删除短信正文模板，需登录控制台删除。
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteSmsTemplateRequest {
    /// 待删除的模板 ID。示例值：`1110`
    pub template_id: i64,
}

/// 删除短信模板响应包体
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DeleteTemplateStatus {
    /// 删除时间（Unix 时间戳）。示例值：`1578988506`
    pub delete_time: i64,
    /// 删除状态描述。示例值：`"return successfully!"`
    pub delete_status: String,
}

/// 删除短信模板返回
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DeleteSmsTemplateResponse {
    /// 删除模板响应
    pub delete_template_status: DeleteTemplateStatus,
}

// ----------------------------------------------------------------------------
// DescribeSmsTemplateList
// ----------------------------------------------------------------------------

/// 短信模板状态查询请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/382/52067>
///
/// 注：个人认证用户不支持使用 API 查询，需登录控制台查询。仅支持主账号调用。
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeSmsTemplateListRequest {
    /// 是否国际/港澳台短信：`0`=国内短信，`1`=国际/港澳台短信。示例值：`0`
    pub international: i64,

    /// 模板 ID 数组。数组为空时默认查询模板列表，需配合 Limit 和 Offset。
    /// 默认数组长度最大 100。示例值：`[1110]`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_id_set: Option<Vec<i64>>,

    /// 最大上限，最多 100。默认为 0，TemplateIdSet 为空时启用。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u64>,

    /// 偏移量。默认为 0，TemplateIdSet 为空时启用。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u64>,
}

/// 短信模板状态信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeTemplateListStatus {
    /// 模板名称。示例值：`"验证码"`
    pub template_name: String,
    /// 模板 ID。示例值：`1110`
    pub template_id: i64,
    /// 是否国际/港澳台短信：`0`=国内短信，`1`=国际/港澳台短信
    pub international: i64,
    /// 审核回复（审核未通过时的原因）
    pub review_reply: String,
    /// 创建时间（Unix 时间戳，秒）。示例值：`1617379200`
    pub create_time: i64,
    /// 模板内容。示例值：`"您的验证码是{1}"`
    pub template_content: String,
    /// 模板状态码：`0` 已通过审核，其它值表示未通过或其他状态
    pub status_code: i64,
}

/// 短信模板状态查询返回
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeSmsTemplateListResponse {
    /// 获取短信模板信息响应
    pub describe_template_status_set: Vec<DescribeTemplateListStatus>,
}

// ----------------------------------------------------------------------------
// ModifySmsTemplate
// ----------------------------------------------------------------------------

/// 修改短信模板请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/382/55972>
///
/// 注：仅当模板状态为**待审核**或**已拒绝**时才能修改，**已审核通过**的模板不支持修改。
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifySmsTemplateRequest {
    /// 待修改模板的 ID。示例值：`1110`
    pub template_id: i64,

    /// 新的模板名称。示例值：`"腾讯云"`
    #[builder(into)]
    pub template_name: String,

    /// 新的模板内容。示例值：`"您的验证码是{1}"`
    #[builder(into)]
    pub template_content: String,

    /// 短信类型：`1`=营销短信，`2`=通知短信，`3`=验证码短信。示例值：`3`
    pub sms_type: i64,

    /// 是否国际/港澳台短信：`0`=国内短信，`1`=国际/港澳台短信。
    /// **需与原模板保持一致，不可跨类型修改**。示例值：`0`
    pub international: i64,

    /// 模板备注。示例值：`"业务验证码"`
    #[builder(into)]
    pub remark: String,
}

/// 修改模板响应包体
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ModifyTemplateStatus {
    /// 模板 ID。示例值：`1110`
    pub template_id: i64,
}

/// 修改短信模板返回
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ModifySmsTemplateResponse {
    /// 修改模板的响应结果
    pub modify_template_status: ModifyTemplateStatus,
}

// ============================================================================
// 短信签名相关接口
// ============================================================================

// ----------------------------------------------------------------------------
// AddSmsSign
// ----------------------------------------------------------------------------

/// 添加短信签名请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/382/55971>
///
/// 注：个人认证用户不支持使用 API 申请短信签名，需登录控制台申请。
///
/// **`SignType` 与 `DocumentType` 的搭配关系**：
/// - SignType=0（公司）→ DocumentType=0/1
/// - SignType=1（APP，国内已不再支持）→ DocumentType=0/1/2/3/4
/// - SignType=4（商标）→ DocumentType=7
/// - SignType=5（政府/机关事业单位/其他机构）→ DocumentType=2/3
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct AddSmsSignRequest {
    /// 签名名称。注：不能重复申请已通过或待审核的签名。示例值：`"腾讯云"`
    #[builder(into)]
    pub sign_name: String,

    /// 签名类型：`0`=公司，`1`=APP，`4`=商标，`5`=政府/机关事业单位/其他机构。
    /// 示例值：`0`
    pub sign_type: i64,

    /// 证明类型：`0`=三证合一，`1`=企业营业执照，`2`=组织机构代码证书，
    /// `3`=社会信用代码证书，`4`=应用后台管理截图（国内已不再支持），`7`=商标注册书。
    /// 示例值：`1`
    pub document_type: i64,

    /// 是否国际/港澳台短信：`0`=国内短信，`1`=国际/港澳台短信。示例值：`0`
    pub international: i64,

    /// 签名用途：`0`=自用，`1`=他用。示例值：`0`
    pub sign_purpose: i64,

    /// 签名对应的资质证明图片。需先 base64 编码并去除前缀 `data:image/jpeg;base64,`
    #[builder(into)]
    pub proof_image: String,

    /// 委托授权证明图片（base64 处理同上）。仅当 `SignPurpose=1`（他用）时生效。
    #[builder(into)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub commission_image: Option<String>,

    /// 签名的申请备注。示例值：`"业务自用申请"`
    #[builder(into)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remark: Option<String>,

    /// 已审核通过的国内短信资质 ID（国内短信需填写，国际短信无需填写）。
    /// 示例值：`1000001`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub qualification_id: Option<i64>,
}

/// 添加签名响应包体
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AddSignStatus {
    /// 签名 ID。示例值：`1110`
    pub sign_id: i64,
}

/// 添加短信签名返回
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AddSmsSignResponse {
    /// 添加签名响应
    pub add_sign_status: AddSignStatus,
}

// ----------------------------------------------------------------------------
// DeleteSmsSign
// ----------------------------------------------------------------------------

/// 删除短信签名请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/382/55970>
///
/// 注：个人认证用户不支持使用 API 删除短信签名，需登录控制台操作。
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteSmsSignRequest {
    /// 待删除的签名 ID。示例值：`1110`
    pub sign_id: i64,
}

/// 删除签名响应包体
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DeleteSignStatus {
    /// 删除时间（Unix 时间戳）。示例值：`1578988506`
    pub delete_time: i64,
    /// 删除状态描述。示例值：`"return successfully!"`
    pub delete_status: String,
}

/// 删除短信签名返回
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DeleteSmsSignResponse {
    /// 删除签名响应
    pub delete_sign_status: DeleteSignStatus,
}

// ----------------------------------------------------------------------------
// DescribeSmsSignList
// ----------------------------------------------------------------------------

/// 短信签名状态查询请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/382/55969>
///
/// 注：个人认证用户不支持使用 API 查询，需登录控制台查询。
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeSmsSignListRequest {
    /// 是否国际/港澳台短信：`0`=国内短信，`1`=国际/港澳台短信。示例值：`0`
    pub international: i64,

    /// 签名 ID 数组。默认数组最大长度 100。示例值：`[1110]`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sign_id_set: Option<Vec<i64>>,

    /// 最大上限，最多 100。默认为 10，仅在 SignIdSet 为空时启用。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u64>,

    /// 偏移量。默认为 0，仅在 SignIdSet 为空时启用。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u64>,
}

/// 签名状态信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeSignListStatus {
    /// 签名 ID。示例值：`1110`
    pub sign_id: i64,
    /// 签名名称。示例值：`"腾讯云"`
    pub sign_name: String,
    /// 是否国际/港澳台签名：`0`=国内，`1`=国际/港澳台
    pub international: i64,
    /// 签名状态码
    pub status_code: i64,
    /// 审核回复
    pub review_reply: String,
    /// 创建时间（Unix 时间戳，秒）。示例值：`1617508800`
    pub create_time: i64,
}

/// 短信签名状态查询返回
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeSmsSignListResponse {
    /// 获取签名信息响应
    pub describe_sign_list_status_set: Vec<DescribeSignListStatus>,
}

// ----------------------------------------------------------------------------
// ModifySmsSign
// ----------------------------------------------------------------------------

/// 修改短信签名请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/382/55968>
///
/// 注：仅当签名为**待审核**或**已拒绝**状态时才可修改，**已审核通过**的签名不支持修改。
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifySmsSignRequest {
    /// 待修改的签名 ID。示例值：`1110`
    pub sign_id: i64,

    /// 签名名称。示例值：`"腾讯云"`
    #[builder(into)]
    pub sign_name: String,

    /// 签名类型：`0`=公司，`1`=APP，`4`=商标，`5`=政府/机关事业单位/其他机构。
    /// 示例值：`0`
    pub sign_type: i64,

    /// 证明类型，参见 [`AddSmsSignRequest::document_type`] 字段说明。示例值：`1`
    pub document_type: i64,

    /// 是否国际/港澳台短信：`0`=国内短信，`1`=国际/港澳台短信。
    /// **需与原签名一致，不可跨类型修改**。示例值：`0`
    pub international: i64,

    /// 签名用途：`0`=自用，`1`=他用。示例值：`0`
    pub sign_purpose: i64,

    /// 资质证明图片，需 base64 编码并去除前缀 `data:image/jpeg;base64,`
    #[builder(into)]
    pub proof_image: String,

    /// 委托授权证明（仅 SignPurpose=1 他用时生效）。
    #[builder(into)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub commission_image: Option<String>,

    /// 签名的申请备注。示例值：`"自用业务申请"`
    #[builder(into)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remark: Option<String>,

    /// 已审核通过的国内短信资质 ID。示例值：`1000001`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub qualification_id: Option<i64>,
}

/// 修改签名响应包体
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ModifySignStatus {
    /// 签名 ID。示例值：`1110`
    pub sign_id: i64,
}

/// 修改短信签名返回
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ModifySmsSignResponse {
    /// 修改签名响应
    pub modify_sign_status: ModifySignStatus,
}

// ============================================================================
// 拉取状态相关接口
// ============================================================================

// ----------------------------------------------------------------------------
// PullSmsReplyStatus
// ----------------------------------------------------------------------------

/// 拉取短信回复状态请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/382/55979>
///
/// 注：此接口需要联系腾讯云短信小助手开通。同一号码一次下发的状态数据仅能拉取一次。
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct PullSmsReplyStatusRequest {
    /// 拉取最大条数，最多 100 条。示例值：`100`
    pub limit: u64,

    /// 短信 SdkAppId。示例值：`"1400006666"`
    #[builder(into)]
    pub sms_sdk_app_id: String,
}

/// 短信回复状态
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PullSmsReplyStatus {
    /// 短信扩展码。示例值：`"11"`
    pub extend_code: String,
    /// 国家（或地区）码。示例值：`"86"`
    pub country_code: String,
    /// 手机号码（E.164 标准格式）。示例值：`"+8618501234444"`
    pub phone_number: String,
    /// 短信签名名称。示例值：`"腾讯云"`
    pub sign_name: String,
    /// 用户回复的内容。示例值：`"1"`
    pub reply_content: String,
    /// 用户回复时间（UNIX 时间戳，单位秒）。示例值：`1620734188`
    pub reply_time: i64,
    /// 用户实际接收号码（不含国家码）。示例值：`"18501234444"`
    pub subscriber_number: String,
}

/// 拉取短信回复状态返回
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PullSmsReplyStatusResponse {
    /// 回复状态响应集合
    pub pull_sms_reply_status_set: Vec<PullSmsReplyStatus>,
}

// ----------------------------------------------------------------------------
// PullSmsReplyStatusByPhoneNumber
// ----------------------------------------------------------------------------

/// 拉取单个号码短信回复状态请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/382/55978>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct PullSmsReplyStatusByPhoneNumberRequest {
    /// 拉取起始时间，UNIX 时间戳（秒）。注：最大可拉取当前时期前 7 天的数据。
    /// 示例值：`1464624000`
    pub begin_time: i64,

    /// 偏移量。注：目前固定设置为 `0`
    #[builder(default = 0)]
    pub offset: u64,

    /// 拉取最大条数，最多 100。示例值：`2`
    pub limit: u64,

    /// 下发目的手机号码（E.164 标准格式）。示例值：`"+8618501234444"`
    #[builder(into)]
    pub phone_number: String,

    /// 短信 SdkAppId。示例值：`"1400006666"`
    #[builder(into)]
    pub sms_sdk_app_id: String,

    /// 拉取截止时间，UNIX 时间戳（秒）。示例值：`1464624123`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_time: Option<i64>,
}

/// 拉取单个号码短信回复状态返回
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PullSmsReplyStatusByPhoneNumberResponse {
    /// 回复状态响应集合
    pub pull_sms_reply_status_set: Vec<PullSmsReplyStatus>,
}

// ----------------------------------------------------------------------------
// PullSmsSendStatus
// ----------------------------------------------------------------------------

/// 拉取短信下发状态请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/382/55977>
///
/// 注：此接口需要联系腾讯云短信小助手开通。同一号码一次下发的状态数据仅能拉取一次。
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct PullSmsSendStatusRequest {
    /// 拉取最大条数，最多 100 条。示例值：`100`
    pub limit: u64,

    /// 短信 SdkAppId。示例值：`"1400006666"`
    #[builder(into)]
    pub sms_sdk_app_id: String,
}

/// 短信下发状态
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PullSmsSendStatus {
    /// 用户实际接收到短信的时间（Unix 时间戳）。示例值：`1620734188`
    pub user_receive_time: i64,
    /// 国家（地区）码。示例值：`"86"`
    pub country_code: String,
    /// 用户号码（不带国家码）。示例值：`"18501234444"`
    pub subscriber_number: String,
    /// 手机号码（E.164 标准）。示例值：`"+8618501234444"`
    pub phone_number: String,
    /// 本次发送流水号。示例值：`"5000:1045710669157053657849499619"`
    pub serial_no: String,
    /// 实际是否收到短信接收状态：`"SUCCESS"`（成功）、`"FAIL"`（失败）
    pub report_status: String,
    /// 用户接收短信状态描述。示例值：`"DELIVRD"`
    pub description: String,
    /// 用户的 session 内容，与 SendSms 中的 SessionContext 一致
    pub session_context: String,
}

/// 拉取短信下发状态返回
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PullSmsSendStatusResponse {
    /// 下发状态响应集合
    pub pull_sms_send_status_set: Vec<PullSmsSendStatus>,
}

// ----------------------------------------------------------------------------
// PullSmsSendStatusByPhoneNumber
// ----------------------------------------------------------------------------

/// 拉取单个号码短信下发状态请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/382/55976>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct PullSmsSendStatusByPhoneNumberRequest {
    /// 拉取起始时间，UNIX 时间戳（秒）。注：最大可拉取当前时期前 7 天的数据。
    /// 示例值：`1464624000`
    pub begin_time: i64,

    /// 偏移量。注：目前固定设置为 `0`
    #[builder(default = 0)]
    pub offset: u64,

    /// 拉取最大条数，最多 100。示例值：`2`
    pub limit: u64,

    /// 下发目的手机号码（E.164 标准格式）。示例值：`"+8618501234444"`
    #[builder(into)]
    pub phone_number: String,

    /// 短信 SdkAppId。示例值：`"1400006666"`
    #[builder(into)]
    pub sms_sdk_app_id: String,

    /// 拉取截止时间，UNIX 时间戳（秒）。示例值：`1464624123`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_time: Option<i64>,
}

/// 拉取单个号码短信下发状态返回
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PullSmsSendStatusByPhoneNumberResponse {
    /// 下发状态响应集合
    pub pull_sms_send_status_set: Vec<PullSmsSendStatus>,
}

// ============================================================================
// 短信号码相关接口
// ============================================================================

// ----------------------------------------------------------------------------
// DescribePhoneNumberInfo
// ----------------------------------------------------------------------------

/// 号码信息查询请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/382/61755>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribePhoneNumberInfoRequest {
    /// 查询手机号码（E.164 标准），单次请求最多支持 200 个手机号。
    /// 示例值：`["+8618501234444"]`
    #[builder(into)]
    pub phone_number_set: Vec<String>,
}

/// 号码信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PhoneNumberInfo {
    /// 状态码，请求成功时为 `"Ok"`，失败时为对应错误码
    pub code: String,
    /// 状态码对应的描述信息。示例值：`"Describe success"`
    pub message: String,
    /// 国家（或地区）码。示例值：`"86"`
    pub nation_code: String,
    /// 规范的 E.164 标准号码。示例值：`"+8618501234444"`
    pub phone_number: String,
    /// 用户号码（不含国家码部分）。示例值：`"18501234444"`
    pub subscriber_number: String,
    /// 国家（或地区）码 ISO 标准编码（两位字母）。示例值：`"CN"`
    pub iso_code: String,
    /// 国家（或地区）名称。示例值：`"China"`
    pub iso_name: String,
}

/// 号码信息查询返回
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribePhoneNumberInfoResponse {
    /// 获取号码信息
    pub phone_number_info_set: Vec<PhoneNumberInfo>,
}

// ============================================================================
// 短信转化率相关接口
// ============================================================================

// ----------------------------------------------------------------------------
// ReportConversion
// ----------------------------------------------------------------------------

/// 上报转化率请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/382/79152>
///
/// 注：此接口为白名单方式对外开放，需联系腾讯云短信小助手开通。
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ReportConversionRequest {
    /// 短信应用 ID。示例值：`"1400000001"`
    #[builder(into)]
    pub sms_sdk_app_id: String,

    /// 发送短信返回的流水号（对应 SendSms 接口返回的 SerialNo）。
    /// 示例值：`"a12gb4e2-sd11-5dx6-aav9-8f3d97xa2xu7"`
    #[builder(into)]
    pub serial_no: String,

    /// 用户回填时间，UNIX 时间戳（秒）。示例值：`1658310430`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conversion_time: Option<i64>,
}

/// 转化率上报状态
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ReportConversionStatus {
    /// 上报结果状态码，`"OK"` 表示成功
    pub code: String,
    /// 上报结果描述信息。示例值：`"success"`
    pub message: String,
}

/// 上报转化率返回
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ReportConversionResponse {
    /// 转化率上报响应包体
    pub report_conversion_status: ReportConversionStatus,
}

// ============================================================================
// 发送短信相关接口
// ============================================================================

// ----------------------------------------------------------------------------
// SendSms
// ----------------------------------------------------------------------------

/// 发送短信请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/382/55981>
///
/// 支持发送验证码、通知类短信和营销短信，支持国内短信与国际/港澳台短信。
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct SendSmsRequest {
    /// 下发手机号码（E.164 标准），单次请求最多支持 200 个手机号且要求全为境内手机号
    /// 或全为境外手机号。示例值：`["+8618501234444"]`
    #[builder(into)]
    pub phone_number_set: Vec<String>,

    /// 短信 SdkAppId。示例值：`"1400006666"`
    #[builder(into)]
    pub sms_sdk_app_id: String,

    /// 模板 ID，必须填写已审核通过的模板 ID。示例值：`"1110"`
    #[builder(into)]
    pub template_id: String,

    /// 短信签名内容（UTF-8 编码），必须填写已审核通过的签名。
    /// 国内短信此参数必填，国际/港澳台短信非必填。示例值：`"腾讯云"`
    #[builder(into)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sign_name: Option<String>,

    /// 模板参数。模板参数的个数需与 TemplateId 对应模板的变量个数保持一致。
    /// 示例值：`["4370"]`
    #[builder(into)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_param_set: Option<Vec<String>>,

    /// 短信码号扩展号（默认未开通）。示例值：`"10"`
    #[builder(into)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extend_code: Option<String>,

    /// 用户的 session 内容，server 会原样返回。长度需小于 512 字节。
    /// 示例值：`"outside_1729495320_1011"`
    #[builder(into)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_context: Option<String>,

    /// 国际/港澳台短信 Sender ID。国内短信无需填写。示例值：`"Qsms"`
    #[builder(into)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sender_id: Option<String>,
}

/// 短信发送状态
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SendStatus {
    /// 发送流水号。示例值：`"5000:1045710669157053657849499619"`
    pub serial_no: String,
    /// 手机号码（E.164 标准格式）。示例值：`"+8618501234444"`
    pub phone_number: String,
    /// 计费条数。示例值：`1`
    pub fee: i64,
    /// 用户 session 内容，原样返回
    pub session_context: String,
    /// 发送状态码，`"Ok"` 表示成功，其它为错误码
    pub code: String,
    /// 发送状态信息描述。示例值：`"send success"`
    pub message: String,
    /// 国家（或地区）码。示例值：`"CN"`
    pub iso_code: String,
}

/// 发送短信返回
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SendSmsResponse {
    /// 短信发送状态列表
    pub send_status_set: Vec<SendStatus>,
}

// ----------------------------------------------------------------------------
// SendMultiGlobalSms
// ----------------------------------------------------------------------------

/// 批量国际短信信息项
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct MultiSmsInfo {
    /// 国际/港澳台手机号码（E.164 格式）。示例值：`"+60198***000"`
    #[builder(into)]
    pub phone_number: String,

    /// 模板 ID，必须填已审核通过的国际/港澳台模板 ID。示例值：`"1800308"`
    #[builder(into)]
    pub template_id: String,

    /// 模板参数列表，无参数模板可不填。示例值：`["190191"]`
    #[builder(into)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_param_set: Option<Vec<String>>,

    /// 国际/港澳台短信 SenderId（发送方标识）。示例值：`"Qsms"`
    #[builder(into)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sender_id: Option<String>,

    /// 用户的 session 上下文，最大长度不超过限制，原样返回。
    /// 示例值：`"outside_1776313405_1001"`
    #[builder(into)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_context: Option<String>,
}

/// 批量发送国际短信请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/382/130946>
///
/// 单次请求最多支持 200 个号码且要求**全为国际/港澳台号码**。
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct SendMultiGlobalSmsRequest {
    /// 短信 SdkAppId。示例值：`"1400006666"`
    #[builder(into)]
    pub sms_sdk_app_id: String,

    /// 批量发送信息列表，单次请求最多 200 个号码且要求全为国际/港澳台号码
    pub multi_sms_info_set: Vec<MultiSmsInfo>,
}

/// 批量国际短信发送状态
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SendMultiStatus {
    /// 错误码，发送成功为 `"Ok"`，失败为对应错误码
    pub code: String,
    /// 错误信息描述。示例值：`"send success"`
    pub message: String,
    /// 请求的手机号码。示例值：`"+60198***000"`
    pub phone_number: String,
    /// 计费条数（成功时计费，失败时通常为 0）。示例值：`1`
    pub fee: i64,
    /// 国家/地区码（ISO 国家代码）。示例值：`"MY"`
    pub iso_code: String,
    /// 发送流水号，用于业务定位与回执对账。
    /// 示例值：`"a84166ff-8c6c-41f7-923b-9fdd27fd0fe4"`
    pub serial_no: String,
    /// 用户原样传入的 session 上下文。示例值：`"outside_1776313405_1001"`
    pub session_context: String,
}

/// 批量发送国际短信返回
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SendMultiGlobalSmsResponse {
    /// 短信批量发送状态列表
    pub send_multi_status_set: Vec<SendMultiStatus>,
}
