//! 安全配置相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use secrecy::SecretString;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// 精准防护条件
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AclCondition {
    /// 匹配字段，取值有： host：请求域名； sip：客户端IP； ua：User-Agent； cookie：会话 Cookie； cgi：CGI 脚本； xff：XFF 扩展头部；
    /// url：请求 URL； accept：请求内容类型； method：请求方式； header：请求头部； app_proto：应用层协议； sip_proto：网络层协议； uabot：UA
    /// 特征规则，仅bot自定义规则可用； idcid：IDC 规则，仅bot自定义规则可用； sipbot：搜索引擎规则，仅bot自定义规则可用；
    /// portrait：画像分析，仅bot自定义规则可用； header_seq：请求头顺序，仅bot自定义规则可用； hdr：请求正文，仅Web防护自定义规则可用。
    #[builder(into)]
    pub match_from: Option<String>,
    /// 匹配字符串。当 MatchFrom 为 header 时，可以填入 header 的 key 作为参数。
    #[builder(into)]
    pub match_param: Option<String>,
    /// 匹配关系，取值有： equal：字符串等于； not_equal：数值不等于； include：字符包含； not_include：字符不包含； match：ip匹配；
    /// not_match：ip不匹配； include_area：地域包含； is_empty：存在字段但值为空； not_exists：不存在关键字段； regexp：正则匹配；
    /// len_gt：数值大于； len_lt：数值小于； len_eq：数值等于； match_prefix：前缀匹配； match_suffix：后缀匹配； wildcard：通配符。
    #[builder(into)]
    pub operator: Option<String>,
    /// 匹配内容。
    #[builder(into)]
    pub match_content: Option<String>,
}

/// ACL配置
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AclConfig {
    /// 开关，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub switch: Option<String>,
    /// 用户自定义规则。
    #[builder(into)]
    pub acl_user_rules: Option<Vec<AclUserRule>>,
    /// 托管定制规则
    #[builder(into)]
    pub customizes: Option<Vec<AclUserRule>>,
}

/// 用户自定义规则
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AclUserRule {
    /// 规则名。
    #[builder(into)]
    pub rule_name: Option<String>,
    /// 处罚动作，取值有： trans：放行； drop：拦截； monitor：观察； ban：IP 封禁； redirect：重定向； page：指定页面； alg：JavaScript 挑战。
    #[builder(into)]
    pub action: Option<String>,
    /// 规则状态，取值有： on：生效； off：失效。
    #[builder(into)]
    pub rule_status: Option<String>,
    /// 自定义规则。
    #[builder(into)]
    pub acl_conditions: Option<Vec<AclCondition>>,
    /// 规则优先级，取值范围0-100。
    #[builder(into)]
    pub rule_priority: Option<i64>,
    /// 规则 Id。仅出参使用。
    #[builder(into)]
    pub rule_id: Option<i64>,
    /// 更新时间。仅出参使用。
    #[builder(into)]
    pub update_time: Option<String>,
    /// ip 封禁的惩罚时间。Action 是 ban 时必填，且不能为空，取值范围0-2天。
    #[builder(into)]
    pub punish_time: Option<i64>,
    /// ip 封禁的惩罚时间单位，取值有： second：秒； minutes：分； hour：小时。 默认为 second。
    #[builder(into)]
    pub punish_time_unit: Option<String>,
    /// 自定义返回页面的名称。Action 是 page 时必填，且不能为空。
    #[builder(into)]
    pub name: Option<String>,
    /// 自定义响应 Id。该 Id 可通过查询自定义错误页列表接口获取。默认值为default，使用系统默认页面。Action 是 page 时必填，且不能为空。
    #[builder(into)]
    pub custom_response_id: Option<String>,
    /// 自定义返回页面的响应码。Action 是 page 时必填，且不能为空，取值: 100~600，不支持 3xx 响应码。默认值：567。
    #[builder(into)]
    pub response_code: Option<i64>,
    /// 重定向时候的地址。Action 是 redirect 时必填，且不能为空。
    #[builder(into)]
    pub redirect_url: Option<String>,
}

/// AI规则引擎防护
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AiRule {
    /// AI规则引擎状态，取值有： smart_status_close：关闭； smart_status_open：拦截处置； smart_status_observe：观察处置。
    #[builder(into)]
    pub mode: Option<String>,
}

/// Bot主动特征识别客户端行为校验。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AlgDetectJS {
    /// 操作名称。
    #[builder(into)]
    pub name: Option<String>,
    /// 工作量证明 (proof_Of-Work)校验强度，默认low，取值有： low：低； middle：中； high：高。
    #[builder(into)]
    pub work_level: Option<String>,
    /// 执行方式，js延迟执行的时间。单位为ms，默认500，取值：0～1000。
    #[builder(into)]
    pub execute_mode: Option<i64>,
    /// 客户端末启用JS（末完成检测）统计周期。单位为秒，默认10，取值：5～3600。
    #[builder(into)]
    pub invalid_stat_time: Option<i64>,
    /// 客户端末启用JS（末完成检测）触发阈值。单位为次，默认300，取值：1～100000000。
    #[builder(into)]
    pub invalid_threshold: Option<i64>,
    /// Bot主动特征识别客户端行为校验结果。
    #[builder(into)]
    pub alg_detect_results: Option<Vec<AlgDetectResult>>,
}

/// Bot主动特征识别校验结果。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AlgDetectResult {
    /// 校验结果，取值有： invalid：不合法Cookie； cookie_empty：末携带Cookie或Cookie己过期； js_empty：客户端末启用JS（末完成检测）；
    /// low：会话速率和周期特征校验低风险； middle：会话速率和周期特征校验中风险； high：会话速率和周期特征校验高风险； timeout：检测超时时长；
    /// not_browser：不合法浏览器； is_bot：Bot客户端。
    #[builder(into)]
    pub result: Option<String>,
    /// 处罚动作，取值有： drop：拦截； monitor：观察； silence：静默； shortdelay：（短时间）等待后响应； longdelay：（长时间）等待后响应。
    #[builder(into)]
    pub action: Option<String>,
}

/// Bot主动特征识别规则。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AlgDetectRule {
    /// 规则id。
    #[builder(into)]
    pub rule_id: Option<i64>,
    /// 规则名。
    #[builder(into)]
    pub rule_name: Option<String>,
    /// 规则开关。
    #[builder(into)]
    pub switch: Option<String>,
    /// 自定义规则。
    #[builder(into)]
    pub alg_conditions: Option<Vec<AclCondition>>,
    /// Cookie校验和会话行为分析。
    #[builder(into)]
    pub alg_detect_session: Option<AlgDetectSession>,
    /// 客户端行为校验。
    #[builder(into)]
    pub alg_detect_js: Option<Vec<AlgDetectJS>>,
    /// 更新时间。仅出参使用。
    #[builder(into)]
    pub update_time: Option<String>,
}

/// Cookie校验与会话跟踪。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AlgDetectSession {
    /// 操作名称。
    #[builder(into)]
    pub name: Option<String>,
    /// 校验方式，默认update_detect，取值有： detect：仅校验； update_detect：更新Cookie并校验。
    #[builder(into)]
    pub detect_mode: Option<String>,
    /// 会话速率和周期特征校验开关，默认off，取值有： off：关闭； on：打开。
    #[builder(into)]
    pub session_analyze_switch: Option<String>,
    /// 校验结果为未携带Cookie或Cookie已过期的统计周期。单位为秒，默认10，取值：5～3600。
    #[builder(into)]
    pub invalid_stat_time: Option<i64>,
    /// 校验结果为未携带Cookie或Cookie已过期的触发阈值。单位为次，默认300，取值：1～100000000。
    #[builder(into)]
    pub invalid_threshold: Option<i64>,
    /// Cookie校验校验结果。
    #[builder(into)]
    pub alg_detect_results: Option<Vec<AlgDetectResult>>,
    /// 会话速率和周期特征校验结果。
    #[builder(into)]
    pub session_behaviors: Option<Vec<AlgDetectResult>>,
}

/// 策略模板绑定的域名信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct BindDomainInfo {
    /// 域名。
    pub domain: Option<String>,
    /// 域名所属的站点 ID。
    pub zone_id: Option<String>,
    /// 绑定状态，取值有: process：绑定中； online：绑定成功； fail：绑定失败。
    pub status: Option<String>,
}

/// `BindSecurityTemplateToEntityRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/100814>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct BindSecurityTemplateToEntityRequest {
    /// 需要绑定或解绑的域名所属站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 绑定至策略模板（或者从策略模板解绑）的域名列表。
    #[builder(into)]
    pub entities: Vec<String>,
    /// 绑定或解绑操作选项。 枚举值： bind： 绑定域名至策略模板。 unbind-keep-policy： 将域名从策略模板解绑，解绑时保留当前策略。 unbind-use-default：
    /// 将域名从策略模板解绑，并使用默认空白策略。
    #[builder(into)]
    pub operate: String,
    /// 指定绑定或解绑的策略模板 ID 或站点全局策略。 如需绑定至策略模板，或从策略模板解绑，请指定策略模板 ID； 如需绑定至站点全局策略，或从站点全局策略解绑，请使用
    /// @ZoneLevel@domain 参数值。 注意：解绑后，域名将使用独立策略，并单独计算规则配额，请确保解绑前套餐规则配额充足。
    #[builder(into)]
    pub template_id: String,
    /// 传入域名如果已经绑定了策略模板（含站点级防护策略），通过设置该参数表示是否替换该模板。 枚举值： true： 替换域名当前绑定的模板。 false： 不替换域名当前绑定的模板。
    /// 默认值：true 注意：当设置为 false 时，若传入域名已经绑定策略模板，API 将返回错误；站点级防护策略也为一种策略模板。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub over_write: Option<bool>,
}

/// 安全Bot配置
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct BotConfig {
    /// bot开关，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub switch: Option<String>,
    /// 通用详细基础规则。如果为null，默认使用历史配置。
    #[builder(into)]
    pub bot_managed_rule: Option<BotManagedRule>,
    /// 用户画像规则。如果为null，默认使用历史配置。
    #[builder(into)]
    pub bot_portrait_rule: Option<BotPortraitRule>,
    /// Bot智能分析。如果为null，默认使用历史配置。
    #[builder(into)]
    pub intelligence_rule: Option<IntelligenceRule>,
    /// Bot自定义规则。如果为null，默认使用历史配置。
    #[builder(into)]
    pub bot_user_rules: Option<Vec<BotUserRule>>,
    /// Bot主动特征识别规则。
    #[builder(into)]
    pub alg_detect_rule: Option<Vec<AlgDetectRule>>,
    /// Bot托管定制策略，入参可不填，仅出参使用。
    #[builder(into)]
    pub customizes: Option<Vec<BotUserRule>>,
}

/// Bot扩展处置方式，多处置动作组合。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct BotExtendAction {
    /// 处置动作，取值有： monitor：观察； alg：JavaScript挑战； captcha：托管挑战； random：随机，按照ExtendActions分配处置动作和比例；
    /// silence：静默； shortdelay：短时响应； longdelay：长时响应。
    #[builder(into)]
    pub action: Option<String>,
    /// 处置方式的触发概率，范围0-100。
    #[builder(into)]
    pub percent: Option<u64>,
}

/// Bot 规则，下列规则ID可参考接口 DescribeBotManagedRules返回的ID信息
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct BotManagedRule {
    /// 触发规则后的处置方式，取值有： drop：拦截； trans：放行； alg：Javascript挑战； monitor：观察。
    #[builder(into)]
    pub action: Option<String>,
    /// 本规则的ID。仅出参使用。
    #[builder(into)]
    pub rule_id: Option<i64>,
    /// 放行的规则ID。默认所有规则不配置放行。
    #[builder(into)]
    pub trans_managed_ids: Option<Vec<i64>>,
    /// JS挑战的规则ID。默认所有规则不配置JS挑战。
    #[builder(into)]
    pub alg_managed_ids: Option<Vec<i64>>,
    /// 数字验证码的规则ID。默认所有规则不配置数字验证码。
    #[builder(into)]
    pub cap_managed_ids: Option<Vec<i64>>,
    /// 观察的规则ID。默认所有规则不配置观察。
    #[builder(into)]
    pub mon_managed_ids: Option<Vec<i64>>,
    /// 拦截的规则ID。默认所有规则不配置拦截。
    #[builder(into)]
    pub drop_managed_ids: Option<Vec<i64>>,
}

/// bot 用户画像规则
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct BotPortraitRule {
    /// 本功能的开关，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub switch: Option<String>,
    /// 本规则的ID。仅出参使用。
    #[builder(into)]
    pub rule_id: Option<i64>,
    /// JS挑战的规则ID。默认所有规则不配置JS挑战。
    #[builder(into)]
    pub alg_managed_ids: Option<Vec<i64>>,
    /// 数字验证码的规则ID。默认所有规则不配置数字验证码。
    #[builder(into)]
    pub cap_managed_ids: Option<Vec<i64>>,
    /// 观察的规则ID。默认所有规则不配置观察。
    #[builder(into)]
    pub mon_managed_ids: Option<Vec<i64>>,
    /// 拦截的规则ID。默认所有规则不配置拦截。
    #[builder(into)]
    pub drop_managed_ids: Option<Vec<i64>>,
}

/// Bot自定义规则
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct BotUserRule {
    /// 规则名，只能以英文字符，数字，下划线组合，且不能以下划线开头。
    #[builder(into)]
    pub rule_name: Option<String>,
    /// 处置动作，取值有： drop：拦截； monitor：观察； trans：放行； redirect：重定向； page：指定页面； alg：JavaScript 挑战；
    /// captcha：托管挑战； random：随机处置； silence：静默； shortdelay：短时响应； longdelay：长时响应。
    #[builder(into)]
    pub action: Option<String>,
    /// 规则状态，取值有： on：生效； off：不生效。 默认 on 生效。
    #[builder(into)]
    pub rule_status: Option<String>,
    /// 规则详情。
    #[builder(into)]
    pub acl_conditions: Option<Vec<AclCondition>>,
    /// 规则权重，取值范围0-100。
    #[builder(into)]
    pub rule_priority: Option<i64>,
    /// 规则 Id。仅出参使用。
    #[builder(into)]
    pub rule_id: Option<i64>,
    /// 随机处置的处置方式及占比，非随机处置可不填暂不支持。
    #[builder(into)]
    pub extend_actions: Option<Vec<BotExtendAction>>,
    /// 过滤词，取值有： sip：客户端 ip。 默认为空字符串。
    #[builder(into)]
    pub freq_fields: Option<Vec<String>>,
    /// 更新时间。仅出参使用。
    #[builder(into)]
    pub update_time: Option<String>,
    /// 统计范围。取值有： source_to_eo：（响应）源站到 EdgeOne； client_to_eo：（请求）客户端到 EdgeOne。 默认为 source_to_eo。
    #[builder(into)]
    pub freq_scope: Option<Vec<String>>,
    /// 自定义返回页面的名称。Action 是 page 时必填，且不能为空。
    #[builder(into)]
    pub name: Option<String>,
    /// 自定义响应 Id。该 Id 可通过查询自定义错误页列表接口获取。默认值为default，使用系统默认页面。Action 是 page 时必填，且不能为空。
    #[builder(into)]
    pub custom_response_id: Option<String>,
    /// 自定义返回页面的响应码。Action 是 page 时必填，且不能为空，取值: 100~600，不支持 3xx 响应码。默认值：567。
    #[builder(into)]
    pub response_code: Option<i64>,
    /// 重定向时候的地址。Action 是 redirect 时必填，且不能为空。
    #[builder(into)]
    pub redirect_url: Option<String>,
}

/// 认证选项配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ClientAttester {
    /// 认证选项 ID。
    #[builder(into)]
    pub id: Option<String>,
    /// 认证选项名称。
    #[builder(into)]
    pub name: Option<String>,
    /// 认证规则类型。仅出参返回，取值有： PRESET: 系统预置规则，仅允许修改 AttesterDuration； CUSTOM: 用户自定义规则。
    pub r#type: Option<String>,
    /// 认证方法。取值有： TC-RCE: 使用风险识别 RCE 进行认证； TC-CAPTCHA: 使用天御验证码进行认证； TC-EO-CAPTCHA: 使用 EdgeOne 人机校验进行认证。
    #[builder(into)]
    pub attester_source: Option<String>,
    /// 认证有效时间。默认为 60s，支持的单位有： s：秒，取值范围 60～43200； m：分，取值范围 1～720； h：小时，取值范围 1～12。
    #[builder(into)]
    pub attester_duration: Option<String>,
    /// 是否开启认证结果使用限制。 枚举值： on： 开启 off： 关闭 默认值：off
    #[builder(into)]
    pub usage_limit: Option<String>,
    /// 认证结果最大使用次数。当 UsageLimit 为 on 时，此字段必填。 取值范围：\[1, 100000\]
    #[builder(into)]
    pub max_usage_count: Option<i64>,
    /// TC-RCE 认证的配置信息。 当 AttesterSource 参数值为 TC-RCE 时，此字段必填。
    #[builder(into)]
    pub tcrce_option: Option<TCRCEOption>,
    /// TC-CAPTCHA 认证的配置信息。 当 AttesterSource 参数值为 TC-CAPTCHA 时，此字段必填。
    #[builder(into)]
    pub tc_captcha_option: Option<TCCaptchaOption>,
    /// TC-EO-CAPTCHA 认证的配置信息。 当 AttesterSource 参数值为 TC-EO-CAPTCHA 时，此字段必填。
    #[builder(into)]
    pub tceo_captcha_option: Option<TCEOCaptchaOption>,
}

/// `CreateCustomGroupRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/141285>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateCustomGroupRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 自定义组名称。
    #[builder(into)]
    pub group_name: String,
    /// 自定义组类型。创建后不可修改，不同类型的自定义组支持的条目类型不同。 枚举值： TLSFingerprint： TLS 指纹组，支持 JA3、JA4 类型的条目 UA： UA 组，支持 UA
    /// 类型的条目 Referer： Referer 组，支持 Referer 类型的条目
    #[builder(into)]
    pub group_type: String,
    /// 自定义组条目列表。
    #[builder(into)]
    pub group_items: Vec<CustomGroupItem>,
}

/// `CreateCustomGroupResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/141285>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateCustomGroupResponse {
    /// 自定义组唯一标识 ID。
    pub group_id: Option<String>,
    /// 自定义组名称。
    pub group_name: Option<String>,
    /// 自定义组类型。 枚举值： TLSFingerprint： TLS 指纹组 UA： UA 组 Referer： Referer 组
    pub group_type: Option<String>,
    /// 自定义组条目列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub group_items: Vec<CustomGroupItem>,
}

/// `CreateSecurityClientAttesterRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/122112>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateSecurityClientAttesterRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 认证选项列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub client_attesters: Option<Vec<ClientAttester>>,
}

/// `CreateSecurityClientAttesterResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/122112>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateSecurityClientAttesterResponse {
    /// 认证选项 ID 列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub client_attester_ids: Vec<String>,
}

/// `CreateSecurityIPGroupRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/90651>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateSecurityIPGroupRequest {
    /// 站点 Id。
    #[builder(into)]
    pub zone_id: String,
    /// IP 组信息。
    #[builder(into)]
    pub ip_group: IPGroup,
}

/// `CreateSecurityIPGroupResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/90651>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateSecurityIPGroupResponse {
    /// IP 组 Id。
    pub group_id: Option<i64>,
}

/// `CreateSecurityJSInjectionRuleRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/122111>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateSecurityJSInjectionRuleRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// JavaScript 注入规则列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub js_injection_rules: Option<Vec<JSInjectionRule>>,
}

/// `CreateSecurityJSInjectionRuleResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/122111>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateSecurityJSInjectionRuleResponse {
    /// JavaScript 注入规则 ID 列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub js_injection_rule_ids: Vec<String>,
}

/// `CreateWebSecurityTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/121063>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateWebSecurityTemplateRequest {
    /// 站点 ID。该参数明确策略模板在访问权限上归属的站点。
    #[builder(into)]
    pub zone_id: String,
    /// 策略模板名称。由中文、英文、数字和下划线组成，不能以下划线开头，且长度不能超过 32 个字符。
    #[builder(into)]
    pub template_name: String,
    /// 安全策略模板配置内容，字段为空时生成默认配置。目前支持 Web 防护模块中的例外规则、自定义规则、速率限制规则和托管规则配置，通过表达式语法对安全策略进行配置。 Bot
    /// 管理规则配置暂不支持，正在开发中。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub security_policy: Option<SecurityPolicy>,
}

/// `CreateWebSecurityTemplateResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/121063>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateWebSecurityTemplateResponse {
    /// 策略模板 ID。
    pub template_id: Option<String>,
}

/// 安全自定义组用于集中管理一组可复用的安全匹配条目，例如可以将多个 JA3/JA4 TLS 指纹保存为一个 TLS
/// 指纹组，并在安全规则中直接引用该组，从而避免在多条规则中重复维护相同的指纹列表。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CustomGroup {
    /// 自定义组的唯一标识 ID。
    pub group_id: Option<String>,
    /// 自定义组名称。
    pub group_name: Option<String>,
    /// 自定义组类型。 枚举值： TLSFingerprint： TLS 指纹组 UA： UA 组 Referer： Referer 组
    pub group_type: Option<String>,
    /// 自定义组条目列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub group_items: Vec<CustomGroupItem>,
    /// 自定义组条目总数量。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub group_item_total_count: i64,
    /// 自定义组被引用的次数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub ref_count: i64,
}

/// 自定义组条目。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CustomGroupItem {
    /// 条目内容。
    #[builder(into)]
    pub content: Option<String>,
    /// 条目类型。 枚举值： JA3： JA3 指纹，仅当所属组 GroupType 为 TLSFingerprint 时可用 JA4： JA4 指纹，仅当所属组 GroupType 为
    /// TLSFingerprint 时可用 UA： UA 值，仅当所属组 GroupType 为 UA 时可用 Referer： Referer 值，仅当所属组 GroupType 为
    /// Referer 时可用
    #[builder(into)]
    pub item_type: Option<String>,
}

/// 引用自定义组的安全模块
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CustomGroupReference {
    /// 站点 ID。
    pub zone_id: Option<String>,
    /// 实体类型。 枚举值： WebSec.ZonePolicy： 站点级防护策略 WebSec.HostPolicy： 域名级防护策略 WebSec.Template： 策略模板
    /// WebSec.APIResource： API 资源 WebSec.JSInjectionRule： 注入规则 DDoS.L4Proxy： 四层代理 DDoS 防护
    /// DDoS.L3Transit： 三层代播 DDoS 防护
    pub entity_type: Option<String>,
    /// 实体标识，根据 EntityType 不同代表不同的含义： WebSec.ZonePolicy：站点 ID WebSec.HostPolicy：域名 WebSec.Template：模板 ID
    /// WebSec.APIResource：API 资源 ID WebSec.JSInjectionRule：JavaScript 注入规则 ID DDoS.L4Proxy：实例 ID
    /// DDoS.L3Transit：实例 ID
    pub entity_id: Option<String>,
    /// 实体标识，根据 EntityType 不同代表不同的含义： WebSec.ZonePolicy：空 WebSec.HostPolicy：空 WebSec.Template：模板名称
    /// WebSec.APIResource：API 资源名称 WebSec.JSInjectionRule：JavaScript 注入规则名称 DDoS.L4Proxy：空
    /// DDoS.L3Transit：空
    pub entity_name: Option<String>,
    /// 子实体类型。 枚举值： WebSec.ExceptionRule： 防护例外规则 WebSec.BasicAccessRule： 基础访问管控 WebSec.PreciseMatchRule：
    /// 精确匹配规则 WebSec.RateLimitRule： 精准速率限制 WebSec.BotCustomRule： 高级 Bot 管理 – 自定义规则
    /// DDoS.L4Proxy.IpAccessControl： 四层代理 DDoS 防护 – IP 黑白名单 DDoS.L3Transit.IpAccessControl： 三层代播 DDoS
    /// 防护 – IP 黑白名单
    pub sub_entity_type: Option<String>,
    /// 子实体标识，根据 SubEntityType 不同代表不同的含义： WebSec.ExceptionRule：规则 ID WebSec.BasicAccessRule：规则 ID
    /// WebSec.PreciseMatchRule：规则 ID WebSec.RateLimitRule：规则 ID WebSec.BotCustomRule：规则 ID
    /// DDoS.L4Proxy.IpAccessControl：空 DDoS.L3Transit.IpAccessControl：空 EntityType 与 SubEntityType
    /// 为对应关系，不同的 EntityType 支持不同的 SubEntityType。 WebSec.ZonePolicy，WebSec.HostPolicy 和 WebSec.Template
    /// 支持如下 SubEntityType： WebSec.ExceptionRule WebSec.BasicAccessRule WebSec.PreciseMatchRule
    /// WebSec.RateLimitRule WebSec.BotCustomRule DDoS.L4Proxy 支持如下 SubEntityType：
    /// DDoS.L4Proxy.IpAccessControl DDoS.L3Transit 支持如下 SubEntityType： DDoS.L3Transit.IpAccessControl
    pub sub_entity_id: Option<String>,
    /// 子实体名称，根据 SubEntityType 不同代表不同的含义： WebSec.ExceptionRule：规则名称 WebSec.BasicAccessRule：规则名称
    /// WebSec.PreciseMatchRule：规则名称 WebSec.RateLimitRule：规则名称 WebSec.BotCustomRule：规则名称
    /// DDoS.L4Proxy.IpAccessControl：空 DDoS.L3Transit.IpAccessControl：空
    pub sub_entity_name: Option<String>,
}

/// 独立 DDoS 防护配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DDoSProtection {
    /// 指定独立 DDoS 的防护范围。取值为： protect_all_domains：独立 DDoS 防护对站点内全部域名生效，新接入域名自动开启独立 DDoS 防护，入参为
    /// protect_all_domains 时，入参 DomainDDoSProtections 不作处理； protect_specified_domains：仅对指定域名生效，具体范围可通过
    /// DomainDDoSProtection 参数指定。
    #[builder(into)]
    pub protection_option: Option<String>,
    /// 域名的独立 DDoS 防护配置。在入参场景中： 当 ProtectionOption 保持为 protect_specified_domains 时：未填写的域名维持原有独立 DDoS
    /// 防护配置不变，显式指定的域名​按传入参数更新； 当 ProtectionOption 由 protect_all_domains 切换为 protect_specified_domains
    /// 时：若 DomainDDoSProtections 传空，停用站点下全部域名的独立 DDoS 防护；若 DomainDDoSProtections 不为空，参数中指定的域名停用或保持独立
    /// DDoS 防护，其余未列出的域名统一停用独立 DDoS 防护。
    #[builder(into)]
    #[serde(rename = "DomainDDoSProtections")]
    pub domain_ddos_protections: Option<Vec<DomainDDoSProtection>>,
    /// 共享 CNAME 的独立 DDoS 防护配置。仅作为出参使用。
    #[builder(into)]
    #[serde(rename = "SharedCNAMEDDoSProtections")]
    pub shared_cname_ddos_protections: Option<Vec<DomainDDoSProtection>>,
}

/// `DeleteCustomGroupRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/141284>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteCustomGroupRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 自定义组唯一标识 ID。
    #[builder(into)]
    pub group_id: String,
}

/// `DeleteSecurityClientAttesterRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/122110>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteSecurityClientAttesterRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 客户端认证选项 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub client_attester_ids: Option<Vec<String>>,
}

/// `DeleteSecurityIPGroupRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/90650>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteSecurityIPGroupRequest {
    /// 站点 Id。
    #[builder(into)]
    pub zone_id: String,
    /// IP 组 Id。
    #[builder(into)]
    pub group_id: i64,
}

/// `DeleteSecurityJSInjectionRuleRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/122109>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteSecurityJSInjectionRuleRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// JavaScript 注入规则 ID 列表。
    #[builder(into)]
    pub js_injection_rule_ids: Vec<String>,
}

/// `DeleteWebSecurityTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/121064>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteWebSecurityTemplateRequest {
    /// 站点 ID。需要传入目标策略模板在访问权限上归属的站点，可使用 DescribeWebSecurityTemplates 接口查询策略模板归属的站点。
    #[builder(into)]
    pub zone_id: String,
    /// 策略模板 ID。
    #[builder(into)]
    pub template_id: String,
}

/// `DescribeCustomGroupReferencesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/141282>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeCustomGroupReferencesRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 自定义组 ID。
    #[builder(into)]
    pub group_id: String,
    /// 分页偏移量。 默认值：0
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页查询引用自定义组的配置条数。 取值范围：\[1, 200\] 默认值：20
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeCustomGroupReferencesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/141282>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeCustomGroupReferencesResponse {
    /// 引用对应自定义组的配置信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub references: Vec<CustomGroupReference>,
    /// 查询结果总数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
}

/// `DescribeCustomGroupRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/141283>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeCustomGroupRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 自定义组唯一标识 ID。
    #[builder(into)]
    pub group_id: String,
    /// GroupItems 分页查询限制数目。 取值范围：\[1, 50000\] 默认值：500
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// GroupItems 分页查询偏移量。 默认值：0
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
}

/// `DescribeCustomGroupResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/141283>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeCustomGroupResponse {
    /// 自定义组唯一标识 ID。
    pub group_id: Option<String>,
    /// 自定义组名称。
    pub group_name: Option<String>,
    /// 自定义组类型。 枚举值： TLSFingerprint： TLS 指纹组 UA： UA 组 Referer： Referer 组
    pub group_type: Option<String>,
    /// 自定义组条目列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub group_items: Vec<CustomGroupItem>,
    /// 自定义组条目总数量。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub group_item_total_count: i64,
    /// 自定义组被引用的次数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub ref_count: i64,
}

/// `DescribeCustomGroupsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/141281>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeCustomGroupsRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 自定义组类型列表。不传则查询所有类型的列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub group_types: Option<Vec<String>>,
    /// 分页查询限制数目。 取值范围：\[1, 100\] 默认值：10
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 分页查询偏移量。 默认值：0
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
}

/// `DescribeCustomGroupsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/141281>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeCustomGroupsResponse {
    /// 满足类型列表条件的自定义组总数量。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub group_total_count: i64,
    /// 满足类型列表条件的自定义组列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub custom_groups: Vec<CustomGroup>,
}

/// `DescribeDDoSProtectionRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/121631>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDDoSProtectionRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
}

/// `DescribeDDoSProtectionResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/121631>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDDoSProtectionResponse {
    /// 独立 DDoS 防护配置。用于控制独立 DDoS 防护的生效范围。
    #[serde(rename = "DDoSProtection")]
    pub ddos_protection: Option<DDoSProtection>,
}

/// `DescribeIPGroupReferencesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/135282>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeIPGroupReferencesRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// IP 组 ID。
    #[builder(into)]
    pub group_id: i64,
    /// 分页偏移量。 默认值：0
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页查询引用 IP 组的配置条数。 取值范围：\[1, 200\] 默认值：20
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeIPGroupReferencesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/135282>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeIPGroupReferencesResponse {
    /// 引用对应 IP 组的配置信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub references: Vec<IPGroupReference>,
    /// 查询结果总数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
}

/// `DescribeSecurityClientAttesterRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/122108>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeSecurityClientAttesterRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 分页查询限制数目。默认值：20，最大值：100。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 分页查询偏移量。默认值：0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
}

/// `DescribeSecurityClientAttesterResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/122108>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeSecurityClientAttesterResponse {
    /// 认证选项总数量。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 认证选项列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub client_attesters: Vec<ClientAttester>,
}

/// `DescribeSecurityIPGroupContentRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/122107>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeSecurityIPGroupContentRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// IP 组 ID。
    #[builder(into)]
    pub group_id: i64,
    /// 分页查询限制数目。默认值：2000，最大值：100000。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 分页查询偏移量。默认值：0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
}

/// `DescribeSecurityIPGroupContentResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/122107>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeSecurityIPGroupContentResponse {
    /// IP 组中正在生效的 IP 或网段个数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub ip_total_count: i64,
    /// 满足查询条件的 IP 或网段列表。受 Limit 和 Offset 参数限制。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub ip_list: Vec<String>,
}

/// `DescribeSecurityIPGroupInfoRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/104305>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeSecurityIPGroupInfoRequest {
    /// 站点的 ID ，用于指定查询的站点范围。
    #[builder(into)]
    pub zone_id: String,
    /// 单次返回的最大条目数。默认值为 20 ，最大查询条目为 1000 。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 分页查询的起始条目偏移量。默认值为 0 。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
}

/// `DescribeSecurityIPGroupInfoResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/104305>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeSecurityIPGroupInfoResponse {
    /// 返回的满足条件的 IP 组数量。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// IP 组的详细配置信息。包含每个 IP 组的 ID 、名称和 IP /网段列表信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub ip_groups: Vec<IPGroup>,
}

/// `DescribeSecurityIPGroupRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/105866>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeSecurityIPGroupRequest {
    /// 站点 ID ，用于指定查询的站点范围。
    #[builder(into)]
    pub zone_id: String,
    /// 指定安全 IP 组 ID。 提供该参数时，仅查询指定 ID 的安全 IP 组配置； 不传递参数时，返回站点下所有安全 IP 组信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub group_ids: Option<Vec<i64>>,
}

/// `DescribeSecurityIPGroupResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/105866>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeSecurityIPGroupResponse {
    /// 安全 IP 组的详细配置信息。包含每个安全 IP 组的 ID 、名称、IP / 网段总数量、 IP / 网段列表信息和过期时间信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub ip_groups: Vec<IPGroup>,
}

/// `DescribeSecurityJSInjectionRuleRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/122106>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeSecurityJSInjectionRuleRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 分页查询限制数目。默认值：20，最大值：100。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 分页查询偏移量。默认值：0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
}

/// `DescribeSecurityJSInjectionRuleResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/122106>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeSecurityJSInjectionRuleResponse {
    /// JavaScript 注入规则总数量。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// JavaScript 注入规则列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub js_injection_rules: Vec<JSInjectionRule>,
}

/// `DescribeSecurityPolicyRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80677>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeSecurityPolicyRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 安全策略类型，可使用以下参数值进行查询： ZoneDefaultPolicy：用于指定查询站点级策略； Template：用于指定查询策略模板，需要同时指定 TemplateId 参数；
    /// Host：用于指定查询域名级策略（注意：当使用域名来指定域名服务策略时，仅支持已经应用了域名级策略的域名服务或者策略模板）。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub entity: Option<String>,
    /// 指定策略模板 ID。当 Entity 参数值为 Template 时，使用本参数指定策略模板的 ID 查询模板配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub template_id: Option<String>,
    /// 指定域名。当 Entity 参数值为 Host 时，使用本参数指定的域名级策略查询域名配置，例如：使用 www.example.com ，配置该域名的域名级策略。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub host: Option<String>,
}

/// `DescribeSecurityPolicyResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80677>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeSecurityPolicyResponse {
    /// 安全策略配置。
    pub security_policy: Option<SecurityPolicy>,
}

/// `DescribeSecurityTemplateBindingsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/100811>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeSecurityTemplateBindingsRequest {
    /// 要查询的站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 要查询的策略模板 ID。
    #[builder(into)]
    pub template_id: Vec<String>,
}

/// `DescribeSecurityTemplateBindingsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/100811>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeSecurityTemplateBindingsResponse {
    /// 指定策略模板的绑定关系列表。 当某个站点中的域名包含在指定策略模板的绑定关系中时，绑定关系列表 `TemplateScope` 中会包含该站点的
    /// `ZoneId`，和该站点下的和该策略模板有关的域名绑定关系。 注意：当没有任何域名正在绑定或已经绑定到指定策略模板时，绑定关系为空。即：返回结构体中，`TemplateScope`
    /// 数组长度为 0。 绑定关系中，同一域名可能在 `EntityStatus` 列表中重复出现，并标记为不同 `Status` 。例如，正在被绑定到其他策略模板的域名，会同时标记为
    /// `online` 和 `pending` 。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub security_template: Vec<SecurityTemplateBinding>,
}

/// `DescribeWebSecurityTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/121062>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeWebSecurityTemplateRequest {
    /// 站点 ID。需要传入目标策略模板在访问权限上归属的站点，可使用 DescribeWebSecurityTemplates 接口查询策略模板归属的站点。
    #[builder(into)]
    pub zone_id: String,
    /// 策略模板 ID。
    #[builder(into)]
    pub template_id: String,
}

/// `DescribeWebSecurityTemplateResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/121062>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeWebSecurityTemplateResponse {
    /// 安全策略模板配置内容，Bot 配置暂不支持，正在开发中。
    pub security_policy: Option<SecurityPolicy>,
}

/// `DescribeWebSecurityTemplatesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/121061>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeWebSecurityTemplatesRequest {
    /// 站点 ID 列表。单次查询最多传入 100 个站点。
    #[builder(into)]
    pub zone_ids: Vec<String>,
}

/// `DescribeWebSecurityTemplatesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/121061>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeWebSecurityTemplatesResponse {
    /// 策略模板总数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 策略模板列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub security_policy_templates: Vec<SecurityPolicyTemplateInfo>,
}

/// 检测长度限制配置条件。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DetectLengthLimitCondition {
    /// 匹配条件的参数名称，取值有： body_depth：请求正文包部分的检测深度。
    #[builder(into)]
    pub name: Option<String>,
    /// 匹配条件的参数值，取值与 Name 成对使用。 当 Name 值为 body_depth 时， Values 只支持传入单个值，取值有： 10KB； 64KB； 128KB。
    #[builder(into)]
    pub values: Option<Vec<String>>,
}

/// 检测长度限制
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DetectLengthLimitConfig {
    /// 检测长度限制的规则列表。
    #[builder(into)]
    pub detect_length_limit_rules: Option<Vec<DetectLengthLimitRule>>,
}

/// 检测长度限制规则详情
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DetectLengthLimitRule {
    /// 规则Id。仅出参使用。
    #[builder(into)]
    pub rule_id: Option<u64>,
    /// 规则名称。仅出参使用。
    #[builder(into)]
    pub rule_name: Option<String>,
    /// 规则描述，仅出参使用。
    #[builder(into)]
    pub description: Option<String>,
    /// 规则配置条件。仅出参使用。
    #[builder(into)]
    pub conditions: Option<Vec<DetectLengthLimitCondition>>,
    /// 处置方式，取值有： skip：当请求正文数据超过 Conditions 出参中 body_depth 设置的检测深度时，跳过所有请求正文内容的检测； scan：仅检测 Conditions
    /// 出参中 body_depth 设置的检测深度，对超出部分的请求正文内容直接截断处理，超出部分的请求正文不会经过安全检测。 仅出参使用。
    #[builder(into)]
    pub action: Option<String>,
}

/// 域名的独立 DDoS 防护信息。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DomainDDoSProtection {
    /// 域名。
    #[builder(into)]
    pub domain: Option<String>,
    /// 域名的独立 DDoS 开关，取值为： on：已开启； off：已关闭。
    #[builder(into)]
    pub switch: Option<String>,
}

/// 拦截页面的总体配置，用于配置各个模块的拦截后行为。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DropPageConfig {
    /// 配置开关，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub switch: Option<String>,
    /// Waf(托管规则)模块的拦截页面配置。如果为null，默认使用历史配置。
    #[builder(into)]
    pub waf_drop_page_detail: Option<DropPageDetail>,
    /// 自定义页面的拦截页面配置。如果为null，默认使用历史配置。
    #[builder(into)]
    pub acl_drop_page_detail: Option<DropPageDetail>,
}

/// 拦截页面的配置信息
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DropPageDetail {
    /// 拦截页面的 HTTP 状态码。状态码取值：100～600，不支持 3xx 状态码。托管规则拦截页面默认：566，安全防护（除托管规则外）拦截页面默认：567.
    #[builder(into)]
    pub status_code: Option<i64>,
    /// 页面文件名或 url。
    #[builder(into)]
    pub name: Option<String>,
    /// 页面的类型，取值有： page：指定页面。
    pub r#type: Option<String>,
    /// 自定义响应 Id。该 Id 可通过查询自定义错误页列表接口获取。默认值为default，使用系统默认页面。Type 类型是 page 时必填，且不能为空。
    #[builder(into)]
    pub custom_response_id: Option<String>,
}

/// 安全实例状态。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct EntityStatus {
    /// 实例名，现在只有子域名。
    pub entity: Option<String>,
    /// 实例配置下发状态，取值有： online：配置已生效； fail：配置失败； process：配置下发中。
    pub status: Option<String>,
    /// 实例配置下发信息提示。
    pub message: Option<String>,
}

/// 例外规则，用于配置需要跳过特定场景的规则
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ExceptConfig {
    /// 配置开关，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub switch: Option<String>,
    /// 例外规则详情。如果为null，默认使用历史配置。
    #[builder(into)]
    pub except_user_rules: Option<Vec<ExceptUserRule>>,
}

/// 例外规则的配置，包含生效的条件，生效的范围。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ExceptUserRule {
    /// 规则名称，不可使用中文。
    #[builder(into)]
    pub rule_name: Option<String>,
    /// 规则的处置方式，当前仅支持skip：跳过全部托管规则。
    #[builder(into)]
    pub action: Option<String>,
    /// 规则生效状态，取值有： on：生效； off：失效。
    #[builder(into)]
    pub rule_status: Option<String>,
    /// 规则ID。仅出参使用。默认由底层生成。
    #[builder(into)]
    pub rule_id: Option<i64>,
    /// 更新时间，如果为null，默认由底层按当前时间生成。
    #[builder(into)]
    pub update_time: Option<String>,
    /// 匹配条件。
    #[builder(into)]
    pub except_user_rule_conditions: Option<Vec<ExceptUserRuleCondition>>,
    /// 规则生效的范围。
    #[builder(into)]
    pub except_user_rule_scope: Option<ExceptUserRuleScope>,
    /// 优先级，取值范围0-100。如果为null，默认由底层设置为0。
    #[builder(into)]
    pub rule_priority: Option<i64>,
}

/// 例外规则生效的具体条件。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ExceptUserRuleCondition {
    /// 匹配项，取值有： host：请求域名； sip：客户端IP； ua：User-Agent； cookie：会话 Cookie； cgi：CGI 脚本； xff：XFF 扩展头部； url：请求
    /// URL； accept：请求内容类型； method：请求方式； header：请求头部； sip_proto：网络层协议。
    #[builder(into)]
    pub match_from: Option<String>,
    /// 匹配项的参数。仅当 MatchFrom 为 header 时，可以使用本参数，值可填入 header 的 key 作为参数。
    #[builder(into)]
    pub match_param: Option<String>,
    /// 匹配操作符，取值有： equal：字符串等于； not_equal：数值不等于； include：字符包含； not_include：字符不包含； match：ip匹配；
    /// not_match：ip不匹配； include_area：地域包含； is_empty：存在字段但值为空； not_exists：不存在关键字段； regexp：正则匹配；
    /// len_gt：数值大于； len_lt：数值小于； len_eq：数值等于； match_prefix：前缀匹配； match_suffix：后缀匹配； wildcard：通配符。
    #[builder(into)]
    pub operator: Option<String>,
    /// 匹配值。
    #[builder(into)]
    pub match_content: Option<String>,
}

/// 例外规则的生效范围。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ExceptUserRuleScope {
    /// 例外规则类型。其中complete模式代表全量数据进行例外，partial模式代表可选择指定模块指定字段进行例外，该字段取值有： complete：完全跳过模式；
    /// partial：部分跳过模式。
    pub r#type: Option<String>,
    /// 生效的模块，该字段取值有： waf：托管规则； rate：速率限制； acl：自定义规则； cc：cc攻击防护； bot：Bot防护。
    #[builder(into)]
    pub modules: Option<Vec<String>>,
    /// 跳过部分规则ID的例外规则详情。如果为null，默认使用历史配置。
    #[builder(into)]
    pub partial_modules: Option<Vec<PartialModule>>,
    /// 跳过具体字段不去扫描的例外规则详情。如果为null，默认使用历史配置。
    #[builder(into)]
    pub skip_conditions: Option<Vec<SkipCondition>>,
}

/// 慢速攻击的首段包配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct FirstPartConfig {
    /// 开关，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub switch: Option<String>,
    /// 首段包的统计时长，单位是秒，即期望首段包的统计时长是多少，默认5秒。
    #[builder(into)]
    pub stat_time: Option<u64>,
}

/// 存储定时过期时间和对应 IP。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct IPExpireInfo {
    /// 定时过期时间，遵循 ISO 8601 标准的日期和时间格式。例如 "2022-01-01T00:00:00+08:00"。
    #[builder(into)]
    pub expire_time: Option<String>,
    /// IP 列表。仅支持 IP 及 IP 网段。
    #[builder(into)]
    pub ip_list: Option<Vec<String>>,
}

/// IP 网段组
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct IPGroup {
    /// IP 组 Id，创建时填 0 即可。
    #[builder(into)]
    pub group_id: Option<i64>,
    /// IP 组名称。
    #[builder(into)]
    pub name: Option<String>,
    /// IP 组内容，仅支持 IP 及 IP 网段。
    #[builder(into)]
    pub content: Option<Vec<String>>,
    /// IP 组中正在生效的 IP 或网段个数。作为出参时有效，作为入参时无需填写该字段。
    #[builder(into)]
    pub ip_total_count: Option<i64>,
    /// IP 定时过期信息。 作为入参，用于为指定的 IP 地址或网段配置定时过期时间。 作为出参，包含以下两类信息： 当前未到期的定时过期信息：尚未触发的过期配置。
    /// 一周内已到期的定时过期信息：已触发的过期配置。
    #[builder(into)]
    pub ip_expire_info: Option<Vec<IPExpireInfo>>,
    /// IP 组被引用的数量。
    #[builder(into)]
    pub ref_count: Option<i64>,
}

/// 引用 IP 组的安全模块
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct IPGroupReference {
    /// 站点 ID。
    pub zone_id: Option<String>,
    /// 实体类型。 枚举值： WebSec.ZonePolicy： 站点级防护策略 WebSec.HostPolicy： 域名级防护策略 WebSec.Template： 策略模板
    /// DDoS.L4Proxy： 四层代理 DDoS 防护 DDoS.L3Transit： 三层代播 DDoS 防护
    pub entity_type: Option<String>,
    /// 实体标识，根据 EntityType 不同代表不同的含义： WebSec.ZonePolicy：站点 ID； WebSec.HostPolicy：域名； WebSec.Template：模板
    /// ID； DDoS.L4Proxy：实例 ID； DDoS.L3Transit：实例 ID。
    pub entity_id: Option<String>,
    /// 实体标识，根据 EntityType 不同代表不同的含义： WebSec.ZonePolicy：空； WebSec.HostPolicy：空； WebSec.Template：模板名称；
    /// DDoS.L4Proxy：空； DDoS.L3Transit：空。
    pub entity_name: Option<String>,
    /// 子实体类型。 枚举值： WebSec.ExceptionRule： 防护例外规则 WebSec.BasicAccessRule： 基础访问管控 WebSec.PreciseMatchRule：
    /// 精确匹配规则 WebSec.RateLimitRule： 精准速率限制 WebSec.BotCustomRule： 高级 Bot 管理 – 自定义规则
    /// DDoS.L4Proxy.IpAccessControl： 四层代理 DDoS 防护 – IP 黑白名单 DDoS.L3Transit.IpAccessControl： 三层代播 DDoS
    /// 防护 – IP 黑白名单
    pub sub_entity_type: Option<String>,
    /// 子实体标识，根据 SubEntityType 不同代表不同的含义： WebSec.ExceptionRule：规则 ID； WebSec.BasicAccessRule：规则 ID；
    /// WebSec.PreciseMatchRule：规则 ID； WebSec.RateLimitRule：规则 ID； WebSec.BotCustomRule：规则 ID；
    /// DDoS.L4Proxy.IpAccessControl：空； DDoS.L3Transit.IpAccessControl：空。 EntityType 与 SubEntityType
    /// 为对应关系，不同的 EntityType 支持不同的 SubEntityType。 WebSec.ZonePolicy，WebSec.HostPolicy 和 WebSec.Template
    /// 支持如下 SubEntityType： WebSec.ExceptionRule； WebSec.BasicAccessRule； WebSec.PreciseMatchRule；
    /// WebSec.RateLimitRule； WebSec.BotCustomRule。 DDoS.L4Proxy 支持如下 SubEntityType：
    /// DDoS.L4Proxy.IpAccessControl； DDoS.L3Transit 支持如下 SubEntityType： DDoS.L3Transit.IpAccessControl。
    pub sub_entity_id: Option<String>,
    /// 子实体名称，根据 SubEntityType 不同代表不同的含义： WebSec.ExceptionRule：规则名称； WebSec.BasicAccessRule：规则名称；
    /// WebSec.PreciseMatchRule：规则名称； WebSec.RateLimitRule：规则名称； WebSec.BotCustomRule：规则名称；
    /// DDoS.L4Proxy.IpAccessControl：规则名称，block 表示黑名单，allow 表示白名单；
    /// DDoS.L3Transit.IpAccessControl：规则名称，block 表示黑名单，allow 表示白名单。
    pub sub_entity_name: Option<String>,
}

/// 智能分析规则
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct IntelligenceRule {
    /// 开关，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub switch: Option<String>,
    /// 规则详情。
    #[builder(into)]
    pub intelligence_rule_items: Option<Vec<IntelligenceRuleItem>>,
}

/// Bot智能分析规则详情
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct IntelligenceRuleItem {
    /// 智能分析标签，取值有： evil_bot：恶意bot； suspect_bot：疑似bot； good_bot：良好bot； normal：正常请求。
    #[builder(into)]
    pub label: Option<String>,
    /// 触发智能分析标签对应的处置方式，取值有： drop：拦截； trans：放行； alg：Javascript挑战； captcha：数字验证码； monitor：观察。
    #[builder(into)]
    pub action: Option<String>,
}

/// IP黑白名单及IP区域控制配置
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct IpTableConfig {
    /// 开关，取值有： on：开启； off：关闭；
    #[builder(into)]
    pub switch: Option<String>,
    /// 基础管控规则。如果为null，默认使用历史配置。
    #[builder(into)]
    pub ip_table_rules: Option<Vec<IpTableRule>>,
}

/// 自定义规则-基础访问管控配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct IpTableRule {
    /// 动作，取值有： drop：拦截； trans：放行； monitor：观察。
    #[builder(into)]
    pub action: Option<String>,
    /// 根据类型匹配，取值有： ip：客户端 IP 进行匹配； area：客户端 IP 所属地区匹配； asn：客户端所属的自治系统进行匹配； referer：请求头 Referer 进行匹配；
    /// ua：请求头 User-Agent 进行匹配； url：请求 URL 进行匹配。
    #[builder(into)]
    pub match_from: Option<String>,
    /// 规则的匹配方式。取值有： match：匹配，适用于 MatchFrom 为 ip； not_match：不匹配，适用于 MatchFrom 为 ip；
    /// include_area：地域包含，适用于 MatchFrom 为 area； not_include_area：地域不包含，适用于 MatchFrom 为 area；
    /// asn_match：ASN 包含，适用于 MatchFrom 为 asn； asn_not_match：ASN 不包含，适用于 MatchFrom 为 asn； equal：等于，适用于
    /// MatchFrom 为 ua , referer； not_equal：不等于，适用于 MatchFrom 为 ua , referer； include：通配符匹配，适用于
    /// MatchFrom 为 ua , referer , url； not_include：通配符不匹配，适用于 MatchFrom 为 ua , referer；
    /// is_emty：配置内容为空，适用于 MatchFrom 为 ua , referer； not_exists：配置内容不存在，适用于 MatchFrom 为 ua , referer。
    #[builder(into)]
    pub operator: Option<String>,
    /// 规则id。仅出参使用。
    #[builder(into)]
    pub rule_id: Option<i64>,
    /// 更新时间。仅出参使用。
    #[builder(into)]
    pub update_time: Option<String>,
    /// 规则启用状态。取值有： on：启用； off：未启用。 当入参缺省时，按 on 取值。
    #[builder(into)]
    pub status: Option<String>,
    /// 规则名。
    #[builder(into)]
    pub rule_name: Option<String>,
    /// 匹配内容。支持多值输入。 当输入多个匹配值时，请使用英文逗号分隔； 当 MatchFrom 为 ua 时，不支持多值输入； 当 Operator 为 is_empty 或 not_exists
    /// 时，本字段入参值无效。
    #[builder(into)]
    pub match_content: Option<String>,
}

/// JavaScript 注入规则。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct JSInjectionRule {
    /// 规则 ID。
    #[builder(into)]
    pub rule_id: Option<String>,
    /// 规则名称。
    #[builder(into)]
    pub name: Option<String>,
    /// 规则优先级，数值越小越优先执行，范围是 0 ~ 100，默认为 0。
    #[builder(into)]
    pub priority: Option<i64>,
    /// 匹配条件内容。需符合表达式语法，详细规范参见产品文档。
    #[builder(into)]
    pub condition: Option<String>,
    /// JavaScript 注入选项。默认值为 run-attestations，取值有： no-injection: 不注入 JavaScript; inject-sdk-only:
    /// 注入当前支持的所有认证方式的 SDK，当前支持：TC-RCE 和 TC-CAPTCHA。注意：若需执行认证检测，请配置挑战规则。
    #[builder(into)]
    pub inject_js: Option<String>,
}

/// `ModifyCustomGroupRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/141280>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyCustomGroupRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 自定义组唯一标识 ID。
    #[builder(into)]
    pub group_id: String,
    /// 自定义组名称。该字段不填时则保留原值。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub group_name: Option<String>,
    /// 指定本次对 GroupItems 的更新方式。 枚举值： Replace： 使用 GroupItems 全量替换原有条目列表 Append： 追加 GroupItems 到组条目列表中
    /// Remove： 从原有条目列表中移除与 GroupItems 中 Content 和 ItemType 均相同的条目。若指定条目不存在，则忽略该条目 默认值：Replace
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub group_item_operation: Option<String>,
    /// 自定义组条目列表。该字段不填时则保留原值。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub group_items: Option<Vec<CustomGroupItem>>,
}

/// `ModifyDDoSProtectionRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/121630>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyDDoSProtectionRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 独立 DDoS 防护配置。
    #[builder(into)]
    #[serde(rename = "DDoSProtection")]
    pub ddos_protection: DDoSProtection,
}

/// `ModifySecurityClientAttesterRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/122105>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifySecurityClientAttesterRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 认证选项列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub client_attesters: Option<Vec<ClientAttester>>,
}

/// `ModifySecurityIPGroupRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/90649>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifySecurityIPGroupRequest {
    /// 站点 Id。
    #[builder(into)]
    pub zone_id: String,
    /// IP 组配置。
    #[builder(into)]
    pub ip_group: IPGroup,
    /// 操作类型，取值有： append: 向 IPGroup 中添加新的 IP 地址或设置定时过期时间； remove: 从 IPGroup 中删除指定的 IP 地址或其定时过期时间；
    /// update: 完全替换 IPGroup 中 Content 或 ExpireInfo 的内容，并且可以修改 IPGroup 的名称。 使用 append 操作时注意： 为 IP
    /// 或网段添加定时过期时间时，必须晚于当前时间。如果该 IP 或网段在组中不存在，必须同时在 Content 参数中添加该 IP 或网段。若该 IP 或网段已存在过期时间，则新时间将覆盖原有时间。
    /// 使用 remove 操作时注意： 删除 IP 或网段时，相关的未过期的定时过期时间也会被删除； 删除定时过期时间时，仅能删除当前未过期的时间。 使用 update 操作时注意： 替换
    /// Content 内容时，不在 Content 中的 IP 或网段的未过期时间会被删除； 替换 IPExpireInfo 内容时，IPExpireInfo 中的 IP 或网段必须在
    /// Content 中或在 IP 组中存在。
    #[builder(into)]
    pub mode: String,
}

/// `ModifySecurityJSInjectionRuleRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/122104>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifySecurityJSInjectionRuleRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// JavaScript 注入规则列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub js_injection_rules: Option<Vec<JSInjectionRule>>,
}

/// `ModifySecurityPolicyRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80669>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifySecurityPolicyRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 安全策略配置。 当 SecurityPolicy 参数中的 ExceptionRules 被设置时，SecurityConfig 参数中的 ExceptConfig 将被忽略； 当
    /// SecurityPolicy 参数中的 CustomRules 被设置时，SecurityConfig 参数中的 AclConfig、 IpTableConfig 将被忽略； 当
    /// SecurityPolicy 参数中的 HttpDDoSProtection 和 RateLimitingRules 被设置时，SecurityConfig 参数中的
    /// RateLimitConfig 将被忽略； 当 SecurityPolicy 参数中的 ManagedRule 被设置时，SecurityConfig 参数中的 WafConfig 将被忽略；
    /// 当 SecurityPolicy 参数中的 BotManagement 被设置时，SecurityConfig 参数中的 BotConfig 将被忽略；
    /// 对于例外规则、自定义规则、速率限制、托管规则以及 Bot 管理策略配置建议使用 SecurityPolicy 参数进行设置。
    #[builder(into)]
    pub security_config: SecurityConfig,
    /// 安全策略配置。对 Web 例外规则、防护自定义策略、速率规则、托管规则和 Bot 管理配置建议使用，支持表达式语法对安全策略进行配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub security_policy: Option<SecurityPolicy>,
    /// 安全策略类型，可使用以下参数值： ZoneDefaultPolicy：用于指定站点级策略； Template：用于指定策略模板，需要同时指定 TemplateId 参数；
    /// Host：用于指定域名级策略（注意：当使用域名来指定域名服务策略时，仅支持已经应用了域名级策略的域名服务或者策略模板）。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub entity: Option<String>,
    /// 指定域名。当 Entity 参数值为 Host 时，使用本参数指定的域名级策略，例如：使用 www.example.com ，配置该域名的域名级策略。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub host: Option<String>,
    /// 指定策略模板 ID。当 Entity 参数值为 Template 时，使用本参数指定策略模板的 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub template_id: Option<String>,
}

/// `ModifyWebSecurityTemplateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/121060>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyWebSecurityTemplateRequest {
    /// 站点 ID。需要传入目标策略模板在访问权限上归属的站点，可使用 DescribeWebSecurityTemplates 接口查询策略模板归属的站点。
    #[builder(into)]
    pub zone_id: String,
    /// 策略模板 ID。
    #[builder(into)]
    pub template_id: String,
    /// 修改后的策略模板名称。由中文、英文、数字和下划线组成，不能以下划线开头，且长度不能超过32个字符。字段为空时则不修改。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub template_name: Option<String>,
    /// 安全策略模板配置内容。值为空时不修改；没有传入的子模块结构不会被修改。目前支持 Web 防护模块中的例外规则、自定义规则、速率限制规则和托管规则配置，通过表达式语法对安全策略进行配置。 Bot
    /// 管理规则配置暂不支持，正在开发中。 特别说明：当入参某个子模块结构时，请确保携带所有需要保留的规则内容，未传入规则内容视为删除。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub security_policy: Option<SecurityPolicy>,
}

/// 例外规则的详细模块配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PartialModule {
    /// 模块名称，取值为： managed-rule：托管规则 Id； managed-group：托管规则组； waf：待废弃，托管规则。
    #[builder(into)]
    pub module: Option<String>,
    /// 模块下的需要例外的具体规则ID列表。
    #[builder(into)]
    pub include: Option<Vec<i64>>,
}

/// 速率限制规则
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RateLimitConfig {
    /// 开关，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub switch: Option<String>,
    /// 速率限制-用户规则列表。如果为null，默认使用历史配置。
    #[builder(into)]
    pub rate_limit_user_rules: Option<Vec<RateLimitUserRule>>,
    /// 速率限制模板功能。如果为null，默认使用历史配置。
    #[builder(into)]
    pub rate_limit_template: Option<RateLimitTemplate>,
    /// 智能客户端过滤。如果为null，默认使用历史配置。
    #[builder(into)]
    pub rate_limit_intelligence: Option<RateLimitIntelligence>,
    /// 速率限制-托管定制规则。如果为null，默认使用历史配置。
    #[builder(into)]
    pub rate_limit_customizes: Option<Vec<RateLimitUserRule>>,
}

/// 智能客户端过滤
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RateLimitIntelligence {
    /// 功能开关，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub switch: Option<String>,
    /// 执行动作，取值有： monitor：观察； alg：挑战。
    #[builder(into)]
    pub action: Option<String>,
    /// 规则id，仅出参使用。
    #[builder(into)]
    pub rule_id: Option<i64>,
}

/// 速率限制模板
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RateLimitTemplate {
    /// 模板等级名称，取值有： sup_loose：超级宽松； loose：宽松； emergency：紧急； normal：适中； strict：严格； close：关闭，仅精准速率限制生效。
    #[builder(into)]
    pub mode: Option<String>,
    /// 模板处置方式，取值有： alg：JavaScript挑战； monitor：观察。 不填写默认取alg。
    #[builder(into)]
    pub action: Option<String>,
    /// 模板值详情。仅出参返回。
    #[builder(into)]
    pub rate_limit_template_detail: Option<RateLimitTemplateDetail>,
}

/// 模板当前详细配置
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RateLimitTemplateDetail {
    /// 模板等级名称，取值有： sup_loose：超级宽松； loose：宽松； emergency：紧急； normal：适中； strict：严格； close：关闭，仅精准速率限制生效。
    #[builder(into)]
    pub mode: Option<String>,
    /// 唯一id。
    #[builder(into)]
    pub id: Option<i64>,
    /// 模板处置方式，取值有： alg：JavaScript挑战； monitor：观察。
    #[builder(into)]
    pub action: Option<String>,
    /// 惩罚时间，取值范围0-2天，单位秒。
    #[builder(into)]
    pub punish_time: Option<i64>,
    /// 统计阈值，单位是次，取值范围0-4294967294。
    #[builder(into)]
    pub threshold: Option<i64>,
    /// 统计周期，取值范围0-120秒。
    #[builder(into)]
    pub period: Option<i64>,
}

/// RateLimit规则
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RateLimitUserRule {
    /// 速率限制统计阈值，单位是次，取值范围0-4294967294。
    #[builder(into)]
    pub threshold: Option<i64>,
    /// 速率限制统计时间，取值范围 10/20/30/40/50/60 单位是秒。
    #[builder(into)]
    pub period: Option<i64>,
    /// 规则名，只能以英文字符，数字，下划线组合，且不能以下划线开头。
    #[builder(into)]
    pub rule_name: Option<String>,
    /// 处置动作，取值有： monitor：观察； drop：拦截； redirect：重定向； page：指定页面； alg：JavaScript 挑战。
    #[builder(into)]
    pub action: Option<String>,
    /// 惩罚时长，0-2天。
    #[builder(into)]
    pub punish_time: Option<i64>,
    /// 处罚时长单位，取值有： second：秒； minutes：分钟； hour：小时。
    #[builder(into)]
    pub punish_time_unit: Option<String>,
    /// 规则状态，取值有： on：生效； off：不生效。 默认 on 生效。
    #[builder(into)]
    pub rule_status: Option<String>,
    /// 规则详情。
    #[builder(into)]
    pub acl_conditions: Option<Vec<AclCondition>>,
    /// 规则权重，取值范围0-100。
    #[builder(into)]
    pub rule_priority: Option<i64>,
    /// 规则 Id。仅出参使用。
    #[builder(into)]
    pub rule_id: Option<i64>,
    /// 过滤词，取值有： sip：客户端 ip。 默认为空字符串。
    #[builder(into)]
    pub freq_fields: Option<Vec<String>>,
    /// 更新时间。仅出参使用。修改时默认为当前时间。
    #[builder(into)]
    pub update_time: Option<String>,
    /// 统计范围。取值有： source_to_eo：（响应）源站到 EdgeOne； client_to_eo：（请求）客户端到 EdgeOne。 默认为 source_to_eo。
    #[builder(into)]
    pub freq_scope: Option<Vec<String>>,
    /// 自定义返回页面的名称。Action 是 page 时必填，且不能为空。
    #[builder(into)]
    pub name: Option<String>,
    /// 自定义响应 Id。该 Id 可通过查询自定义错误页列表接口获取。默认值为default，使用系统默认页面。Action 是 page 时必填，且不能为空。
    #[builder(into)]
    pub custom_response_id: Option<String>,
    /// 自定义返回页面的响应码。Action 是 page 时必填，且不能为空，取值: 100~600，不支持 3xx 响应码。默认值：567。
    #[builder(into)]
    pub response_code: Option<i64>,
    /// 重定向时候的地址。Action 是 redirect 时必填，且不能为空。
    #[builder(into)]
    pub redirect_url: Option<String>,
}

/// Web安全配置
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SecurityConfig {
    /// 托管规则。如果入参为空或不填，默认使用历史配置。
    #[builder(into)]
    pub waf_config: Option<WafConfig>,
    /// 速率限制。如果入参为空或不填，默认使用历史配置。
    #[builder(into)]
    pub rate_limit_config: Option<RateLimitConfig>,
    /// 自定义规则。如果入参为空或不填，默认使用历史配置。
    #[builder(into)]
    pub acl_config: Option<AclConfig>,
    /// Bot配置。如果入参为空或不填，默认使用历史配置。
    #[builder(into)]
    pub bot_config: Option<BotConfig>,
    /// 七层防护总开关。如果入参为空或不填，默认使用历史配置。
    #[builder(into)]
    pub switch_config: Option<SwitchConfig>,
    /// 基础访问管控。如果入参为空或不填，默认使用历史配置。
    #[builder(into)]
    pub ip_table_config: Option<IpTableConfig>,
    /// 例外规则配置。如果入参为空或不填，默认使用历史配置。
    #[builder(into)]
    pub except_config: Option<ExceptConfig>,
    /// 自定义拦截页面配置。如果入参为空或不填，默认使用历史配置。
    #[builder(into)]
    pub drop_page_config: Option<DropPageConfig>,
    /// 模板配置。此处仅出参数使用。
    #[builder(into)]
    pub template_config: Option<TemplateConfig>,
    /// 慢速攻击配置。如果入参为空或不填，默认使用历史配置。
    #[builder(into)]
    pub slow_post_config: Option<SlowPostConfig>,
    /// 检测长度限制配置。仅出参使用。
    #[builder(into)]
    pub detect_length_limit_config: Option<DetectLengthLimitConfig>,
}

/// 策略模板信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SecurityPolicyTemplateInfo {
    /// 策略模板所属的站点 ID。
    pub zone_id: Option<String>,
    /// 策略模板 ID。
    pub template_id: Option<String>,
    /// 策略模板名称。
    pub template_name: Option<String>,
    /// 策略模板绑定的域名信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub bind_domains: Vec<BindDomainInfo>,
}

/// 安全策略模板的绑定关系。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SecurityTemplateBinding {
    /// 模板ID
    pub template_id: Option<String>,
    /// 模板绑定状态。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub template_scope: Vec<TemplateScope>,
}

/// 例外规则的跳过匹配条件，即在例外时根据本匹配条件，略过指定字段及内容。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SkipCondition {
    /// 例外跳过类型，取值为： header_fields：HTTP请求Header； cookie：HTTP请求Cookie； query_string：HTTP请求URL中的Query参数；
    /// uri：HTTP请求URI； body_raw：HTTP请求Body； body_json： JSON格式的HTTP Body。
    pub r#type: Option<String>,
    /// 选择跳过的字段，取值为： args：uri 下选择 query 参数: ?name1=jack&age=12； path：uri 下选择部分路径：/path/to/resource.jpg；
    /// full：uri 下选择完整路径：example.com/path/to/resource.jpg?name1=jack&age=12；
    /// upload_filename：分段文件名，即分段传输文件时； keys：所有的Key； values：匹配Key对应的值； key_value：匹配Key及匹配Value。
    #[builder(into)]
    pub selector: Option<String>,
    /// 匹配Key所使用的匹配方式，取值为： equal：精准匹配，等于； wildcard：通配符匹配，支持 通配。
    #[builder(into)]
    pub match_from_type: Option<String>,
    /// 匹配Key的值。
    #[builder(into)]
    pub match_from: Option<Vec<String>>,
    /// 匹配Content所使用的匹配方式，取值为： equal：精准匹配，等于； wildcard：通配符匹配，支持 通配。
    #[builder(into)]
    pub match_content_type: Option<String>,
    /// 匹配Value的值。
    #[builder(into)]
    pub match_content: Option<Vec<String>>,
}

/// 慢速攻击配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SlowPostConfig {
    /// 开关，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub switch: Option<String>,
    /// 首包配置。
    #[builder(into)]
    pub first_part_config: Option<FirstPartConfig>,
    /// 基础配置。
    #[builder(into)]
    pub slow_rate_config: Option<SlowRateConfig>,
    /// 慢速攻击的处置动作，取值有： monitor：观察； drop：拦截。
    #[builder(into)]
    pub action: Option<String>,
    /// 本规则的Id。
    #[builder(into)]
    pub rule_id: Option<u64>,
}

/// 慢速攻击的基础配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SlowRateConfig {
    /// 开关，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub switch: Option<String>,
    /// 统计的间隔，单位是秒，即在首段包传输结束后，将数据传输轴按照本参数切分，每个分片独立计算慢速攻击。
    #[builder(into)]
    pub interval: Option<u64>,
    /// 统计时应用的速率阈值，单位是bps，即如果本分片中的传输速率没达到本参数的值，则判定为慢速攻击，应用慢速攻击的处置方式。
    #[builder(into)]
    pub threshold: Option<u64>,
}

/// 功能总开关
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SwitchConfig {
    /// Web类型的安全总开关，取值有： on：开启； off：关闭。 不影响DDoS与Bot的开关。
    #[builder(into)]
    pub web_switch: Option<String>,
}

/// 验证码认证实例信息。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TCCaptchaOption {
    /// CaptchaAppId 信息。
    #[builder(into)]
    pub captcha_app_id: Option<String>,
    /// AppSecretKey 信息。敏感字段，受 [`SecretString`] 保护。
    #[serde(serialize_with = "tencent_cloud_common::serialize_option_secret")]
    #[builder(into)]
    pub app_secret_key: Option<SecretString>,
}

/// EdgeOne 人机校验认证实例信息。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TCEOCaptchaOption {
    /// 浏览器端 WebView 人机校验交互模式。 枚举值： Invisible： 无感验证 Adaptive： 自适应交互验证 默认值：Invisible
    #[builder(into)]
    pub captcha_mode: Option<String>,
    /// 移动端原生 App 人机校验交互模式。 枚举值： Invisible： 无感验证 Visible： 交互验证 默认值：Invisible
    #[builder(into)]
    pub mobile_captcha_mode: Option<String>,
}

/// RCE 认证选项实例信息。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TCRCEOption {
    /// Channel 信息。
    #[builder(into)]
    pub channel: Option<String>,
    /// RCE Channel 的开通地域，目前可选的取值范围： ap-beijing：华北地区（北京）； ap-jakarta：亚太东南（雅加达）； ap-singapore：亚太东南（新加坡）；
    /// eu-frankfurt：欧洲地区（法兰克福）； na-siliconvalley：美国西部（硅谷）。
    #[builder(into)]
    pub region: Option<String>,
}

/// 安全模板配置
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TemplateConfig {
    /// 模板ID。
    #[builder(into)]
    pub template_id: Option<String>,
    /// 模板名称。
    #[builder(into)]
    pub template_name: Option<String>,
}

/// 安全模板绑定域名状态
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TemplateScope {
    /// 站点ID。
    pub zone_id: Option<String>,
    /// 实例状态列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub entity_status: Vec<EntityStatus>,
}

/// Waf配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct WafConfig {
    /// WafConfig开关，取值有： on：开启； off：关闭。 开关仅与配置是否生效有关，即使为off（关闭），也可以正常修改配置的内容。
    #[builder(into)]
    pub switch: Option<String>,
    /// 上一次设置的防护级别，取值有： loose：宽松； normal：正常； strict：严格； stricter：超严格； custom：自定义。
    #[builder(into)]
    pub level: Option<String>,
    /// 全局WAF模式，取值有： block：阻断（全局阻断，但可对详细规则配置观察）； observe：观察（无论详细规则配置什么，都为观察）。
    #[builder(into)]
    pub mode: Option<String>,
    /// 托管规则详细配置。如果为null，默认使用历史配置。
    #[builder(into)]
    pub waf_rule: Option<WafRule>,
    /// AI规则引擎防护配置。如果为null，默认使用历史配置。
    #[builder(into)]
    pub ai_rule: Option<AiRule>,
}

/// Waf规则
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct WafRule {
    /// 托管规则开关，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub switch: Option<String>,
    /// 黑名单ID列表，将规则ID加入本参数列表中代表该ID关闭，即该规则ID不再生效。
    #[builder(into)]
    pub block_rule_i_ds: Option<Vec<i64>>,
    /// 观察模式ID列表，将规则ID加入本参数列表中代表该ID使用观察模式生效，即该规则ID进入观察模式。
    #[builder(into)]
    pub observe_rule_i_ds: Option<Vec<i64>>,
}
