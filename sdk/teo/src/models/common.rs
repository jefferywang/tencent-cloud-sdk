//! 跨接口分组共享的数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Serialize, Serializer};

pub(crate) fn serialize_secret<S: Serializer>(
    secret: &SecretString,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(secret.expose_secret())
}

pub(crate) fn serialize_option_secret<S: Serializer>(
    secret: &Option<SecretString>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    match secret {
        Some(value) => serializer.serialize_some(value.expose_secret()),
        None => serializer.serialize_none(),
    }
}

/// AI 爬虫检测的具体配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AICrawlerDetection {
    /// AI 爬虫检测是否开启。取值有： on：开启； off：关闭。
    #[builder(into)]
    pub enabled: Option<String>,
    /// AI 爬虫检测的执行动作，当 Enabled 为 on 时，此字段必填。SecurityAction 的 Name 取值仅支持： Deny：拦截； Monitor：观察； Allow：放行；
    /// Challenge：挑战，其中 ChallengeActionParameters 中的 ChallengeOption 仅支持 JSChallenge 和 ManagedChallenge。
    #[builder(into)]
    pub action: Option<SecurityAction>,
}

/// 中国大陆加速优化配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AccelerateMainlandParameters {
    /// 中国大陆加速优化配置开关，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub switch: Option<String>,
}

/// 访问 URL 重定向 配置参数。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AccessURLRedirectParameters {
    /// 状态码，取值为 301、302、303、307、308 之一。
    #[builder(into)]
    pub status_code: Option<i64>,
    /// 目标请求协议。 枚举值： http： 目标请求协议为 HTTP。 https： 目标请求协议为 HTTPS。 follow： 跟随请求。
    #[builder(into)]
    pub protocol: Option<String>,
    /// 目标 HostName。
    #[builder(into)]
    pub host_name: Option<HostName>,
    /// 目标路径。
    #[builder(into)]
    pub url_path: Option<URLPath>,
    /// 携带查询参数。
    #[builder(into)]
    pub query_string: Option<AccessURLRedirectQueryString>,
    /// 目标端口配置。 不填写此参数时，按 FollowProtocol 模式处理，即重定向地址中不显式指定端口，由目标协议使用默认端口，HTTP 使用 80，HTTPS 使用 443。
    #[builder(into)]
    pub port: Option<AccessURLRedirectPort>,
}

/// 访问 URL 重定向目标端口配置参数。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AccessURLRedirectPort {
    /// 目标端口配置 枚举值： FollowProtocol： 使用目标协议的默认端口。重定向地址中不显式指定端口，由目标协议使用默认端口，HTTP 使用 80，HTTPS 使用 443。
    /// FollowRequest： 跟随客户端请求的目标端口。请求地址显式携带端口时沿用该端口；未显式携带时，重定向地址中不携带端口。 Custom： 使用指定的自定义端口。
    #[builder(into)]
    pub action: Option<String>,
    /// 自定义目标端口。 取值范围：\[1, 65535\] 当 Action 为 Custom 时，此字段必填；当 Action 为 FollowProtocol 或 FollowRequest
    /// 时，此字段不生效。
    #[builder(into)]
    pub value: Option<i64>,
}

/// 访问 URL 重定向 配置参数。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AccessURLRedirectQueryString {
    /// 执行动作，取值有： full：全部保留； ignore：全部忽略。
    #[builder(into)]
    pub action: Option<String>,
}

/// 账号保护配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AccountProtectionSettings {
    /// 账号保护功能开关。 枚举值： on： 开启； off： 关闭。 默认值：off。
    #[builder(into)]
    pub enabled: Option<String>,
    /// 请求目的。用于标识请求所属的业务操作场景。 枚举值： ACCOUNT.CHANGE_PASSWORD：在已知原密码的情况下修改密码的请求；
    /// ACCOUNT.CHANGE_SECURITY_QUESTION：修改账号安全问题的请求；
    /// ACCOUNT.CHECK_EXISTENCE：校验账号是否已存在的请求，常见于登录或注册页面输入邮箱、手机号后的预校验； ACCOUNT.LOGIN：登录账号的请求；
    /// ACCOUNT.REGISTER：注册新账号的请求； ACCOUNT.RESET_PASSWORD：重置密码的请求，通常通过邮箱或短信验证身份后设置新密码；
    /// ACCOUNT.UPDATE：修改账号关联信息的请求，例如手机号、邮箱、支付卡号、收货地址等； ASSET.CHECK_GIFTCARD_BALANCE：通过卡号等信息查询礼品卡余额的请求；
    /// ASSET.CHECK_LOYALTY_POINTS：查询账号积分余额的请求； ASSET.REDEEM_CODE：使用兑换码兑换权益的请求；
    /// BROWSE.QUERY：站内搜索商品或服务的请求； PAYMENT.ADD_TO_CART：将商品加入购物车的请求；
    /// PAYMENT.GET_METHODS：获取账号已绑定支付方式列表的请求； PAYMENT.MAKE_PAYMENT：提交支付、结算或转账的请求。
    #[builder(into)]
    pub request_purpose: Option<String>,
    /// 用户标识在请求来源中的位置，其中 key 替换为实际的参数名称。 取值有： http.request.cookies\["key"\]：从 Cookie 中获取名称为 key 的 Cookie
    /// 值； http.request.headers\["key"\]：从请求头中获取名称为 key 的头部值； http.request.uri.args\["key"\]：从 URL
    /// 查询参数中获取名称为 key 的参数值。
    #[builder(into)]
    pub user_id_source: Option<String>,
    /// 用户风险等级配置。
    #[builder(into)]
    pub user_risk_profile: Option<UserRiskProfile>,
}

/// 自适应频控
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AdaptiveFrequencyControl {
    /// 自适应频控是否开启。取值有： on：开启； off：关闭。
    #[builder(into)]
    pub enabled: Option<String>,
    /// 自适应频控的规则 ID，仅作为出参返回。
    #[builder(into)]
    pub id: Option<String>,
    /// 自适应频控的限制等级，当 Enabled 为 on 时，此字段必填。取值有： Loose：宽松； Moderate：适中； Strict：严格。
    #[builder(into)]
    pub sensitivity: Option<String>,
    /// 自适应频控的处置方式，当 Enabled 为 on 时，此字段必填。SecurityAction 的 Name 取值支持： Monitor：观察； Deny：拦截；
    /// Challenge：挑战，其中ChallengeActionParameters.Name仅支持JSChallenge。
    #[builder(into)]
    pub action: Option<SecurityAction>,
}

/// IP 网段详情。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Addresses {
    /// IPv4 网段列表。
    #[serde(
        rename = "IPv4",
        default,
        deserialize_with = "tencent_cloud_common::null_to_default"
    )]
    pub ipv4: Vec<String>,
    /// IPv6 网段列表。
    #[serde(
        rename = "IPv6",
        default,
        deserialize_with = "tencent_cloud_common::null_to_default"
    )]
    pub ipv6: Vec<String>,
}

/// 描述键值对过滤器，用于条件过滤查询，支持模糊查询。例如过滤ID、名称、状态等。 若存在多个Filter时，Filter间的关系为逻辑与（AND）关系。
/// 若同一个Filter存在多个Values，同一Filter下Values间的关系为逻辑或（OR）关系。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AdvancedFilter {
    /// 需要过滤的字段。
    #[builder(into)]
    pub name: Option<String>,
    /// 字段的过滤值。
    #[builder(into)]
    pub values: Option<Vec<String>>,
    /// 是否启用模糊查询。
    #[builder(into)]
    pub fuzzy: Option<bool>,
}

/// 高级回源优化配置参数。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AdvancedOriginRoutingParameters {
    /// 回源优化方向，取值有：
    /// MainlandChinaAndGlobalAdaptive：自适应。域名需同时开启「智能加速」后生效，EdgeOne将根据客户端与源站的实际地理位置，自动匹配最优回源优化方向，无需手动指定。例如
    /// www.example.com 开启「高级回源优化」，但「智能加速」关闭或仅部分匹配条件开启时，「高级回源优化」将不生效。
    #[builder(into)]
    pub direction: Option<String>,
}

/// 安全执行动作为放行时的附加参数。 该参数用于指定在命中安全规则并执行放行动作时，系统所采取的附加处置动作。
/// 不同处置动作由不同且固定的参数组合进行配置，系统将根据所配置的参数组合判定实际生效的处置动作类型。
/// 在同一次放行执行过程中，仅允许配置并生效一种处置动作，多个处置动作对应的参数组合不可同时出现，否则视为非法配置。为空则采用默认放行处置动作。 AllowActionParameters
/// 支持以下附加处置动作： 默认：当 AllowActionParameters 为空，立即跳过当前安全模块剩余规则，继续匹配后续安全模块。
/// 延迟放行：对请求增加响应延迟，并继续匹配当前模块的剩余规则。对应参数 MinDelayTime、MaxDelayTime。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AllowActionParameters {
    /// 最小延迟响应时间，当配置为 0s 时，表示不延迟直接响应。支持的单位有： s：秒，取值范围 0～5。
    #[builder(into)]
    pub min_delay_time: Option<String>,
    /// 最大延迟响应时间，支持的单位有： s：秒，取值范围 5～10。
    #[builder(into)]
    pub max_delay_time: Option<String>,
}

/// Token 鉴权 配置参数。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AuthenticationParameters {
    /// 鉴权类型。取值有： TypeA：鉴权方式 A 类型，具体含义请参考 [鉴权方式 A](https://cloud.tencent.com/document/product/1552/109329)； TypeB：鉴权方式 B 类型，具体含义请参考 [鉴权方式 B](https://cloud.tencent.com/document/product/1552/109330)； TypeC：鉴权方式 C 类型，具体含义请参考 [鉴权方式 C](https://cloud.tencent.com/document/product/1552/109331)；
    /// TypeD：鉴权方式 D 类型，具体含义请参考 [鉴权方式 D](https://cloud.tencent.com/document/product/1552/109332)； TypeVOD：鉴权方式 V 类型，具体含义请参考 [鉴权方式 V](https://cloud.tencent.com/document/product/1552/109333)。
    #[builder(into)]
    pub auth_type: Option<String>,
    /// 主鉴权密钥，由 6～40 位大小写英文字母或数字组成，不能包含 " 和 $。
    /// 敏感字段，受 [`SecretString`] 保护。
    #[serde(serialize_with = "serialize_option_secret")]
    #[builder(into)]
    pub secret_key: Option<SecretString>,
    /// 鉴权 URL 的有效时长，单位为秒，取值：1～630720000。用于判断客户端访问请求是否过期： 若当前时间超过 “timestamp 有效时长” 时间，则为过期请求，直接返回 403。
    /// 若当前时间未超过 “timestamp 有效时长” 时间，则请求未过期，继续校验 md5 字符串。 注意：当 AuthType 为 TypeA、TypeB、TypeC、TypeD
    /// 之一时，此字段必填。
    #[builder(into)]
    pub timeout: Option<i64>,
    /// 备鉴权密钥，由 6～40 位大小写英文字母或数字组成，不能包含 " 和 $。
    /// 敏感字段，受 [`SecretString`] 保护。
    #[serde(serialize_with = "serialize_option_secret")]
    #[builder(into)]
    pub backup_secret_key: Option<SecretString>,
    /// 鉴权参数名称，节点将校验此参数名对应的值。由 1～100 位大小写字母、数字或下划线组成。 注意：当 AuthType 为 TypeA、TypeD 之一时，此字段必填。
    #[builder(into)]
    pub auth_param: Option<String>,
    /// 鉴权时间戳，和 AuthParam 字段的值不能相同。 注意：当 AuthType 为 TypeD 时，此字段必填。
    #[builder(into)]
    pub time_param: Option<String>,
    /// 鉴权时间格式，取值有： dec：十进制； hex：十六进制。 注意：当 AuthType 为 TypeD 时，此字段必填。默认为 hex。
    #[builder(into)]
    pub time_format: Option<String>,
}

impl AuthenticationParameters {
    /// 暴露主鉴权密钥明文。
    ///
    /// **注意**：调用后不要将返回值长期保存或克隆到非 zeroize 容器中。
    pub fn secret_key(&self) -> Option<&str> {
        self.secret_key.as_ref().map(ExposeSecret::expose_secret)
    }

    /// 暴露备鉴权密钥明文。
    ///
    /// **注意**：调用后不要将返回值长期保存或克隆到非 zeroize 容器中。
    pub fn backup_secret_key(&self) -> Option<&str> {
        self.backup_secret_key
            .as_ref()
            .map(ExposeSecret::expose_secret)
    }
}

/// 流量防盗刷（仅适用中国大陆地区）的具体配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct BandwidthAbuseDefense {
    /// 流量防盗刷（仅适用中国大陆地区）是否开启。取值有： on：开启； off：关闭。
    #[builder(into)]
    pub enabled: Option<String>,
    /// 流量防盗刷的规则 ID，仅作为出参返回。
    #[builder(into)]
    pub id: Option<String>,
    /// 流量防盗刷（仅适用中国大陆地区）的处置方式，当 Enabled 为 on 时，此字段必填。SecurityAction 的 Name 取值支持： Monitor：观察； Deny：拦截；
    /// Challenge：挑战，其中ChallengeActionParameters.Name仅支持JSChallenge。
    #[builder(into)]
    pub action: Option<SecurityAction>,
}

/// Bot 管理的基础配置，对策略关联的所有域名生效。可以通过 CustomRules 进行精细化定制。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct BasicBotSettings {
    /// 客户端 IP 的来源 IDC 配置，用于处置来自 IDC（数据中心） 的客户端 IP 的访问请求。此类来源请求不是由移动端或浏览器端直接访问。
    #[builder(into)]
    pub source_idc: Option<SourceIDC>,
    /// 搜索引擎爬虫配置，用于处置来自搜索引擎爬虫的请求。此类请求的 IP、User-Agent 或 rDNS 结果匹配已知搜索引擎爬虫。
    #[builder(into)]
    pub search_engine_bots: Option<SearchEngineBots>,
    /// 商业或开源工具 UA 特征配置（原 UA 特征规则），用于处置来自已知商业工具或开源工具的访问请求。此类请求的 User-Agent 头部符合已知商业或开源工具特征。
    #[builder(into)]
    pub known_bot_categories: Option<KnownBotCategories>,
    /// IP 威胁情报库（原客户端画像分析）配置，用于处置近期访问行为具有特定风险特征的客户端 IP。
    #[builder(into)]
    pub ip_reputation: Option<IPReputation>,
    /// Bot 智能分析的具体配置。
    #[builder(into)]
    pub bot_intelligence: Option<BotIntelligence>,
}

/// Bot 智能分析的具体配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct BotIntelligence {
    /// Bot 智能分析的具体配置开关。取值有： on：开启； off：关闭。
    #[builder(into)]
    pub enabled: Option<String>,
    /// Bot 智能分析的规则 ID，仅作为出参返回。
    #[builder(into)]
    pub id: Option<String>,
    /// 基于客户端和请求特征，将请求来源分为人类来源请求、合法 Bot 请求、疑似 Bot 请求和高风险 Bot 请求，并提供请求处置选项。
    #[builder(into)]
    pub bot_ratings: Option<BotRatings>,
}

/// Web 安全的 BOT 规则结构。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct BotManagement {
    /// Bot 管理是否开启。取值有： on：开启； off：关闭。
    #[builder(into)]
    pub enabled: Option<String>,
    /// Bot 管理的自定义规则，组合各类爬虫和请求行为特征，精准定义 Bot 并配置定制化处置方式。
    #[builder(into)]
    pub custom_rules: Option<BotManagementCustomRules>,
    /// Bot 管理的基础配置，对策略关联的所有域名生效。可以通过 CustomRules 进行精细化定制。
    #[builder(into)]
    pub basic_bot_settings: Option<BasicBotSettings>,
    /// 客户端认证规则的定义列表。该功能内测中，如需使用，请提工单。
    #[builder(into)]
    pub client_attestation_rules: Option<ClientAttestationRules>,
    /// 配置浏览器伪造识别规则（原主动特征识别规则）。设置注入 JavaScript 的响应页面范围，浏览器校验选项，以及对非浏览器客户端的处置方式。
    #[builder(into)]
    pub browser_impersonation_detection: Option<BrowserImpersonationDetection>,
}

/// Bot 规则项的具体配置，用于覆盖上层的默认配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct BotManagementActionOverrides {
    /// Bot 规则组下的具体项，用于改写此单条规则项配置的内容，Ids 所对应的具体信息请参考 DescribeBotManagedRules 接口返回的信息。
    #[builder(into)]
    pub ids: Option<Vec<String>>,
    /// Ids 中指定 Bot 规则项的处置动作。 SecurityAction 的 Name 取值支持： Deny：拦截； Monitor：观察； Disabled：未启用，不启用指定规则；
    /// Challenge：挑战，其中 ChallengeActionParameters 中的 ChallengeOption 支持 JSChallenge 和 ManagedChallenge；
    /// Allow：放行（仅限Bot基础特征管理）。
    #[builder(into)]
    pub action: Option<SecurityAction>,
}

/// Web 安全的 Bot 自定义规则。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct BotManagementCustomRule {
    /// Bot 自定义规则的 ID。 通过规则 ID 可支持不同的规则配置操作： 增加 新规则：ID 为空或不指定 ID 参数； 修改 已有规则：指定需要更新/修改的规则 ID； 删除
    /// 已有规则：BotManagementCustomRules 参数中，Rules 列表中未包含的已有规则将被删除。
    #[builder(into)]
    pub id: Option<String>,
    /// Bot 自定义规则的名称。
    #[builder(into)]
    pub name: Option<String>,
    /// Bot 自定义规则是否开启。取值有： on：开启； off：关闭。
    #[builder(into)]
    pub enabled: Option<String>,
    /// Bot 自定义规则的优先级，范围是 1 ~ 100，默认为 50。
    #[builder(into)]
    pub priority: Option<i64>,
    /// Bot 自定义规则的具体内容，需符合表达式语法，详细规范参见产品文档。
    #[builder(into)]
    pub condition: Option<String>,
    /// 按权重分配的安全执行动作列表。
    #[builder(into)]
    pub action: Option<Vec<SecurityWeightedAction>>,
}

/// Bot 自定义规则的配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct BotManagementCustomRules {
    /// Bot 自定义规则的列表。使用 ModifySecurityPolicy 修改 Web 防护配置时： 若未指定 SecurityPolicy.BotManagement.CustomRules
    /// 中的 Rules 参数，或 Rules 参数长度为零：清空所有 Bot 自定义规则配置。 若 SecurityPolicy.BotManagement 参数中，未指定 CustomRules
    /// 参数值：保持已有 Bot 自定义规则配置，不做修改。
    #[builder(into)]
    pub rules: Option<Vec<BotManagementCustomRule>>,
}

/// Web 安全的基础 BOT 规则结构。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct BotManagementLite {
    /// 人机校验页的具体配置。
    #[builder(into)]
    pub captcha_page_challenge: Option<CAPTCHAPageChallenge>,
    /// AI爬虫检测的具体配置。
    #[builder(into)]
    pub ai_crawler_detection: Option<AICrawlerDetection>,
}

/// 基于客户端和请求特征，将请求来源分为人类来源请求、合法 Bot 请求、疑似 Bot 请求和高风险 Bot 请求，并提供请求处置选项。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct BotRatings {
    /// 恶意 Bot 请求的执行动作。 SecurityAction 的 Name 取值支持： Deny：拦截； Monitor：观察； Allow：放行； Challenge：挑战，其中
    /// ChallengeActionParameters 中的 ChallengeOption 支持 JSChallenge 和 ManagedChallenge。
    #[builder(into)]
    pub high_risk_bot_requests_action: Option<SecurityAction>,
    /// 疑似 Bot 请求的执行动作。 SecurityAction 的 Name 取值支持： Deny：拦截； Monitor：观察； Allow：放行； Challenge：挑战，其中
    /// ChallengeActionParameters 中的 ChallengeOption 支持 JSChallenge 和 ManagedChallenge。
    #[builder(into)]
    pub likely_bot_requests_action: Option<SecurityAction>,
    /// 友好 Bot 请求的执行动作。 SecurityAction 的 Name 取值支持： Deny：拦截； Monitor：观察； Allow：放行； Challenge：挑战，其中
    /// ChallengeActionParameters 中的 ChallengeOption 支持 JSChallenge 和 ManagedChallenge。
    #[builder(into)]
    pub verified_bot_requests_action: Option<SecurityAction>,
    /// 正常 Bot 请求的执行动作。 SecurityAction 的 Name 取值支持： Allow：放行。
    #[builder(into)]
    pub human_requests_action: Option<SecurityAction>,
}

/// Cookie 校验和会话跟踪行为具体配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct BotSessionValidation {
    /// 是否更新 Cookie 并校验。取值有： on：更新 Cookie 并校验； off：仅校验。
    #[builder(into)]
    pub issue_new_bot_session_cookie: Option<String>,
    /// 更新 Cookie 并校验时的触发阈值，仅当 IssueNewBotSessionCookie 为 on 时有效。
    #[builder(into)]
    pub max_new_session_trigger_config: Option<MaxNewSessionTriggerConfig>,
    /// 未携带 Cookie 或 Cookie 已过期的执行动作。 SecurityAction 的 Name 取值支持： Deny：拦截，其中 DenyActionParameters 中支持
    /// Stall 配置； Monitor：观察； Allow：等待后响应，其中 AllowActionParameters 需要 MinDelayTime 和 MaxDelayTime 配置。
    #[builder(into)]
    pub session_expired_action: Option<SecurityAction>,
    /// 不合法 Cookie 的执行动作。 SecurityAction 的 Name 取值支持： Deny：拦截，其中 DenyActionParameters 中支持 Stall 配置；
    /// Monitor：观察； Allow：等待后响应，其中 AllowActionParameters 需要 MinDelayTime 和 MaxDelayTime 配置。
    #[builder(into)]
    pub session_invalid_action: Option<SecurityAction>,
    /// 会话速率和周期特征校验的具体配置。
    #[builder(into)]
    pub session_rate_control: Option<SessionRateControl>,
}

/// 浏览器伪造识别规则（原主动特征识别规则）的配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct BrowserImpersonationDetection {
    /// 浏览器伪造识别规则的列表。使用 ModifySecurityPolicy 修改 Web 防护配置时： 若未指定
    /// SecurityPolicy.BotManagement.BrowserImpersonationDetection 中的 Rules 参数，或 Rules 参数长度为零：
    /// 清空所有浏览器伪造识别规则配置。 若 SecurityPolicy.BotManagement 参数中，未指定 BrowserImpersonationDetection 参数值：
    /// 保持已有浏览器伪造识别规则配置，不做修改。
    #[builder(into)]
    pub rules: Option<Vec<BrowserImpersonationDetectionRule>>,
}

/// Bot 浏览器校验规则（原主动特征识别规则）的 Action。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct BrowserImpersonationDetectionAction {
    /// Cookie 校验和会话跟踪配置。
    #[builder(into)]
    pub bot_session_validation: Option<BotSessionValidation>,
    /// 客户端行为校验配置。
    #[builder(into)]
    pub client_behavior_detection: Option<ClientBehaviorDetection>,
}

/// 浏览器伪造识别规则（原主动特征识别规则）。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct BrowserImpersonationDetectionRule {
    /// 浏览器伪造识别规则的 ID。 通过规则 ID 可支持不同的规则配置操作： 增加 新规则：ID 为空或不指定 ID 参数； 修改 已有规则：指定需要更新/修改的规则 ID； 删除
    /// 已有规则：BrowserImpersonationDetection 参数中，Rules 列表中未包含的已有规则将被删除。
    #[builder(into)]
    pub id: Option<String>,
    /// 浏览器伪造识别规则的名称。
    #[builder(into)]
    pub name: Option<String>,
    /// 浏览器伪造识别规则是否开启。取值有： on：开启； off：关闭。
    #[builder(into)]
    pub enabled: Option<String>,
    /// 浏览器伪造识别规则的具体内容，其中仅支持请求方式（Method）、请求路径（Path）和请求 URL 的配置，需符合表达式语法，详细规范参见产品文档。
    #[builder(into)]
    pub condition: Option<String>,
    /// 浏览器伪造识别规则的处置方式，包括 Cookie 校验和会话跟踪配置以及客户端行为校验配置。
    #[builder(into)]
    pub action: Option<BrowserImpersonationDetectionAction>,
}

/// 人机校验页的具体配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CAPTCHAPageChallenge {
    /// 人机校验页是否开启，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub enabled: Option<String>,
}

/// 节点缓存 TTL 自定义缓存时间配置参数。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CacheConfigCustomTime {
    /// 自定义缓存时间开关，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub switch: Option<String>,
    /// 自定义缓存时间数值，单位为秒，取值：0-315360000。 注意：当 Switch 为 on 时，此字段必填；当 Switch 为 off 时，无需填写此字段，若填写则不生效。
    #[builder(into)]
    pub cache_time: Option<i64>,
}

/// 节点缓存 TTL 配置参数。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CacheConfigParameters {
    /// 遵循源站缓存配置。FollowOrigin、NoCache、CustomTime 最多只能配置一个 Switch 为 on。
    #[builder(into)]
    pub follow_origin: Option<FollowOrigin>,
    /// 不缓存配置。FollowOrigin、NoCache、CustomTime 最多只能配置一个 Switch 为 on。
    #[builder(into)]
    pub no_cache: Option<NoCache>,
    /// 自定义缓存时间配置。FollowOrigin、NoCache、CustomTime 最多只能配置一个 Switch 为 on。
    #[builder(into)]
    pub custom_time: Option<CacheConfigCustomTime>,
}

/// 缓存键配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CacheKeyConfigParameters {
    /// 是否开启全路径缓存，取值有： on：开启全路径缓存（即关闭参数忽略）； off：关闭全路径缓存（即开启参数忽略）。
    #[builder(into)]
    pub full_url_cache: Option<String>,
    /// 是否忽略大小写缓存，取值有： on：忽略； off：不忽略。
    #[builder(into)]
    pub ignore_case: Option<String>,
    /// 查询字符串保留配置参数。此字段和 FullURLCache 必须同时设置，但不能同为 on。
    #[builder(into)]
    pub query_string: Option<CacheKeyQueryString>,
}

/// 自定义 Cache Key Cookie 配置参数。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CacheKeyCookie {
    /// 功能开关，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub switch: Option<String>,
    /// 缓存动作，取值有： full：全部保留； ignore：全部忽略； includeCustom：保留指定参数； excludeCustom：忽略指定参数。 注意：当 Switch 为 on
    /// 时，此字段必填；当 Switch 为 off 时，无需填写此字段，若填写则不生效。
    #[builder(into)]
    pub action: Option<String>,
    /// 自定义 Cache Key Cookie 名称列表。 注意：当 Action 为 includeCustom 或 excludeCustom 时，此字段必填；当 Action 为 full 或
    /// ignore 时，无需填写此字段，若填写则不生效。
    #[builder(into)]
    pub values: Option<Vec<String>>,
}

/// 自定义 Cache Key HTTP 请求头配置参数。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CacheKeyHeader {
    /// 功能开关，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub switch: Option<String>,
    /// 自定义 Cache Key HTTP 请求头列表。 注意：当 Switch 为 on 时，此字段必填；当 Switch 为 off 时，无需填写此字段，若填写则不生效。
    #[builder(into)]
    pub values: Option<Vec<String>>,
}

/// 自定义 Cache Key 配置参数。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CacheKeyParameters {
    /// 查询字符串全部保留开关，取值有： on：开启； off：关闭。 注意：FullURLCache、IgnoreCase、Header、Scheme、Cookie 至少设置一个配置。此字段和
    /// QueryString.Switch 必须同时设置，但不能同为 on。
    #[builder(into)]
    pub full_url_cache: Option<String>,
    /// 查询字符串保留配置参数。此字段和 FullURLCache 必须同时设置，但不能同为 on。
    #[builder(into)]
    pub query_string: Option<CacheKeyQueryString>,
    /// 忽略大小写开关，取值有： on：开启； off：关闭。 注意：FullURLCache、IgnoreCase、Header、Scheme、Cookie 至少设置一个配置。
    #[builder(into)]
    pub ignore_case: Option<String>,
    /// HTTP 请求头配置参数。FullURLCache、IgnoreCase、Header、Scheme、Cookie 至少设置一个配置。
    #[builder(into)]
    pub header: Option<CacheKeyHeader>,
    /// 请求协议开关，取值有： on：开启； off：关闭。 注意：FullURLCache、IgnoreCase、Header、Scheme、Cookie 至少设置一个配置。
    #[builder(into)]
    pub scheme: Option<String>,
    /// Cookie 配置参数。FullURLCache、IgnoreCase、Header、Scheme、Cookie 至少设置一个配置。
    #[builder(into)]
    pub cookie: Option<CacheKeyCookie>,
}

/// 自定义 Cache Key 查询字符串配置参数。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CacheKeyQueryString {
    /// 查询字符串保留/忽略指定参数开关，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub switch: Option<String>,
    /// 查询字符串保留/忽略指定参数动作。取值有： includeCustom：表示保留部分参数； excludeCustom：表示忽略部分参数。 注意：当 Switch 为 on 时，此字段必填；当
    /// Switch 为 off 时，无需填写此字段，若填写则不生效。
    #[builder(into)]
    pub action: Option<String>,
    /// 查询字符串中需保留/忽略的参数名列表。 注意：当 Switch 为 on 时，此字段必填；当 Switch 为 off 时，无需填写此字段，若填写则不生效。
    #[builder(into)]
    pub values: Option<Vec<String>>,
}

/// 节点缓存 TTL 配置参数。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CacheParameters {
    /// 缓存遵循源站。不填表示不设置该配置，FollowOrigin、NoCache、CustomTime 最多只能配置一个 Switch 为 on。
    #[builder(into)]
    pub follow_origin: Option<FollowOrigin>,
    /// 不缓存。不填表示不设置该配置，FollowOrigin、NoCache、CustomTime 最多只能配置一个 Switch 为 on。
    #[builder(into)]
    pub no_cache: Option<NoCache>,
    /// 自定义缓存时间。不填表示不设置该配置，FollowOrigin、NoCache、CustomTime 最多只能配置一个 Switch 为 on。
    #[builder(into)]
    pub custom_time: Option<CustomTime>,
}

/// 缓存预刷新 配置参数。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CachePrefreshParameters {
    /// 缓存预刷新开关，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub switch: Option<String>,
    /// 预刷新时间设置为节点缓存时间的百分比数值，取值：1～99。 注意：当 Switch 为 on 时，此字段必填；当 Switch 为 off 时，无需填写此字段，若填写则不生效。
    #[builder(into)]
    pub cache_time_percent: Option<i64>,
}

/// https 证书配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CertificateInfo {
    /// 证书 ID。来源于 SSL 侧，您可以前往 [SSL 证书列表](https://console.cloud.tencent.com/ssl) 查看 CertId。
    #[builder(into)]
    pub cert_id: Option<String>,
    /// 证书备注名。
    #[builder(into)]
    pub alias: Option<String>,
    /// 证书类型，取值有： default：默认证书； upload：用户上传； managed：腾讯云托管。
    pub r#type: Option<String>,
    /// 证书过期时间。
    #[builder(into)]
    pub expire_time: Option<String>,
    /// 证书部署时间。
    #[builder(into)]
    pub deploy_time: Option<String>,
    /// 签名算法。
    #[builder(into)]
    pub sign_algo: Option<String>,
    /// 证书状态，取值有： deployed：已部署； processing：部署中； applying：申请中； failed：申请失败； issued：绑定失败。
    #[builder(into)]
    pub status: Option<String>,
}

/// 安全执行动作为挑战时的附加参数。 该参数用于指定在命中安全规则并执行挑战动作时，系统所采取的附加处置动作。 挑战处置动作通过 ChallengeOption
/// 进行细分，不同挑战类型对应不同的交互形式及参数要求，系统将根据所选挑战类型，生效对应的参数配置。 ChallengeActionParameters 支持以下挑战处置类型：
/// 插页式挑战：响应新页面，并在新页面内运行认证机制。对应 ChallengeOption 取值 InterstitialChallenge。 内嵌式挑战：响应 SDK 挑战。对应
/// ChallengeOption 取值 InlineChallenge。 JavaScript 挑战：浏览器无感验证，浏览器自动完成校验并展示请求资源。对应 ChallengeOption 取值
/// JSChallenge。 托管挑战：响应包含 JavaScript 程序的重定向页面，用于校验浏览器运行环境。对应 ChallengeOption 取值 ManagedChallenge。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ChallengeActionParameters {
    /// 安全执行的具体挑战动作。 枚举值： InterstitialChallenge： 插页式挑战； InlineChallenge： 内嵌式挑战（SDK 挑战）；
    /// ManagedChallenge： 托管挑战。仅适用于用户通过浏览器直接访问的 HTML 网页。API 接口、网页内 XHR/AJAX 异步请求、移动
    /// App、命令行工具等场景无法完成验证，请勿配置； JSChallenge： JavaScript 挑战。仅适用于用户通过浏览器直接访问的 HTML 网页。API 接口、网页内 XHR/AJAX
    /// 异步请求、移动 App、命令行工具等场景无法完成验证，请勿配置。
    #[builder(into)]
    pub challenge_option: Option<String>,
    /// 重复挑战的时间间隔，当 ChallengeOption 为 InterstitialChallenge/InlineChallenge 时，该字段必填。默认值为 300s。支持的单位有：
    /// s：秒，取值范围1～60； m：分，取值范围1～60； h：小时，取值范围1～24。
    #[builder(into)]
    pub interval: Option<String>,
    /// 客户端认证方式 ID 。当 Name 为 InterstitialChallenge/InlineChallenge 时，该字段必填。
    #[builder(into)]
    pub attester_id: Option<String>,
}

/// 客户端认证规则
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ClientAttestationRule {
    /// 客户端认证规则的 ID。 通过规则 ID 可支持不同的规则配置操作： 增加 新规则：ID 为空或不指定 ID 参数； 修改 已有规则：指定需要更新/修改的规则 ID； 删除
    /// 已有规则：BotManagement 参数中，ClientAttestationRule 列表中未包含的已有规则将被删除。
    #[builder(into)]
    pub id: Option<String>,
    /// 客户端认证规则的名称。
    #[builder(into)]
    pub name: Option<String>,
    /// 规则是否开启。取值有： on：开启； off：关闭。
    #[builder(into)]
    pub enabled: Option<String>,
    /// 规则的优先级，数值越小越优先执行，范围是 0 ~ 100，默认为 0。
    #[builder(into)]
    pub priority: Option<u64>,
    /// 规则的具体内容，需符合表达式语法，详细规范参见产品文档。
    #[builder(into)]
    pub condition: Option<String>,
    /// 客户端认证选项 ID。
    #[builder(into)]
    pub attester_id: Option<String>,
    /// 客户端认证未通过的处置方式。SecurityAction.Name 取值范围如下： Allow：放行，其中 AllowActionParameters 支持 MinDelayTime 和
    /// MaxDelayTime 配置； Deny：拦截，其中 DenyActionParameters 中支持 BlockIp、ReturnCustomPage 和 Stall 配置；
    /// Monitor：观察； Challenge：挑战，其中 ChallengeActionParameters.ChallengeOption 支持
    /// JSChallenge、ManagedChallenge、InterstitialChallenge 和 InlineChallenge； Redirect：重定向至URL。
    #[builder(into)]
    pub invalid_attestation_action: Option<SecurityAction>,
    /// 客户端设备配置。若 ClientAttestationRules 参数中，未指定 DeviceProfiles 参数值：保持已有客户端设备配置，不做修改。
    #[builder(into)]
    pub device_profiles: Option<Vec<DeviceProfile>>,
    /// 账号保护配置。
    #[builder(into)]
    pub account_protection_settings: Option<AccountProtectionSettings>,
}

/// 客户端认证的配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ClientAttestationRules {
    /// 客户端认证的列表。使用 ModifySecurityPolicy 修改 Web 防护配置时： 若未指定
    /// SecurityPolicy.BotManagement.ClientAttestationRules 中的 Rules 参数，或 Rules 参数长度为零：清空所有客户端认证规则配置。 若
    /// SecurityPolicy.BotManagement 参数中，未指定 ClientAttestationRules 参数值：保持已有客户端认证规则配置，不做修改。
    #[builder(into)]
    pub rules: Option<Vec<ClientAttestationRule>>,
}

/// 客户端行为校验
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ClientBehaviorDetection {
    /// 工作量证明校验强度。取值有： low：低； medium：中； high：高。
    #[builder(into)]
    pub crypto_challenge_intensity: Option<String>,
    /// 客户端行为校验的执行方式。取值有： 0ms：立即执行； 100ms：延迟 100ms 执行； 200ms：延迟 200ms 执行； 300ms：延迟 300ms 执行； 400ms：延迟
    /// 400ms 执行； 500ms：延迟 500ms 执行； 600ms：延迟 600ms 执行； 700ms：延迟 700ms 执行； 800ms：延迟 800ms 执行； 900ms：延迟
    /// 900ms 执行； 1000ms：延迟 1000ms 执行。
    #[builder(into)]
    pub crypto_challenge_delay_before: Option<String>,
    /// 触发阈值统计的时间窗口，取值有： 5s：5 秒内； 10s：10 秒内； 15s：15 秒内； 30s：30 秒内； 60s：60 秒内； 5m：5 分钟内； 10m：10 分钟内；
    /// 30m：30 分钟内； 60m：60 分钟内。
    #[builder(into)]
    pub max_challenge_count_interval: Option<String>,
    /// 触发阈值统计的累计次数，取值范围 1 ~ 100000000。
    #[builder(into)]
    pub max_challenge_count_threshold: Option<i64>,
    /// 客户端未启用 JS（未完成检测）时的执行动作。 SecurityAction 的 Name 取值支持： Deny：拦截，其中 DenyActionParameters 中支持 Stall
    /// 配置； Monitor：观察； Allow：等待后响应，其中 AllowActionParameters 需要 MinDelayTime 和 MaxDelayTime 配置。
    #[builder(into)]
    pub challenge_not_finished_action: Option<SecurityAction>,
    /// 客户端检测超时的执行动作。 SecurityAction 的 Name 取值支持： Deny：拦截，其中 DenyActionParameters 中支持 Stall 配置；
    /// Monitor：观察； Allow：等待后响应，其中 AllowActionParameters 需要 MinDelayTime 和 MaxDelayTime 配置。
    #[builder(into)]
    pub challenge_timeout_action: Option<SecurityAction>,
    /// Bot 客户端的执行动作。 SecurityAction 的 Name 取值支持： Deny：拦截，其中 DenyActionParameters 中支持 Stall 配置；
    /// Monitor：观察； Allow：等待后响应，其中 AllowActionParameters 需要 MinDelayTime 和 MaxDelayTime 配置。
    #[builder(into)]
    pub bot_client_action: Option<SecurityAction>,
}

/// 智能客户端过滤
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ClientFiltering {
    /// 智能客户端过滤是否开启。取值有： on：开启； off：关闭。
    #[builder(into)]
    pub enabled: Option<String>,
    /// 智能客户端过滤的规则 ID，仅作为出参返回。
    #[builder(into)]
    pub id: Option<String>,
    /// 智能客户端过滤的处置方式，当 Enabled 为 on 时，此字段必填。SecurityAction 的 Name 取值支持： Monitor：观察； Deny：拦截；
    /// Challenge：挑战，其中ChallengeActionParameters.Name仅支持JSChallenge。
    #[builder(into)]
    pub action: Option<SecurityAction>,
}

/// 回源时携带客户端 IP 所属地域信息，值的格式为 ISO-3166-1 两位字母代码。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ClientIPCountryParameters {
    /// 配置开关，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub switch: Option<String>,
    /// 存放客户端 IP 所属地域信息的请求头名称，当 Switch=on 时有效。为空则使用默认值：EO-Client-IPCountry。
    #[builder(into)]
    pub header_name: Option<String>,
}

/// 存储客户端请求IP的头部信息配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ClientIPHeaderParameters {
    /// 配置开关，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub switch: Option<String>,
    /// 回源时，存放客户端 IP 的请求头名称。当 Switch 为 on 时，该参数必填。该参数不允许填写 X-Forwarded-For。
    #[builder(into)]
    pub header_name: Option<String>,
}

/// 因政府法律法规、用户协议等规定，对资源进行地区访问限制信息。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ComplianceRestriction {
    /// 下发访问限制的原因。 枚举值： ICP_RECORD_REQUIRED： 未备案； GOVERNMENT_ORDER： 政府指令。
    pub reason: Option<String>,
    /// 限制访问地区的具体国家/地区码，使用“ISO 3166 国家/地区代码标准”。 参数格式：查看链接：<https://www.iso.org/iso-3166-country-codes.html>。
    pub region: Option<String>,
}

/// 智能压缩配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CompressionParameters {
    /// 智能压缩配置开关，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub switch: Option<String>,
    /// 支持的压缩算法列表。当 Switch 为 on 时，此字段必填，否则此字段不生效。取值有： brotli：brotli 算法； gzip：gzip 算法。
    #[builder(into)]
    pub algorithms: Option<Vec<String>>,
}

/// 版本管理配置组工作模式信息。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ConfigGroupWorkModeInfo {
    /// 配置组类型，可选项如下： l7_acceleration: 七层加速配置组； edge_functions: 边缘函数配置组。 web_security: Web 防护配置组。
    #[builder(into)]
    pub config_group_type: Option<String>,
    /// 工作模式，可选项如下： immediate_effect: 即时生效模式； version_control: 版本管理模式。
    #[builder(into)]
    pub work_mode: Option<String>,
}

/// 内容压缩配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ContentCompressionParameters {
    /// 内容压缩配置开关，取值有： on：开启； off：关闭。 当 Switch 为 on 时，将同时支持 brotli 和 gzip 压缩算法。
    #[builder(into)]
    pub switch: Option<String>,
}

/// 定制配置
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CustomAction {
    /// 定制配置的配置项 Id。 您可以通过 DescribeAvailableCustomActionsForRuleEngine 接口的返回值
    /// CustomActionSet\[\].ActionId 获取。
    #[builder(into)]
    pub action_id: Option<String>,
    /// 该定制配置项下各参数字段的取值。 您可以通过 DescribeAvailableCustomActionsForRuleEngine 接口返回值
    /// CustomActionSet\[\].Parameters 获取。
    #[builder(into)]
    pub parameters: Option<Vec<CustomActionParameter>>,
}

/// 定制配置的单个字段参数内容。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CustomActionParameter {
    /// 定制配置项下各参数字段名称。 您可以通过 DescribeAvailableCustomActionsForRuleEngine 接口返回值
    /// CustomActionSet\[\].Parameters\[\].Name 获取，如 "Seconds"、"Ports"、"StatusCode"。
    #[builder(into)]
    pub name: Option<String>,
    /// 定制配置项下各参数字段值的类型。 枚举值： String： 字符串类型。 Integer： 整型类型。 Float： 浮点数类型。 Boolean： 布尔类型。 ArrayOfString：
    /// 字符串数组类型。 ArrayOfInteger： 整型数组类型。 ArrayOfFloat： 浮点数数组类型。 您可以通过
    /// DescribeAvailableCustomActionsForRuleEngine 接口返回值 CustomActionSet\[\].Parameters\[\].Type 获取。
    #[builder(into)]
    pub value_type: Option<String>,
    /// 字符串类型参数值。当 ValueType 为 String 时，该参数必填。 您可以通过 DescribeAvailableCustomActionsForRuleEngine 接口返回值
    /// CustomActionSet\[\].Parameters 获取参数值的默认值、单位、限制等说明。
    #[builder(into)]
    pub string_value: Option<String>,
    /// 整型类型参数值。当 ValueType 为 Integer 时，该参数必填。 您可以通过 DescribeAvailableCustomActionsForRuleEngine 接口返回值
    /// CustomActionSet\[\].Parameters 获取参数值的默认值、单位、限制等说明。
    #[builder(into)]
    pub integer_value: Option<i64>,
    /// 浮点数类型参数值。当 ValueType 为 Float 时，该参数必填。 您可以通过 DescribeAvailableCustomActionsForRuleEngine 接口返回值
    /// CustomActionSet\[\].Parameters 获取参数值的默认值、单位、限制等说明。
    #[builder(into)]
    pub float_value: Option<f64>,
    /// 布尔类型参数值。当 ValueType 为 Boolean 时，该参数必填。 您可以通过 DescribeAvailableCustomActionsForRuleEngine 接口返回值
    /// CustomActionSet\[\].Parameters 获取参数值的默认值、单位、限制等说明。
    #[builder(into)]
    pub boolean_value: Option<bool>,
    /// 字符串数组类型参数值。当 ValueType 为 ArrayOfString 时，该参数必填。 您可以通过
    /// DescribeAvailableCustomActionsForRuleEngine 接口返回值 CustomActionSet\[\].Parameters
    /// 获取参数值的默认值、单位、限制等说明。
    #[builder(into)]
    pub string_array_value: Option<Vec<String>>,
    /// 整型数组类型参数值。当 ValueType 为 ArrayOfInteger 时，该参数必填。 您可以通过
    /// DescribeAvailableCustomActionsForRuleEngine 接口返回值 CustomActionSet\[\].Parameters
    /// 获取参数值的默认值、单位、限制等说明。
    #[builder(into)]
    pub integer_array_value: Option<Vec<i64>>,
    /// 浮点数数组类型参数值。当 ValueType 为 ArrayOfFloat 时，该参数必填。 您可以通过 DescribeAvailableCustomActionsForRuleEngine
    /// 接口返回值 CustomActionSet\[\].Parameters 获取参数值的默认值、单位、限制等说明。
    #[builder(into)]
    pub float_array_value: Option<Vec<f64>>,
}

/// 定制配置操作参数。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CustomActionParameters {
    /// 需要配置的定制配置列表。
    #[builder(into)]
    pub custom_actions: Option<Vec<CustomAction>>,
}

/// Web 防护功能下的自定义规则。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CustomRule {
    /// 自定义规则的名称。
    #[builder(into)]
    pub name: Option<String>,
    /// 自定义规则的具体内容，需符合表达式语法，详细规范参见 产品文档 。
    #[builder(into)]
    pub condition: Option<String>,
    /// 自定义规则的处置动作。SecurityAction.Name 取值范围如下： Allow：放行，其中 AllowActionParameters 支持 MinDelayTime 和
    /// MaxDelayTime 配置； Deny：拦截，其中 DenyActionParameters 中支持 BlockIp、ReturnCustomPage 和 Stall 配置；
    /// Monitor：观察； Challenge：挑战，其中 ChallengeActionParameters.ChallengeOption 支持 JSChallenge 和
    /// ManagedChallenge； Redirect：重定向至URL。
    #[builder(into)]
    pub action: Option<SecurityAction>,
    /// 自定义规则是否开启。取值有： on：开启； off：关闭。
    #[builder(into)]
    pub enabled: Option<String>,
    /// 自定义规则的 ID。通过规则 ID 可支持不同的规则配置操作： 增加新规则：ID 为空或不指定 ID 参数； 修改已有规则：指定需要更新/修改的规则 ID；
    /// 删除已有规则：CustomRules 参数中，Rules 列表中未包含的已有规则将被删除。
    #[builder(into)]
    pub id: Option<String>,
    /// 自定义规则的类型。取值有： BasicAccessRule：基础访问管控； PreciseMatchRule：精准匹配规则； ManagedAccessRule：专家定制规则，仅出参支持。
    /// 说明：当未指定 RuleType 时，默认为 PreciseMatchRule 。
    #[builder(into)]
    pub rule_type: Option<String>,
    /// 自定义规则的优先级，范围是 0 ~ 100，默认为 0，仅支持精准匹配规则（ PreciseMatchRule ）。
    #[builder(into)]
    pub priority: Option<i64>,
}

/// Web安全的自定义规则结构
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CustomRules {
    /// 自定义规则的定义列表。 使用 ModifySecurityPolicy 修改 Web 防护配置时: – 若未指定 Rules 参数，或 Rules 参数长度为零：清空所有自定义规则配置。 –
    /// 若 SecurityPolicy 参数中，未指定 CustomRules 参数值：保持已有自定义规则配置，不做修改。
    #[builder(into)]
    pub rules: Option<Vec<CustomRule>>,
}

/// 节点缓存 TTL 自定义缓存时间参数配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CustomTime {
    /// 自定义缓存时间开关，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub switch: Option<String>,
    /// 忽略源站 CacheControl 开关，取值有： on：开启； off：关闭。 注意：当 Switch 为 on 时，此字段必填；当 Switch 为 off
    /// 时，无需填写此字段，若填写则不生效。
    #[builder(into)]
    pub ignore_cache_control: Option<String>,
    /// 自定义缓存时间数值，单位为秒，取值：0～315360000。 注意：当 Switch 为 on 时，此字段必填；当 Switch 为 off 时，无需填写此字段，若填写则不生效。
    #[builder(into)]
    pub cache_time: Option<i64>,
}

/// 自定义变量详情。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CustomVariable {
    /// 变量名称。需填写完整前缀：user.zone.* 表示站点级自定义变量，user.rule.*
    /// 表示规则级自定义变量。前缀后的自定义部分仅支持大小写字母、数字和下划线。变量名称区分大小写，长度不能超过 50 个字符。变量创建成功后，名称不可修改。
    #[builder(into)]
    pub name: Option<String>,
    /// 变量初始值。支持使用常量字符串、变量以及公式。长度不能超过 255 个字符。
    #[builder(into)]
    pub initial_value: Option<String>,
    /// 变量描述。长度限制不超过 60 个字符。
    #[builder(into)]
    pub description: Option<String>,
}

/// 自定义变量运算详情。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CustomVariableOperation {
    /// 子规则分支。此列表当前只支持填写一项规则，多填无效。
    #[builder(into)]
    pub branches: Option<Vec<CustomVariableOperationRuleBranch>>,
    /// 规则注释。可以填写多个注释。
    #[builder(into)]
    pub description: Option<Vec<String>>,
}

/// 自定义变量规则操作。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CustomVariableOperationRuleAction {
    /// 操作名称。名称需要与参数结构体对应，例如 Name=Set，则 SetParameters 必填。当前仅支持填写 Set。 Set：自定义变量设置；
    #[builder(into)]
    pub name: Option<String>,
    /// 自定义变量设置参数。此参数中若存在多条运算，按照数组的顺序依次执行。当 Name 取值为 Set 时，该参数必填。
    #[builder(into)]
    pub set_parameters: Option<SetParameters>,
}

/// 自定义变量运算子规则分支。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CustomVariableOperationRuleBranch {
    /// 匹配条件 。
    #[builder(into)]
    pub condition: Option<String>,
    /// 操作 。 注意：Actions 和 SubRules 不可同时为空。
    #[builder(into)]
    pub actions: Option<Vec<CustomVariableOperationRuleAction>>,
    /// 子规则列表。此列表中若存在多条规则，按照从上往下的顺序依次执行。 注意：SubRules 和 Actions 不可同时为空。且当前只支持填写一层 SubRules。
    #[builder(into)]
    pub sub_rules: Option<Vec<CustomVariableOperationSubRule>>,
}

/// 自定义变量运算子规则。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CustomVariableOperationSubRule {
    /// 子规则分支
    #[builder(into)]
    pub branches: Option<Vec<CustomVariableOperationRuleBranch>>,
    /// 规则注释。
    #[builder(into)]
    pub description: Option<Vec<String>>,
}

/// 默认拦截动作配置。当安全规则命中并触发拦截处置动作时，若 SecurityAction 仅指定了 Name 为 Deny 且未指定
/// DenyActionParameters，则按功能模块维度匹配并使用此处定义的默认参数配置： ManagedRules 托管规则默认拦截处置动作配置。 OtherModules
/// 除托管规则外的安全防护规则（自定义规则、速率限制 和 Bot 管理功能）默认拦截处置动作配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DefaultDenySecurityActionParameters {
    /// 托管规则默认拦截处置动作配置。 DenyActionParameters 支持的配置参数： ReturnCustomPage：是否使用自定义页面。
    /// ResponseCode：自定义页面的状态码。 ErrorPageId：自定义页面的 PageId。
    #[builder(into)]
    pub managed_rules: Option<DenyActionParameters>,
    /// 除托管规则外的安全防护规则（自定义规则、速率限制 和 Bot 管理功能）默认拦截处置动作配置。 DenyActionParameters 支持的配置参数：
    /// ReturnCustomPage：是否使用自定义页面。 ResponseCode：自定义页面的状态码。 ErrorPageId：自定义页面的 PageId。
    #[builder(into)]
    pub other_modules: Option<DenyActionParameters>,
}

/// 安全执行动作为拦截时的附加参数。 该参数用于指定在命中安全规则并执行拦截动作时，系统所采取的附加处置动作。
/// 不同处置动作由不同且固定的参数组合进行配置，系统将根据所配置的参数组合判定实际生效的处置动作类型。
/// 在同一次拦截执行过程中，仅允许配置并生效一种处置动作，多个处置动作对应的参数组合不可同时出现，否则视为非法配置。为空则采用默认拦截处置动作。 DenyActionParameters
/// 支持以下附加处置动作： 默认：当 DenyActionParameters 为空，或未启用任何附加处置动作时，系统将执行默认拦截处置，即响应拦截页面。 IP 封禁：对触发规则的客户端来源 IP
/// 进行持续封禁。对应参数 BlockIp、BlockIpDuration。 自定义页面拦截：使用指定的自定义页面内容响应请求。对应参数
/// ReturnCustomPage、ResponseCode、ErrorPageId。 静默：接受客户端请求但不返回。对应参数 Stall。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DenyActionParameters {
    /// 是否对来源 IP 延长封禁。取值有： on：开启； off：关闭。 启用后，对触发规则的客户端 IP 持续拦截。当启用该选项时，必须同时指定 BlockIpDuration 参数。
    /// 注意：该选项不可与 ReturnCustomPage 或 Stall 选项同时启用。
    #[builder(into)]
    pub block_ip: Option<String>,
    /// 当 BlockIP 为 on 时IP 的封禁时长。
    #[builder(into)]
    pub block_ip_duration: Option<String>,
    /// 是否使用自定义页面。取值有： on：开启； off：关闭。 启用后，使用自定义页面内容拦截（响应）请求，当启用该选项时，必须同时指定 ResponseCode 和 ErrorPageId
    /// 参数。 注意：该选项不可与 BlockIp 或 Stall 选项同时启用。
    #[builder(into)]
    pub return_custom_page: Option<String>,
    /// 自定义页面的状态码。
    #[builder(into)]
    pub response_code: Option<String>,
    /// 自定义页面的PageId。
    #[builder(into)]
    pub error_page_id: Option<String>,
    /// 是否对请求来源挂起不予处理。取值有： on：开启； off：关闭。 启用后，不再响应当前连接会话内请求，且不会主动断开连接。用于爬虫对抗时，消耗客户端连接资源。 注意：该选项不可与
    /// BlockIp 或 ReturnCustomPage 选项同时启用。
    #[builder(into)]
    pub stall: Option<String>,
}

/// 客户端设备配置
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DeviceProfile {
    /// 客户端设备类型。取值有： iOS； Android； WebView； WeChatMiniProgram。
    #[builder(into)]
    pub client_type: Option<String>,
    /// 高风险请求的最低风险分数。分数大于等于该值时，判定为高风险。 取值范围：\[2, 99\] 默认值：50
    #[builder(into)]
    pub high_risk_min_score: Option<u64>,
    /// 高风险请求的处置方式。SecurityAction 的 Name 取值支持： Deny：拦截； Monitor：观察； Redirect：重定向； Challenge：挑战。 默认值为
    /// Monitor。
    #[builder(into)]
    pub high_risk_request_action: Option<SecurityAction>,
    /// 中风险请求的最低风险分数。分数大于等于该值且小于 HighRiskMinScore 时，判定为中风险；低于该值时，判定为低风险。 取值范围：\[1, 98\] 默认值：15
    #[builder(into)]
    pub medium_risk_min_score: Option<u64>,
    /// 中风险请求的处置方式。SecurityAction 的 Name 取值支持： Deny：拦截； Monitor：观察； Redirect：重定向； Challenge：挑战。 默认值为
    /// Monitor。
    #[builder(into)]
    pub medium_risk_request_action: Option<SecurityAction>,
}

/// 站点 CNAME 模式接入验证归属权或域名申请免费证书时，使用 DNS 解析验证时所需的信息。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DnsVerification {
    /// 主机记录。
    pub subdomain: Option<String>,
    /// 记录类型。
    pub record_type: Option<String>,
    /// 记录值。
    pub record_value: Option<String>,
}

/// 自定义错误页面。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ErrorPage {
    /// 状态码。支持范围为 400、403、404、405、414、416、451、500、501、502、503、504。
    #[builder(into)]
    pub status_code: Option<i64>,
    /// 重定向 URL，需要为完整跳转路径，如 <https://www.test.com/error.html>。
    #[builder(into)]
    pub redirect_url: Option<String>,
}

/// 自定义错误页面配置参数。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ErrorPageParameters {
    /// 自定义错误页面配置列表。
    #[builder(into)]
    pub error_page_params: Option<Vec<ErrorPage>>,
}

/// Web安全的例外规则
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ExceptionRule {
    /// 例外规则的 ID。 通过规则 ID 可支持不同的规则配置操作： 增加 新规则：ID 为空或不指定 ID 参数； 修改 已有规则：指定需要更新/修改的规则 ID； 删除
    /// 已有规则：ExceptionRules 参数中，Rules 列表中未包含的已有规则将被删除。
    #[builder(into)]
    pub id: Option<String>,
    /// 例外规则的名称。
    #[builder(into)]
    pub name: Option<String>,
    /// 例外规则的具体内容，需符合表达式语法，详细规范参见产品文档。
    #[builder(into)]
    pub condition: Option<String>,
    /// 例外规则执行选项，取值有： WebSecurityModules: 指定例外规则的安全防护模块，需配合 WebSecurityModulesForException 使用；
    /// WebSecuritySubmodules: 指定例外规则的安全防护子模块，需配合 WebSecuritySubmodulesForException 使用；
    /// ManagedRules：指定例外规则的具体托管规则，需配合 ManagedRulesForException 使用； ManagedRuleGroups：指定例外规则的托管规则组，需配合
    /// ManagedRuleGroupsForException 使用。
    #[builder(into)]
    pub skip_scope: Option<String>,
    /// 跳过请求的具体类型，取值有： SkipOnAllRequestFields: 跳过所有请求； SkipOnSpecifiedRequestFields: 跳过指定请求字段。 仅当
    /// SkipScope 为 ManagedRules 或 ManagedRuleGroups 时有效。
    #[builder(into)]
    pub skip_option: Option<String>,
    /// 指定例外规则的安全防护模块，仅当 SkipScope 为 WebSecurityModules 时有效，取值有： websec-mod-managed-rules：托管规则；
    /// websec-mod-rate-limiting：速率限制； websec-mod-custom-rules：自定义规则；
    /// websec-mod-adaptive-control：自适应频控、智能客户端过滤、慢速攻击防护、流量盗刷防护； websec-mod-bot：Bot管理。
    #[builder(into)]
    pub web_security_modules_for_exception: Option<Vec<String>>,
    /// 指定例外规则的安全防护子模块，仅当 SkipScope 为 WebSecuritySubmodules 时有效。 枚举值：
    /// websec-mod-managed-rules/semantic-analysis： 托管规则-深度分析
    /// websec-mod-managed-rules/managed-rule-groups： 托管规则-规则集
    /// websec-mod-managed-rules/frequent-scanning-protection： 托管规则-高频扫描防护
    /// websec-mod-rate-limiting-rules： 速率限制规则 websec-mod-custom-rules： 自定义规则
    /// websec-mod-http-ddos-protection/adaptive-frequency-control： HTTP DDoS 防护-自适应频控
    /// websec-mod-http-ddos-protection/client-filtering： HTTP DDoS 防护-智能客户端过滤
    /// websec-mod-http-ddos-protection/bandwidth-abuse-defense： HTTP DDoS 防护-流量盗刷防护
    /// websec-mod-bot-management/basic-feature： 高级 Bot 管理-基础特征管理
    /// websec-mod-bot-management/ip-reputation： 高级 Bot 管理-客户端画像分析
    /// websec-mod-bot-management/bot-intelligence： 高级 Bot 管理-智能 Bot 分析
    /// websec-mod-bot-management/custom-rules： 高级 Bot 管理-自定义规则
    /// websec-mod-bot-management/browser-impersonation-detection： 高级 Bot 管理-主动特征识别
    /// websec-mod-bot-management/client-attestation-rules： 高级 Bot 管理-客户端认证
    /// websec-mod-bot-management-lite/ai-crawler-detection： 基础 Bot 管理-AI 爬虫处置
    /// websec-mod-bot-management-lite/captcha-page-challenge： 基础 Bot 管理-人机校验页
    #[builder(into)]
    pub web_security_submodules_for_exception: Option<Vec<String>>,
    /// 指定例外规则的具体托管规则，仅当 SkipScope 为 ManagedRules 时有效。
    #[builder(into)]
    pub managed_rules_for_exception: Option<Vec<String>>,
    /// 指定例外规则的托管规则组，仅当 SkipScope 为 ManagedRuleGroups 时有效。
    #[builder(into)]
    pub managed_rule_groups_for_exception: Option<Vec<String>>,
    /// 指定例外规则跳过指定请求字段的具体配置，仅当 SkipScope 为 ManagedRules 或 ManagedRuleGroups 并且 SkipOption 为
    /// SkipOnSpecifiedRequestFields 时有效。
    #[builder(into)]
    pub request_fields_for_exception: Option<Vec<RequestFieldsForException>>,
    /// 例外规则是否开启。取值有： on：开启 off：关闭
    #[builder(into)]
    pub enabled: Option<String>,
}

/// Web安全的例外规则
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ExceptionRules {
    /// 例外规则的定义列表。使用 ModifySecurityPolicy 修改 Web 防护配置时: 若未指定 Rules 参数，或 Rules 参数长度为零：清空所有例外规则配置。 若
    /// SecurityPolicy 参数中，未指定 ExceptionRules 参数值：保持已有例外规则配置，不做修改。
    #[builder(into)]
    pub rules: Option<Vec<ExceptionRule>>,
}

/// 站点 CNAME 模式接入验证归属权或域名申请免费证书时，使用 HTTP 访问验证文件时所需的信息。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct FileVerification {
    /// EdgeOne 后台服务器将通过 <http://{Host}{URL> Path} 的格式（例如 <http://www.example.com/.well-known/teo-verification/z12h416twn.txt）获取文件验证信息。其中，本字段为您需要创建的> URL Path 部分，Host 为当前加速域名。
    pub path: Option<String>,
    /// 验证文件的内容。该字段的内容需要您填写至 Path 字段返回的 txt 文件中。
    pub content: Option<String>,
}

/// 描述键值对过滤器，用于条件过滤查询。例如过滤ID、名称、状态等。 若存在多个Filter时，Filter间的关系为逻辑与（AND）关系。
/// 若同一个Filter存在多个Values，同一Filter下Values间的关系为逻辑或（OR）关系。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Filter {
    /// 需要过滤的字段。
    #[builder(into)]
    pub name: Option<String>,
    /// 字段的过滤值。
    #[builder(into)]
    pub values: Option<Vec<String>>,
}

/// 缓存遵循源站配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct FollowOrigin {
    /// 遵循源站配置开关，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub switch: Option<String>,
    /// 源站未返回 Cache-Control 头时，缓存/不缓存开关。当 Switch 为 on 时，此字段必填，当 Switch 为 off 时，无需填写此字段，若填写则不生效。取值有：
    /// on：缓存； off：不缓存。
    #[builder(into)]
    pub default_cache: Option<String>,
    /// 源站未返回 Cache-Control 头时，使用/不使用默认缓存策略开关。当 DefaultCache 为 on 时，此字段必填，否则此字段不生效；当 DefaultCacheTime 不为
    /// 0 时，此字段必须为 off。取值有： on：使用默认缓存策略； off：不使用默认缓存策略。
    #[builder(into)]
    pub default_cache_strategy: Option<String>,
    /// 源站未返回 Cache-Control 头时，表示默认的缓存时间，单位为秒，取值：0-315360000。当 DefaultCache 为 on 时，此字段必填，否则此字段不生效；当
    /// DefaultCacheStrategy 为 on 时， 此字段必须为 0。
    #[builder(into)]
    pub default_cache_time: Option<i64>,
}

/// 访问协议强制 HTTPS 跳转配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ForceRedirectHTTPSParameters {
    /// 访问强制跳转配置开关，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub switch: Option<String>,
    /// 重定向状态码。当 Switch 为 on 时，此字段必填，否则此字段不生效。取值有： 301：301跳转； 302：302跳转。
    #[builder(into)]
    pub redirect_status_code: Option<i64>,
}

/// 高频扫描防护配置选项，当某一访客的请求频繁命中「配置为拦截」的托管规则时，在一段时间内封禁该访客所有请求。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct FrequentScanningProtection {
    /// 高频扫描防护规则是否开启。取值有： on：开启，高频扫描防护规则生效； off：关闭，高频扫描防护规则不生效。
    #[builder(into)]
    pub enabled: Option<String>,
    /// 高频扫描防护的规则 ID，仅作为出参返回。
    #[builder(into)]
    pub id: Option<String>,
    /// 高频扫描防护的处置动作。 当 Enabled 为 on 时，此字段必填。SecurityAction 的 Name 取值支持： Deny：拦截，响应拦截页面；
    /// Monitor：观察，不处理请求记录安全事件到日志中； JSChallenge：JavaScript 挑战，响应 JavaScript 挑战页面。
    #[builder(into)]
    pub action: Option<SecurityAction>,
    /// 请求统计的匹配方式，当 Enabled 为 on 时，此字段必填。取值有： http.request.xff_header_ip：客户端 IP（优先匹配 XFF 头部）；
    /// http.request.ip：客户端 IP。
    #[builder(into)]
    pub count_by: Option<String>,
    /// 此参数指定高频扫描防护的阈值，即在 CountingPeriod 所设置时间范围内命中「配置为拦截」的托管规则时的累计拦截次数，取值范围 1 ~ 4294967294，例如
    /// 100，当超过此统计值时，后续请求将触发 Action 所设置的处置动作。当 Enabled 为 on 时，此字段必填。
    #[builder(into)]
    pub block_threshold: Option<i64>,
    /// 此参数指定高频扫描防护所统计的时间窗口，即命中「配置为拦截」的托管规则的请求的统计时间窗口，取值 5 ~ 1800，单位仅支持秒（s），例如 5s。 当 Enabled 为 on
    /// 时，此字段必填。
    #[builder(into)]
    pub counting_period: Option<String>,
    /// 此参数指定高频扫描防护 Action 参数所设置处置动作的持续时长，取值范围 60 ~ 86400，单位仅支持秒（s），例如 60s。当 Enabled 为 on 时，此字段必填。
    #[builder(into)]
    pub action_duration: Option<String>,
}

/// gRPC 配置项。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct GrpcParameters {
    /// gRPC 配置开关，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub switch: Option<String>,
}

/// HSTS 配置参数。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct HSTSParameters {
    /// HSTS 配置开关，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub switch: Option<String>,
    /// 缓存 HSTS 头部时间，单位为秒，取值：1-31536000。 注意：当 Switch 为 on 时，此字段必填；当 Switch 为 off 时，无需填写此字段，若填写则不生效。
    #[builder(into)]
    pub timeout: Option<i64>,
    /// 是否允许其他子域名继承相同的 HSTS 头部，取值有： on：允许其他子域名继承相同的 HSTS 头部； off：不允许其他子域名继承相同的 HSTS 头部。 注意：当 Switch 为 on
    /// 时，此字段必填；当 Switch 为 off 时，无需填写此字段，若填写则不生效。
    #[builder(into)]
    pub include_sub_domains: Option<String>,
    /// 是否允许浏览器预加载 HSTS 头部，取值有： on：允许浏览器预加载 HSTS 头部； off：不允许浏览器预加载 HSTS 头部。 注意：当 Switch 为 on 时，此字段必填；当
    /// Switch 为 off 时，无需填写此字段，若填写则不生效。
    #[builder(into)]
    pub preload: Option<String>,
}

/// HTTP2 接入配置参数。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct HTTP2Parameters {
    /// HTTP2 接入配置开关，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub switch: Option<String>,
}

/// HTTP 应答配置参数。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct HTTPResponseParameters {
    /// 响应状态码。支持 2XX、4XX、5XX，不包括 499、514、101、301、302、303、509、520-599。
    #[builder(into)]
    pub status_code: Option<i64>,
    /// 响应页面 ID。
    #[builder(into)]
    pub response_page: Option<String>,
}

/// 七层回源超时配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct HTTPUpstreamTimeoutParameters {
    /// HTTP 应答超时时间。 取值范围：\[5, 600\] 单位：秒 默认值：15
    /// 节点把请求发给源站后开始计时，在设定时间内没有收到源站返回的任何数据即判定超时；开始收到响应后，相邻两次收到数据的间隔超过设定值同样判定超时。节点向源站上传请求体时，相邻两次发送数据的间隔也受该值限制。该值不限制整个响应的总耗时，只要源站持续返回数据，大文件下载不会因此中断。
    /// 注意：该参数未设置时出参不返回。
    #[builder(into)]
    pub response_timeout: Option<i64>,
    /// 回源 TCP 建连超时时间。 取值范围：\[5, 120\] 单位：秒 默认值：5 节点向源站发起 TCP 连接后，如果源站在设定时间内没有完成应答，判定本次建连超时。该值只约束 TCP
    /// 建连本身；连接建立后等待源站响应的时间由 ResponseTimeout 控制。 注意：该参数未设置时出参不返回。
    #[builder(into)]
    pub tcp_connect_timeout: Option<i64>,
    /// 回源长连接空闲超时时间。 取值范围：\[5, 600\] 单位：秒
    /// 回源请求完成后，节点与源站之间的连接放回连接池进入空闲状态，如果在设定时间内没有新的回源请求复用这条连接，节点主动关闭连接。该参数只作用于直接连接源站的节点，EdgeOne
    /// 节点之间的内部连接不受影响；该参数只对 HTTP/1.x 连接生效，HTTP/2 与 HTTP/3（QUIC）连接不受影响。建议该值小于源站的长连接超时时间（例如 Nginx 的
    /// keepalive_timeout 默认为 75 秒），否则节点可能复用一条已被源站关闭的连接，导致回源失败或重试。 注意：该参数未设置时出参不返回。
    #[builder(into)]
    pub keepalive_timeout: Option<i64>,
}

/// 刷新预热附带的头部信息
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Header {
    /// HTTP头部名称。
    #[builder(into)]
    pub name: Option<String>,
    /// HTTP头部值。
    #[builder(into)]
    pub value: Option<String>,
}

/// HTTP 头部设置规则。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct HeaderAction {
    /// HTTP 头部设置方式。取值有： set：设置。变更指定头部参数的取值为设置后的值； del：删除。删除指定的头部参数； add：增加。增加指定的头部参数。
    #[builder(into)]
    pub action: Option<String>,
    /// HTTP 头部名称。
    #[builder(into)]
    pub name: Option<String>,
    /// HTTP 头部值。当 Action 取值为 set 或者 add 时，该参数必填；当 Action 取值为 del 时，该参数无需填写。
    #[builder(into)]
    pub value: Option<String>,
}

/// Host Header 重写配置参数。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct HostHeaderParameters {
    /// 执行动作，取值有： followOrigin：跟随源站域名； custom：自定义。
    #[builder(into)]
    pub action: Option<String>,
    /// Host Header 重写，需要填写完整域名。 注意：当 Switch 为 on 时，此字段必填；当 Switch 为 off 时，无需填写此字段，若填写则不生效。
    #[builder(into)]
    pub server_name: Option<String>,
}

/// 访问 URL 重定向 HostName 配置参数。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct HostName {
    /// 目标 HostName 配置，取值有： follow：跟随请求； custom：自定义。
    #[builder(into)]
    pub action: Option<String>,
    /// 目标 HostName 自定义取值，最大长度 1024。 注意：当 Action 为 custom 时，此字段必填；当 Action 为 follow 时，此字段不生效。
    #[builder(into)]
    pub value: Option<String>,
}

/// HTTP DDOS防护配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct HttpDDoSProtection {
    /// 自适应频控的具体配置。
    #[builder(into)]
    pub adaptive_frequency_control: Option<AdaptiveFrequencyControl>,
    /// 智能客户端过滤的具体配置。
    #[builder(into)]
    pub client_filtering: Option<ClientFiltering>,
    /// 流量防盗刷的具体配置。
    #[builder(into)]
    pub bandwidth_abuse_defense: Option<BandwidthAbuseDefense>,
    /// 慢速攻击防护的具体配置。
    #[builder(into)]
    pub slow_attack_defense: Option<SlowAttackDefense>,
}

/// IP 情报库（原客户端画像分析）配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct IPReputation {
    /// IP 情报库（原客户端画像分析）。取值有： on：开启； off：关闭。
    #[builder(into)]
    pub enabled: Option<String>,
    /// IP 情报库（原客户端画像分析）的具体配置内容。
    #[builder(into)]
    pub ip_reputation_group: Option<IPReputationGroup>,
}

/// IP 情报库（原客户端画像分析）的具体配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct IPReputationGroup {
    /// IP 情报库（原客户端画像分析）的执行动作。SecurityAction 的 Name 取值支持： Deny：拦截； Monitor：观察； Disabled：未启用，不启用指定规则；
    /// Challenge：挑战，其中 ChallengeActionParameters 中的 ChallengeOption 支持 JSChallenge 和 ManagedChallenge。
    #[builder(into)]
    pub base_action: Option<SecurityAction>,
    /// IP 情报库（原客户端画像分析）的具体配置，用于覆盖 BaseAction 中的默认配置。其中 BotManagementActionOverrides 的 Ids 中可以填写：
    /// IPREP_WEB_AND_DDOS_ATTACKERS_LOW：网络攻击 – 一般置信度； IPREP_WEB_AND_DDOS_ATTACKERS_MID：网络攻击 – 中等置信度；
    /// IPREP_WEB_AND_DDOS_ATTACKERS_HIGH：网络攻击 – 高置信度； IPREP_PROXIES_AND_ANONYMIZERS_LOW：网络代理 – 一般置信度；
    /// IPREP_PROXIES_AND_ANONYMIZERS_MID：网络代理 – 中等置信度； IPREP_PROXIES_AND_ANONYMIZERS_HIGH：网络代理 – 高置信度；
    /// IPREP_SCANNING_TOOLS_LOW：扫描器 – 一般置信度； IPREP_SCANNING_TOOLS_MID：扫描器 – 中等置信度；
    /// IPREP_SCANNING_TOOLS_HIGH：扫描器 – 高置信度； IPREP_ATO_ATTACKERS_LOW：账号接管攻击 – 一般置信度；
    /// IPREP_ATO_ATTACKERS_MID：账号接管攻击 – 中等置信度； IPREP_ATO_ATTACKERS_HIGH：账号接管攻击 – 高置信度；
    /// IPREP_WEB_SCRAPERS_AND_TRAFFIC_BOTS_LOW：恶意 BOT – 一般置信度；
    /// IPREP_WEB_SCRAPERS_AND_TRAFFIC_BOTS_MID：恶意 BOT – 中等置信度；
    /// IPREP_WEB_SCRAPERS_AND_TRAFFIC_BOTS_HIGH：恶意 BOT – 高置信度。
    #[builder(into)]
    pub bot_management_action_overrides: Option<Vec<BotManagementActionOverrides>>,
}

/// IPv6 访问配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct IPv6Parameters {
    /// IPv6 访问功能配置，取值有： on：开启 IPv6 访问功能； off：关闭 IPv6 访问功能。
    #[builder(into)]
    pub switch: Option<String>,
}

/// 商业或开源工具 UA 特征配置（原 UA 特征规则）。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct KnownBotCategories {
    /// 来自已知商业工具或开源工具的访问请求的处置方式。 SecurityAction 的 Name 取值支持： Deny：拦截； Monitor：观察； Disabled：未启用，不启用指定规则；
    /// Challenge：挑战，其中 ChallengeActionParameters 中的 ChallengeOption 支持 JSChallenge 和 ManagedChallenge；
    /// Allow：放行（待废弃）。
    #[builder(into)]
    pub base_action: Option<SecurityAction>,
    /// 指定已知商业工具或开源工具的访问请求的处置方式。
    #[builder(into)]
    pub bot_management_action_overrides: Option<Vec<BotManagementActionOverrides>>,
}

/// 托管规则的项配置
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ManagedRuleAction {
    /// 托管规则组下的具体项，用于改写此单条规则项配置的内容，具体参考产品文档。
    #[builder(into)]
    pub rule_id: Option<String>,
    /// RuleId 中指定托管规则项的处置动作。 SecurityAction 的 Name 取值支持： Deny：拦截，响应拦截页面； Monitor：观察，不处理请求记录安全事件到日志中；
    /// Disabled：未启用，不扫描请求跳过该规则。
    #[builder(into)]
    pub action: Option<SecurityAction>,
}

/// 托管规则自动更新选项
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ManagedRuleAutoUpdate {
    /// 是否开启自动更新至最新版本。取值有： on：开启 off：关闭
    #[builder(into)]
    pub auto_update_to_latest_version: Option<String>,
    /// 当前使用的版本，格式符合ISO 8601标准，如2023-12-21T12:00:32Z，默认为空，仅出参。
    #[builder(into)]
    pub ruleset_version: Option<String>,
}

/// 托管规则详情
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ManagedRuleDetail {
    /// 托管规则Id。
    #[builder(into)]
    pub rule_id: Option<String>,
    /// 托管规则的防护级别。取值有： low：低风险，此规则风险较低，适用于非常严格控制环境下的访问场景，该等级规则可能造成较多的误报；
    /// medium：中风险，表示此条规则风险正常，适用较为严格的防护场景； high：高风险，表示此条规则风险较高，大多数场景不会产生误报；
    /// extreme：超高风险，表示此条规则风险极高，基本不会产生误报；
    #[builder(into)]
    pub risk_level: Option<String>,
    /// 规则描述。
    #[builder(into)]
    pub description: Option<String>,
    /// 规则标签。部分类型的规则不存在标签。
    #[builder(into)]
    pub tags: Option<Vec<String>>,
    /// 规则所属版本。
    #[builder(into)]
    pub rule_version: Option<String>,
}

/// 托管规则组配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ManagedRuleGroup {
    /// 托管规则的组名称，未指定配置的规则分组将按照默认配置处理，GroupId 的具体取值参考产品文档。
    #[builder(into)]
    pub group_id: Option<String>,
    /// 托管规则组的防护级别。取值有： loose：宽松，只包含超高风险规则，此时需配置Action，且RuleActions配置无效；
    /// normal：正常，包含超高风险和高风险规则，此时需配置Action，且RuleActions配置无效；
    /// strict：严格，包含超高风险、高风险和中风险规则，此时需配置Action，且RuleActions配置无效；
    /// extreme：超严格，包含超高风险、高风险、中风险和低风险规则，此时需配置Action，且RuleActions配置无效；
    /// custom：自定义，精细化策略，按单条规则配置处置方式，此时Action字段无效，使用RuleActions配置单条规则的精细化策略。
    #[builder(into)]
    pub sensitivity_level: Option<String>,
    /// 托管规则组的处置动作。SecurityAction 的 Name 取值支持： Deny：拦截，响应拦截页面； Monitor：观察，不处理请求记录安全事件到日志中；
    /// Disabled：未启用，不扫描请求跳过该规则。
    #[builder(into)]
    pub action: Option<SecurityAction>,
    /// 托管规则组下规则项的具体配置，仅在 SensitivityLevel 为 custom 时配置生效。
    #[builder(into)]
    pub rule_actions: Option<Vec<ManagedRuleAction>>,
    /// 托管规则组信息，仅出参。
    #[builder(into)]
    pub meta_data: Option<ManagedRuleGroupMeta>,
}

/// 托管规则组信息
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ManagedRuleGroupMeta {
    /// 托管规则组描述，仅出参。
    #[builder(into)]
    pub group_detail: Option<String>,
    /// 托管规则组名称，仅出参。
    #[builder(into)]
    pub group_name: Option<String>,
    /// 当前托管规则组下的所有子规则信息，仅出参。
    #[builder(into)]
    pub rule_details: Option<Vec<ManagedRuleDetail>>,
}

/// Web安全的托管规则
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ManagedRules {
    /// 托管规则是否开启。取值有： on：开启，所有托管规则按配置生效； off：关闭，所有托管规则不生效。
    #[builder(into)]
    pub enabled: Option<String>,
    /// 评估模式是否开启，仅在 Enabled 参数为 on 时有效。取值有： on：开启，表示所有托管规则以观察模式生效； off：关闭，表示所有托管规则以实际配置生效。
    #[builder(into)]
    pub detection_only: Option<String>,
    /// 深度分析配置选项，识别请求中的恶意行为（如：SQL 注入，XSS 攻击等），对恶意请求进行日志记录和拦截。
    #[builder(into)]
    pub semantic_analysis_rules: Option<SemanticAnalysisRules>,
    /// 托管规则自动更新选项。
    #[builder(into)]
    pub auto_update: Option<ManagedRuleAutoUpdate>,
    /// 托管规则组的配置。如果此结构传空数组或 GroupId 未包含在列表内将按照默认方式处理。
    #[builder(into)]
    pub managed_rule_groups: Option<Vec<ManagedRuleGroup>>,
    /// 高频扫描防护配置选项，当某一访客的请求频繁命中「配置为拦截」的托管规则时，在一段时间内封禁该访客所有请求。
    #[builder(into)]
    pub frequent_scanning_protection: Option<FrequentScanningProtection>,
}

/// 浏览器缓存 TTL 配置参数。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MaxAgeParameters {
    /// 遵循源站 Cache-Control 开关，取值有： on：遵循源站，忽略 CacheTime 时间设置； off：不遵循源站，使用 CacheTime 时间设置。
    #[builder(into)]
    pub follow_origin: Option<String>,
    /// 自定义缓存时间数值，单位为秒，取值：0～315360000。 注意：当 FollowOrigin 为 off 时，表示不遵循源站，使用 CacheTime 设置缓存时间，否则此字段不生效。
    #[builder(into)]
    pub cache_time: Option<i64>,
}

/// Bot 管理中校验的触发阈值。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MaxNewSessionTriggerConfig {
    /// 触发阈值统计的时间窗口，取值有： 5s：5 秒内； 10s：10 秒内； 15s：15 秒内； 30s：30 秒内； 60s：60 秒内； 5m：5 分钟内； 10m：10 分钟内；
    /// 30m：30 分钟内； 60m：60 分钟内。
    #[builder(into)]
    pub max_new_session_count_interval: Option<String>,
    /// 触发阈值统计的累计次数，取值范围 1 ~ 100000000。
    #[builder(into)]
    pub max_new_session_count_threshold: Option<i64>,
}

/// 正文传输最小速率阈值的具体配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MinimalRequestBodyTransferRate {
    /// 正文传输最小速率阈值，单位仅支持bps。
    #[builder(into)]
    pub minimal_avg_transfer_rate_threshold: Option<String>,
    /// 正文传输最小速率统计时间范围，取值有： 10s：10秒； 30s：30秒； 60s：60秒； 120s：120秒。
    #[builder(into)]
    pub counting_period: Option<String>,
    /// 正文传输最小速率阈值是否开启。取值有： on：开启； off：关闭。
    #[builder(into)]
    pub enabled: Option<String>,
}

/// 修改源站配置参数。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ModifyOriginParameters {
    /// 源站类型。取值有： IPDomain：IPV4、IPV6 或域名类型源站； OriginGroup：源站组类型源站； LoadBalance：负载均衡，该功能内测中，如需使用，请提工单；
    /// COS：腾讯云 COS 对象存储源站； AWSS3：支持 AWS S3 协议的所有对象存储源站。
    #[builder(into)]
    pub origin_type: Option<String>,
    /// 源站地址，根据 OriginType 的取值分为以下情况： 当 OriginType = IPDomain 时，该参数请填写 IPV4、IPV6 地址或域名； 当 OriginType =
    /// COS 时，该参数请填写 COS 桶的访问域名； 当 OriginType = AWSS3，该参数请填写 S3 桶的访问域名； 当 OriginType = OriginGroup
    /// 时，该参数请填写源站组 ID；当为出参的时候，如果引用了其它站点的源站组，格式为{源站组 ID}@{ZoneID}。例如：og-testorigin@zone-38moq1z10wwwy； 当
    /// OriginType = LoadBalance 时，该参数请填写负载均衡实例 ID，该功能当前仅白名单开放；当为出参的时候，如果引用了其它站点的负载均衡，格式为{负载均衡
    /// ID}@{ZoneID}。例如：lb-2rxpamcyqfzg@zone-38moq1z10wwwy。
    #[builder(into)]
    pub origin: Option<String>,
    /// 回源协议配置。当 OriginType 取值为 IPDomain、OriginGroup、LoadBalance 时该参数必填。取值有： http：使用 HTTP 协议； https：使用
    /// HTTPS 协议； follow：协议跟随。
    #[builder(into)]
    pub origin_protocol: Option<String>,
    /// HTTP 回源端口，取值范围 1～65535。当回源协议 OriginProtocol 为 http 或者 follow 时该参数必填。
    #[builder(into)]
    pub http_origin_port: Option<i64>,
    /// HTTPS 回源端口，取值范围 1～65535。当回源协议 OriginProtocol 为 https 或者 follow 时该参数必填。
    #[builder(into)]
    pub https_origin_port: Option<i64>,
    /// 指定是否允许访问私有对象存储源站，当源站类型 OriginType = COS 或 AWSS3 时该参数必填，取值有： on：使用私有鉴权； off：不使用私有鉴权。
    #[builder(into)]
    pub private_access: Option<String>,
    /// 私有鉴权使用参数，该参数仅当 OriginType = AWSS3 且 PrivateAccess = on 时会生效。
    #[builder(into)]
    pub private_parameters: Option<OriginPrivateParameters>,
}

/// 修改 HTTP 回源请求头配置参数。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ModifyRequestHeaderParameters {
    /// HTTP 头部设置规则列表。
    #[builder(into)]
    pub header_actions: Option<Vec<HeaderAction>>,
}

/// 修改 HTTP 节点响应头配置参数。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ModifyResponseHeaderParameters {
    /// HTTP 回源头部规则列表。
    #[builder(into)]
    pub header_actions: Option<Vec<HeaderAction>>,
}

/// HTTPS 双向认证。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MutualTLS {
    /// 双向认证配置开关，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub switch: Option<String>,
    /// 双向认证证书列表。 注意：MutualTLS 在 ModifyHostsCertificate 作为入参使用时，该参数传入对应证书的 CertId 即可。您可以前往 [SSL 证书列表](https://console.cloud.tencent.com/ssl) 查看
    /// CertId。
    #[builder(into)]
    pub cert_infos: Option<Vec<CertificateInfo>>,
}

/// 网络错误日志记录配置项。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct NetworkErrorLoggingParameters {
    /// 网络错误日志记录配置开关，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub switch: Option<String>,
}

/// 不缓存配置
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct NoCache {
    /// 不缓存配置开关，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub switch: Option<String>,
}

/// NS 接入，切换 DNS 服务器所需的信息。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct NsVerification {
    /// NS 接入时，分配给用户的 DNS 服务器地址，需要将域名的 NameServer 切换至该地址。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub name_servers: Vec<String>,
}

/// OCSP 装订配置参数。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct OCSPStaplingParameters {
    /// OCSP 装订配置开关，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub switch: Option<String>,
}

/// 离线缓存是否开启。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct OfflineCacheParameters {
    /// 离线缓存开关，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub switch: Option<String>,
}

/// 回源鉴权参数。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct OriginAuthenticationParameters {
    /// 回源鉴权请求属性。
    #[builder(into)]
    pub request_properties: Option<Vec<OriginAuthenticationRequestProperties>>,
}

/// 回源鉴权请求属性。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct OriginAuthenticationRequestProperties {
    /// 设置回源鉴权参数类型，取值有： QueryString：表示设置回源鉴权参数类型为查询字符串； Header：表示设置回源鉴权参数类型为请求头。
    pub r#type: Option<String>,
    /// 设置回源鉴权类型对应的参数名称。
    #[builder(into)]
    pub name: Option<String>,
    /// 设置回源鉴权类型对应的参数值。
    #[builder(into)]
    pub value: Option<String>,
}

/// HTTPS 源站证书校验的模式。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct OriginCertificateVerify {
    /// 源站证书校验模式。取值有： disable:禁用源站证书校验。 custom_ca:使用指定受信任 CA 证书校验。
    #[builder(into)]
    pub verification_mode: Option<String>,
    /// 指定受信任的 CA 证书列表，源站证书需要由该 CA 签发才能校验通过。 注意：仅当 VerificationMode 为 custom_ca 时，需要传入该参数，指定受信任的CA证书信息。
    /// OriginCertificateVerify 在 ModifyHostsCertificate 作为入参使用时，该参数传入对应证书的 CertId 即可。您可以前往 [SSL 证书列表](https://console.cloud.tencent.com/ssl) 查看
    /// CertId。
    #[builder(into)]
    pub custom_ca_certs: Option<Vec<CertificateInfo>>,
}

/// 对象存储源站私有鉴权参数。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct OriginPrivateParameters {
    /// 鉴权参数 Access Key ID。
    #[builder(into)]
    pub access_key_id: Option<String>,
    /// 鉴权参数 Secret Access Key。敏感字段，受 [`SecretString`] 保护。
    #[serde(serialize_with = "serialize_option_secret")]
    #[builder(into)]
    pub secret_access_key: Option<SecretString>,
    /// 鉴权版本。取值有： v2：v2版本； v4：v4版本。
    #[builder(into)]
    pub signature_version: Option<String>,
    /// 存储桶地域。
    #[builder(into)]
    pub region: Option<String>,
}

/// 回源 HTTPS 配置参数。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct OriginPullProtocolParameters {
    /// 回源协议配置，取值有： http：使用 HTTP 协议回源； https：使用 HTTPS 协议回源； follow：协议跟随。
    #[builder(into)]
    pub protocol: Option<String>,
}

/// 该结构体表示各种场景、模式下，用于验证用户对站点域名的归属权内容。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct OwnershipVerification {
    /// CNAME 、无域名接入时，使用 DNS 解析验证时所需的信息。详情参考 [站点/域名归属权验证 ](https://cloud.tencent.com/document/product/1552/70789#7af6ecf8-afca-4e35-8811-b5797ed1bde5)。
    pub dns_verification: Option<DnsVerification>,
    /// CNAME 、无域名接入时，使用文件验证时所需的信息。详情参考 [站点/域名归属权验证 ](https://cloud.tencent.com/document/product/1552/70789#7af6ecf8-afca-4e35-8811-b5797ed1bde5)。
    pub file_verification: Option<FileVerification>,
    /// NS 接入，切换 DNS 服务器所需的信息。详情参考 [修改 DNS 服务器](https://cloud.tencent.com/document/product/1552/90452)。
    pub ns_verification: Option<NsVerification>,
}

/// POST 请求上传文件流式传输最大限制。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PostMaxSizeParameters {
    /// 是否开启 POST 请求上传文件限制，单位为 Byte，平台默认为限制为 32 2 20 Byte，取值有： on：开启限制； off：关闭限制。
    #[builder(into)]
    pub switch: Option<String>,
    /// POST 请求上传文件流式传输最大限制，该字段仅在 Switch 为 on 时生效，取值在 1MB 和 800MB 之间，单位字节。
    #[builder(into)]
    pub max_size: Option<i64>,
}

/// 对象存储源站私有鉴权参数
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PrivateParameter {
    /// 私有鉴权参数名称，取值有： AccessKeyId：鉴权参数 Access Key ID； SecretAccessKey：鉴权参数 Secret Access Key；
    /// SignatureVersion：鉴权版本，v2 或者 v4； Region：存储桶地域。
    #[builder(into)]
    pub name: Option<String>,
    /// 私有鉴权参数值。
    #[builder(into)]
    pub value: Option<String>,
}

/// QUIC 配置项。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct QUICParameters {
    /// QUIC 配置开关，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub switch: Option<String>,
}

/// 查询条件
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct QueryCondition {
    /// 筛选条件的key。
    #[builder(into)]
    pub key: Option<String>,
    /// 查询条件操作符，操作类型有： equals: 等于； notEquals: 不等于； include: 包含； notInclude: 不包含; startWith: 开始的值是value；
    /// notStartWith: 不以value的值开始； endWith: 结尾是value值； notEndWith: 不以value的值结尾。
    #[builder(into)]
    pub operator: Option<String>,
    /// 筛选条件的值。
    #[builder(into)]
    pub value: Option<Vec<String>>,
}

/// 分片回源配置参数。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RangeOriginPullParameters {
    /// 分片回源开关，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub switch: Option<String>,
}

/// 速率限制的具体配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RateLimitingRule {
    /// 精准速率限制的 ID。 通过规则 ID 可支持不同的规则配置操作： 增加 新规则：ID 为空或不指定 ID 参数； 修改 已有规则：指定需要更新/修改的规则 ID； 删除
    /// 已有规则：RateLimitingRules 参数中，Rules 列表中未包含的已有规则将被删除。
    #[builder(into)]
    pub id: Option<String>,
    /// 精准速率限制的名称。
    #[builder(into)]
    pub name: Option<String>,
    /// 精准速率限制的具体内容，需符合表达式语法，详细规范参见 产品文档 。
    #[builder(into)]
    pub condition: Option<String>,
    /// 限速方式。在统计时间窗口 CountingPeriod 内，对满足特征 CountBy 的请求，支持配置以下限速方式： Block: 阻断访问源。当统计次数超过阈值
    /// MaxRequestThreshold 时，在 ActionDuration 时长内，对满足特征的所有后续请求执行 Action 处置； Throttle: 仅处置超额请求。当统计次数超过阈值
    /// MaxRequestThreshold 时，仅对超过阈值的请求执行 Action 处置，窗口结束后停止处置。此时，ActionDuration 参数将被忽略。 默认值为 Block。
    #[builder(into)]
    pub mode: Option<String>,
    /// 速率阈值请求特征的匹配方式， 当 Enabled 为 on 时，此字段必填。 当条件有多个时，将组合多个条件共同进行统计计算，条件最多不可超过5条。取值有： http.request.ip
    /// ：客户端 IP； http.request.xff_header_ip ：客户端 IP（优先匹配 XFF 头部）； http.request.uri.path ：请求的访问路径；
    /// http.request.cookies\['session'\] ：名称为 session 的 Cookie，其中 session 可替换为自己指定的参数；
    /// http.request.headers\['user-agent'\] ：名称为 user-agent 的 HTTP 头部，其中 user-agent 可替换为自己指定的参数；
    /// http.request.ja3 ：请求的 JA3 指纹； http.request.ja4 ：请求的 JA4 指纹； http.request.uri.query\['test'\]
    /// ：名称为 test 的 URL 查询参数，其中 test 可替换为自己指定的参数。
    #[builder(into)]
    pub count_by: Option<Vec<String>>,
    /// 精准速率限制在时间范围内的累计拦截次数，取值范围 1 ~ 100000。
    #[builder(into)]
    pub max_request_threshold: Option<i64>,
    /// 统计的时间窗口，取值有： 1s：1秒； 5s：5秒； 10s：10秒； 20s：20秒； 30s：30秒； 40s：40秒； 50s：50秒； 1m：1分钟； 2m：2分钟； 5m：5分钟；
    /// 10m：10分钟； 1h：1小时。
    #[builder(into)]
    pub counting_period: Option<String>,
    /// Action 动作的持续时长，单位仅支持： s：秒，取值 1 ~ 120； m：分钟，取值 1 ~ 120； h：小时，取值 1 ~ 48； d：天，取值 1 ~ 30。 当 Mode 为
    /// Throttle 时，此参数将被忽略，不会生效。
    #[builder(into)]
    pub action_duration: Option<String>,
    /// 精准速率限制的处置方式。SecurityAction.Name 取值范围如下： Allow：放行，其中 AllowActionParameters 支持 MinDelayTime 和
    /// MaxDelayTime 配置； Deny：拦截，其中 DenyActionParameters 中支持 ReturnCustomPage 和 Stall 配置； Monitor：观察；
    /// Challenge：挑战，其中 ChallengeActionParameters.ChallengeOption 支持 JSChallenge 和 ManagedChallenge；
    /// Redirect：重定向至URL。
    #[builder(into)]
    pub action: Option<SecurityAction>,
    /// 精准速率限制的优先级，范围是 0 ~ 100，默认为 0。
    #[builder(into)]
    pub priority: Option<i64>,
    /// 精准速率限制规则是否开启。取值有： on：开启； off：关闭。
    #[builder(into)]
    pub enabled: Option<String>,
}

/// 精准速率限制的配置
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RateLimitingRules {
    /// 精准速率限制的定义列表。使用 ModifySecurityPolicy 修改 Web 防护配置时: 若未指定 Rules 参数，或 Rules 参数长度为零：清空所有精准速率限制配置。 若
    /// SecurityPolicy 参数中，未指定 RateLimitingRules 参数值：保持已有自定义规则配置，不做修改。
    #[builder(into)]
    pub rules: Option<Vec<RateLimitingRule>>,
}

/// 安全执行动作为重定向时的附加参数。 该参数用于指定在命中安全规则并执行重定向动作时，系统所采取的附加处置动作。
/// 不同处置动作由不同且固定的参数组合进行配置，系统将根据所配置的参数组合判定实际生效的处置动作类型。
/// 在同一次重定向执行过程中，仅允许配置并生效一种处置动作，多个处置动作对应的参数组合不可同时出现，否则视为非法配置。 RedirectActionParameters 支持以下附加处置动作：
/// 重定向：将客户端请求重定向至指的目标 URL 。对应参数 URL。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RedirectActionParameters {
    /// 重定向的URL。
    #[builder(into)]
    pub url: Option<String>,
}

/// 正文传输超时时长的具体配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RequestBodyTransferTimeout {
    /// 正文传输超时时长，取值 5 ~ 120，单位仅支持秒（s）。
    #[builder(into)]
    pub idle_timeout: Option<String>,
    /// 正文传输超时时长是否开启。取值有： on：开启； off：关闭。
    #[builder(into)]
    pub enabled: Option<String>,
}

/// 例外规则中的跳过字段配置
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RequestFieldsForException {
    /// 跳过的具体字段。取值支持： body.json：JSON 请求内容；此时 Condition 支持 key、value, TargetField 支持 key、value，例如 {
    /// "Scope": "body.json", "Condition": "", "TargetField": "key" }，表示 JSON 请求内容所有参数跳过 WAF 扫描；
    /// cookie：Cookie；此时 Condition 支持 key、value, TargetField 支持 key、value，例如 { "Scope": "cookie",
    /// "Condition": "${key} in \['account-id'\] and ${value} like \['prefix-*'\]", "TargetField":
    /// "value" }，表示 Cookie 参数名称等于account-id 并且参数值通配符匹配 prefix-* 跳过 WAF 扫描； header：HTTP 头部参数；此时
    /// Condition 支持 key、value, TargetField 支持 key、value，例如 { "Scope": "header", "Condition": "${key}
    /// like \['x-auth-*'\]", "TargetField": "value" }，表示 header 参数名称通配符匹配 x-auth-* 跳过 WAF 扫描；
    /// uri.query：URL 编码内容/查询参数；此时 Condition 支持 key、value, TargetField 支持 key、value，例如 { "Scope":
    /// "uri.query", "Condition": "${key} in \['action'\] and ${value} in \['upload', 'delete'\]",
    /// "TargetField": "value" }，表示 URL 编码内容/查询参数的参数名称等于 action 并且参数值等于 upload 或 delete 跳过 WAF 扫描；
    /// uri：请求路径URI；此时 Condition 必须为空， TargetField 支持 query、path、fullpath，例如 { "Scope": "uri",
    /// "Condition": "", "TargetField": "query" }，表示请求路径 URI 仅查询参数跳过 WAF 扫描； body：请求正文内容。此时 Condition
    /// 必须为空， TargetField 支持 fullbody、multipart，例如 { "Scope": "body", "Condition": "", "TargetField":
    /// "fullbody" }，表示请求正文内容为完整请求正文跳过 WAF 扫描；
    #[builder(into)]
    pub scope: Option<String>,
    /// 跳过的具体字段的表达式，需要符合表达式语法。 Condition 支持表达式配置语法： 按规则的匹配条件表达式语法编写，支持引用 key、value。 支持 in、like 操作符，以及
    /// and 逻辑组合。 例如： ${key} in \['x-trace-id'\]：参数名称等于x-trace-id。 ${key} in \['x-trace-id'\] and
    /// ${value} like \['Bearer *'\]：参数名称等于x-trace-id并且参数值通配符匹配Bearer *。
    #[builder(into)]
    pub condition: Option<String>,
    /// Scope 参数使用不同取值时，TargetField 表达式中支持的值如下： body.json：支持 key、value cookie：支持 key、value header：支持
    /// key、value uri.query：支持 key、value uri：支持 path、query、fullpath body：支持 fullbody、multipart
    #[builder(into)]
    pub target_field: Option<String>,
}

/// 单连接下载限速配置参数。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ResponseSpeedLimitParameters {
    /// 下载限速模式，取值有： LimitUponDownload：全过程下载限速； LimitAfterSpecificBytesDownloaded：全速下载特定字节后开始限速；
    /// LimitAfterSpecificSecondsDownloaded：全速下载特定时间后开始限速。
    #[builder(into)]
    pub mode: Option<String>,
    /// 限速值，指定限速大小，填写含单位的数值或变量。当前支持单位有：KB/s。
    #[builder(into)]
    pub max_speed: Option<String>,
    /// 限速开始值，可以为下载大小或指定时长，填写含单位的数值或变量，指定下载大小或指定时长。 – 当Mode 取值为 LimitAfterSpecificBytesDownloaded
    /// 时，单位取值有： KB； – 当Mode 取值为 LimitAfterSpecificSecondsDownloaded 时，单位取值有： s。
    #[builder(into)]
    pub start_at: Option<String>,
}

/// 子规则分支。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RuleBranch {
    /// [匹配条件](https://cloud.tencent.com/document/product/1552/90438#33f65828-c6c6-4b66-a011-25a20b548d5d)。
    #[builder(into)]
    pub condition: Option<String>,
    /// [操作](https://cloud.tencent.com/document/product/1552/90438#c7bd7e02-9247-4a72-b0e4-11c27cadb198)。 注意：Actions 和 SubRules 不可同时为空。
    #[builder(into)]
    pub actions: Option<Vec<RuleEngineAction>>,
    /// 子规则列表。此列表中时存在多条规则，按照从上往下的顺序依次执行。 注意：SubRules 和 Actions 不可同时为空。且当前只支持填写一层 SubRules。
    #[builder(into)]
    pub sub_rules: Option<Vec<RuleEngineSubRule>>,
}

/// 规则引擎条件参数
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RuleCondition {
    /// 运算符，取值有： equal: 等于； notequal: 不等于； exist: 存在； notexist: 不存在。
    #[builder(into)]
    pub operator: Option<String>,
    /// 匹配类型，取值有： filename：文件名； extension：文件后缀； host：HOST； full_url：URL Full，当前站点下完整 URL 路径，必须包含 HTTP
    /// 协议，Host 和 路径； url：URL Path，当前站点下 URL 路径的请求； client_country：客户端国家/地区； query_string：查询字符串，当前站点下请求
    /// URL 的查询字符串； request_header：HTTP 请求头部。 client_ip：客户端 IP。 request_protocol：请求协议。
    /// request_method：HTTP 请求方法。
    #[builder(into)]
    pub target: Option<String>,
    /// 对应匹配类型的参数值，仅在匹配类型为查询字符串或HTTP请求头并且运算符取值为存在或不存在时允许传空数组，对应匹配类型有： 文件后缀：jpg、txt 等文件后缀； 文件名称：例如
    /// foo.jpg 中的 foo； 全部（站点任意请求）：all； HOST：当前站点下的 host ，例如www.maxx55.com； URL Path：当前站点下 URL
    /// 路径的请求，例如：/example； URL Full：当前站点下完整 URL 请求，必须包含 HTTP 协议，Host 和 路径，例如：<https://www.maxx55.cn/example>； 客户端国家/地区：符合 ISO3166
    /// 标准的国家/地区标识； 查询字符串: 当前站点下 URL 请求中查询字符串的参数值，例如 lang=cn&version=1 中的 cn 和 1； HTTP 请求头: HTTP
    /// 请求头部字段值，例如 Accept-Language:zh-CN,zh;q=0.9中的zh-CN,zh;q=0.9 ； 客户端 IP: 当前请求携带的客户端请求 IP，支持
    /// IPv4/IPv6, 支持 IP 段； 请求协议: 当前请求的协议，取值范围为：HTTP、HTTPS； HTTP 请求方法:
    /// 当前请求的方法，取值范围为：GET、HEAD、POST、PUT、DELETE、TRACE、CONNECT、OPTIONS、PATCH、COPY、LOCK、MKCOL、MOVE、PROPFIND、PROPPATCH、UNLOCK。
    #[builder(into)]
    pub values: Option<Vec<String>>,
    /// 是否忽略参数值的大小写，默认值为 false。
    #[builder(into)]
    pub ignore_case: Option<bool>,
    /// 对应匹配类型的参数名称，在 Target 值为以下取值时有效，有效时值不能为空： query_string（查询字符串）:
    /// 当前站点下URL请求中查询字符串的参数名称，例如lang=cn&version=1中的lang和version； request_header（HTTP 请求头）:
    /// HTTP请求头部字段名，例如Accept-Language:zh-CN,zh;q=0.9中的Accept-Language。
    #[builder(into)]
    pub name: Option<String>,
}

/// 规则引擎操作。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RuleEngineAction {
    /// 操作名称。名称需要与参数结构体对应，例如 Name=Cache，则 CacheParameters 必填。 Cache：节点缓存 TTL； CacheKey：自定义 Cache Key；
    /// CachePrefresh：缓存预刷新； AccessURLRedirect：访问 URL 重定向； UpstreamURLRewrite：回源 URL 重写； QUIC：QUIC；
    /// WebSocket：WebSocket； Authentication：Token 鉴权； MaxAge：浏览器缓存 TTL； StatusCodeCache：状态码缓存 TTL；
    /// OfflineCache：离线缓存； SmartRouting：智能加速； AdvancedOriginRouting：高级回源优化； RangeOriginPull：分片回源 ；
    /// UpstreamHTTP2：HTTP2 回源； HostHeader：Host Header 重写； ForceRedirectHTTPS：访问协议强制 HTTPS 跳转配置；
    /// OriginPullProtocol：回源 HTTPS； Compression：智能压缩配置； HSTS：HSTS； ClientIPHeader：存储客户端请求 IP 的头部信息配置；
    /// OCSPStapling：OCSP 装订； HTTP2：HTTP2 接入； PostMaxSize：POST 请求上传文件流式传输最大限制配置；
    /// ClientIPCountry：回源时携带客户端 IP 所属地域信息； UpstreamFollowRedirect：回源跟随重定向参数配置； UpstreamRequest：回源请求参数；
    /// Shield：源站卸载配置； TLSConfig：SSL/TLS 安全； ModifyOrigin：修改源站； SiteFailover：源站故障转移；
    /// HTTPUpstreamTimeout：七层回源超时配置； HttpResponse：HTTP 应答； ErrorPage：自定义错误页面； ModifyResponseHeader：修改
    /// HTTP 节点响应头； ModifyRequestHeader：修改 HTTP 节点请求头； ResponseSpeedLimit：单连接下载限速；
    /// SetContentIdentifier：设置内容标识符； Vary：Vary 特性配置； ContentCompression：内容压缩配置；
    /// OriginAuthentication：回源鉴权配置； CustomAction：定制配置。
    #[builder(into)]
    pub name: Option<String>,
    /// 节点缓存 TTL 配置参数，当 Name 取值为 Cache 时，该参数必填。
    #[builder(into)]
    pub cache_parameters: Option<CacheParameters>,
    /// 自定义 Cache Key 配置参数，当 Name 取值为 CacheKey 时，该参数必填。
    #[builder(into)]
    pub cache_key_parameters: Option<CacheKeyParameters>,
    /// 缓存预刷新配置参数，当 Name 取值为 CachePrefresh 时，该参数必填。
    #[builder(into)]
    pub cache_prefresh_parameters: Option<CachePrefreshParameters>,
    /// 访问 URL 重定向配置参数，当 Name 取值为 AccessURLRedirect 时，该参数必填。
    #[builder(into)]
    pub access_url_redirect_parameters: Option<AccessURLRedirectParameters>,
    /// 回源 URL 重写配置参数，当 Name 取值为 UpstreamURLRewrite 时，该参数必填。
    #[builder(into)]
    pub upstream_url_rewrite_parameters: Option<UpstreamURLRewriteParameters>,
    /// QUIC 配置参数，当 Name 取值为 QUIC 时，该参数必填。
    #[builder(into)]
    pub quic_parameters: Option<QUICParameters>,
    /// WebSocket 配置参数，当 Name 取值为 WebSocket 时，该参数必填。
    #[builder(into)]
    pub web_socket_parameters: Option<WebSocketParameters>,
    /// Token 鉴权配置参数，当 Name 取值为 Authentication 时，该参数必填。
    #[builder(into)]
    pub authentication_parameters: Option<AuthenticationParameters>,
    /// 浏览器缓存 TTL 配置参数，当 Name 取值为 MaxAge 时，该参数必填。
    #[builder(into)]
    pub max_age_parameters: Option<MaxAgeParameters>,
    /// 状态码缓存 TTL 配置参数，当 Name 取值为 StatusCodeCache 时，该参数必填。
    #[builder(into)]
    pub status_code_cache_parameters: Option<StatusCodeCacheParameters>,
    /// 离线缓存配置参数，当 Name 取值为 OfflineCache 时，该参数必填。
    #[builder(into)]
    pub offline_cache_parameters: Option<OfflineCacheParameters>,
    /// 智能加速配置参数，当 Name 取值为 SmartRouting 时，该参数必填。
    #[builder(into)]
    pub smart_routing_parameters: Option<SmartRoutingParameters>,
    /// 高级回源优化配置参数，当 Name 取值为 AdvancedOriginRouting 时，该参数必填。
    #[builder(into)]
    pub advanced_origin_routing_parameters: Option<AdvancedOriginRoutingParameters>,
    /// 分片回源配置参数，当 Name 取值为 RangeOriginPull 时，该参数必填。
    #[builder(into)]
    pub range_origin_pull_parameters: Option<RangeOriginPullParameters>,
    /// HTTP2 回源配置参数，当 Name 取值为 UpstreamHTTP2 时，该参数必填。
    #[builder(into)]
    pub upstream_http2_parameters: Option<UpstreamHTTP2Parameters>,
    /// Host Header 重写配置参数，当 Name 取值为 HostHeader 时，该参数必填。
    #[builder(into)]
    pub host_header_parameters: Option<HostHeaderParameters>,
    /// 访问协议强制 HTTPS 跳转配置，当 Name 取值为 ForceRedirectHTTPS 时，该参数必填。
    #[builder(into)]
    pub force_redirect_https_parameters: Option<ForceRedirectHTTPSParameters>,
    /// 回源 HTTPS 配置参数，当 Name 取值为 OriginPullProtocol 时，该参数必填。
    #[builder(into)]
    pub origin_pull_protocol_parameters: Option<OriginPullProtocolParameters>,
    /// 智能压缩配置，当 Name 取值为 Compression 时，该参数必填。
    #[builder(into)]
    pub compression_parameters: Option<CompressionParameters>,
    /// HSTS 配置参数，当 Name 取值为 HSTS 时，该参数必填。
    #[builder(into)]
    pub hsts_parameters: Option<HSTSParameters>,
    /// 存储客户端请求 IP 的头部信息配置，当 Name 取值为 ClientIPHeader 时，该参数必填。
    #[builder(into)]
    pub client_ip_header_parameters: Option<ClientIPHeaderParameters>,
    /// OCSP 装订配置参数，当 Name 取值为 OCSPStapling 时，该参数必填。
    #[builder(into)]
    pub ocsp_stapling_parameters: Option<OCSPStaplingParameters>,
    /// HTTP2 接入配置参数，当 Name 取值为 HTTP2 时，该参数必填。
    #[builder(into)]
    pub http2_parameters: Option<HTTP2Parameters>,
    /// POST 请求上传文件流式传输最大限制配置，当 Name 取值为 PostMaxSize 时，该参数必填。
    #[builder(into)]
    pub post_max_size_parameters: Option<PostMaxSizeParameters>,
    /// 回源时携带客户端 IP 所属地域信息配置参数，当 Name 取值为 ClientIPCountry 时，该参数必填。
    #[builder(into)]
    pub client_ip_country_parameters: Option<ClientIPCountryParameters>,
    /// 回源跟随重定向参数配置，当 Name 取值为 UpstreamFollowRedirect 时，该参数必填。
    #[builder(into)]
    pub upstream_follow_redirect_parameters: Option<UpstreamFollowRedirectParameters>,
    /// 回源请求参数配置参数，当 Name 取值为 UpstreamRequest 时，该参数必填。
    #[builder(into)]
    pub upstream_request_parameters: Option<UpstreamRequestParameters>,
    /// 源站卸载配置参数，当 Name 取值为 Shield 时，该参数必填。
    #[builder(into)]
    pub shield_parameters: Option<ShieldParameters>,
    /// SSL/TLS 安全配置参数，当 Name 取值为 TLSConfig 时，该参数必填。
    #[builder(into)]
    pub tls_config_parameters: Option<TLSConfigParameters>,
    /// 修改源站配置参数，当 Name 取值为 ModifyOrigin 时，该参数必填。
    #[builder(into)]
    pub modify_origin_parameters: Option<ModifyOriginParameters>,
    /// 源站故障转移配置参数，当 Name 取值为 SiteFailover 时，该参数必填。
    #[builder(into)]
    pub site_failover_parameters: Option<SiteFailoverParameters>,
    /// 七层回源超时配置，当 Name 取值为 HTTPUpstreamTimeout 时，该参数必填。
    #[builder(into)]
    pub http_upstream_timeout_parameters: Option<HTTPUpstreamTimeoutParameters>,
    /// HTTP 应答配置参数，当 Name 取值为 HttpResponse 时，该参数必填。
    #[builder(into)]
    pub http_response_parameters: Option<HTTPResponseParameters>,
    /// 自定义错误页面配置参数，当 Name 取值为 ErrorPage 时，该参数必填。
    #[builder(into)]
    pub error_page_parameters: Option<ErrorPageParameters>,
    /// 修改 HTTP 节点响应头配置参数，当 Name 取值为 ModifyResponseHeader 时，该参数必填。
    #[builder(into)]
    pub modify_response_header_parameters: Option<ModifyResponseHeaderParameters>,
    /// 修改 HTTP 节点请求头配置参数，当 Name 取值为 ModifyRequestHeader 时，该参数必填。
    #[builder(into)]
    pub modify_request_header_parameters: Option<ModifyRequestHeaderParameters>,
    /// 单连接下载限速配置参数，当 Name 取值为 ResponseSpeedLimit 时，该参数必填。
    #[builder(into)]
    pub response_speed_limit_parameters: Option<ResponseSpeedLimitParameters>,
    /// 内容标识配置参数，当 Name 取值为 SetContentIdentifier 时，该参数必填。
    #[builder(into)]
    pub set_content_identifier_parameters: Option<SetContentIdentifierParameters>,
    /// Vary 特性配置参数，当 Name 取值为 Vary 时，该参数必填。
    #[builder(into)]
    pub vary_parameters: Option<VaryParameters>,
    /// 内容压缩配置参数，当 Name 取值为 ContentCompression 时，该参数必填。该参数为白名单功能，如有需要，请联系腾讯云工程师处理。
    #[builder(into)]
    pub content_compression_parameters: Option<ContentCompressionParameters>,
    /// 回源鉴权配置参数，当 Name 取值为 OriginAuthentication 时，该参数必填。该参数为白名单功能，如有需要，请联系腾讯云工程师处理。
    #[builder(into)]
    pub origin_authentication_parameters: Option<OriginAuthenticationParameters>,
    /// 定制配置操作参数，当 Name 取值为 CustomAction 时，该参数必填。 您可以通过 DescribeAvailableCustomActionsForRuleEngine
    /// 接口的返回值 CustomActionSet 获取您当前支持的定制配置项列表。
    #[builder(into)]
    pub custom_action_parameters: Option<CustomActionParameters>,
}

/// 子规则。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RuleEngineSubRule {
    /// 子规则分支
    #[builder(into)]
    pub branches: Option<Vec<RuleBranch>>,
    /// 规则注释。
    #[builder(into)]
    pub description: Option<Vec<String>>,
}

/// 搜索引擎规则配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SearchEngineBots {
    /// 来自搜索引擎爬虫的请求的执行动作。 SecurityAction 的 Name 取值支持： Deny：拦截； Monitor：观察； Disabled：未启用，不启用指定规则；
    /// Challenge：挑战，其中 ChallengeActionParameters 中的 ChallengeOption 支持 JSChallenge 和 ManagedChallenge；
    /// Allow：放行（待废弃）。
    #[builder(into)]
    pub base_action: Option<SecurityAction>,
    /// 指定搜索引擎爬虫请求的处置方式。
    #[builder(into)]
    pub bot_management_action_overrides: Option<Vec<BotManagementActionOverrides>>,
}

/// 安全的执行动作
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SecurityAction {
    /// 安全执行的具体动作。取值有： Deny：拦截，阻止请求访问站点资源； Monitor：观察，仅记录日志； Redirect：重定向至 URL； Disabled：未启用，不启用指定规则；
    /// Allow：放行， 跳过当前安全模块剩余规则。当配置 AllowActionParameters 参数时延迟响应； Challenge：挑战，响应挑战内容； BlockIP：待废弃，IP
    /// 封禁； ReturnCustomPage：待废弃，使用指定页面拦截； JSChallenge：待废弃，JavaScript 挑战； ManagedChallenge：待废弃，托管挑战。
    #[builder(into)]
    pub name: Option<String>,
    /// 当 Name 为 Deny 时的附加参数。
    #[builder(into)]
    pub deny_action_parameters: Option<DenyActionParameters>,
    /// 当 Name 为 Redirect 时的附加参数。
    #[builder(into)]
    pub redirect_action_parameters: Option<RedirectActionParameters>,
    /// 当 Name 为 Allow 时的附加参数。
    #[builder(into)]
    pub allow_action_parameters: Option<AllowActionParameters>,
    /// 当 Name 为 Challenge 时的附加参数。
    #[builder(into)]
    pub challenge_action_parameters: Option<ChallengeActionParameters>,
}

/// 回源请求携带安全头部配置，配置生效后将携带对应 keyname 的请求头部回源。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SecurityHeadersToOrigin {
    /// Bot 标识信息回源头部配置。 枚举值： EO-Bot-Botnet-ID： 基于 Bot 请求特征生成的识别标识。
    #[builder(into)]
    pub bot_identification_headers: Option<Vec<String>>,
    /// 高级 Bot 管理模块识别结果回源头部配置。 枚举值： EO-Bot-Client-Attestation： 高级 Bot 管理 – 客户端认证模块认证票据校验结果；
    /// EO-Bot-Client-Risk： 高级 Bot 管理 – 客户端认证模块设备风险评估结果； EO-Bot-Intelligence： 高级 Bot 管理 – Bot
    /// 智能分析模块识别结果； EO-Bot-IP-Reputation： 高级 Bot 管理 – 客户端画像分析识别结果； EO-Bot-Known-Tool： 高级 Bot 管理 – 基础特征管理
    /// – UA 特征规则模块识别结果； EO-Bot-Search-Engine： 高级 Bot 管理 – 基础特征管理 – 搜索引擎规则模块识别结果； EO-Bot-Source-IDC： 高级
    /// Bot 管理 – 基础特征管理 – IDC 规则模块识别结果； EO-Bot-User-Risk： 高级 Bot 管理 – 客户端认证模块账号风险评估结果。
    #[builder(into)]
    pub bot_management_headers: Option<Vec<String>>,
    /// 客户端指纹信息回源头部配置。 枚举值： EO-Bot-Fingerprint： 客户端指纹信息。
    #[builder(into)]
    pub client_fingerprint_headers: Option<Vec<String>>,
}

/// 安全策略配置
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SecurityPolicy {
    /// 自定义规则配置。
    #[builder(into)]
    pub custom_rules: Option<CustomRules>,
    /// 托管规则配置。
    #[builder(into)]
    pub managed_rules: Option<ManagedRules>,
    /// HTTP DDOS 防护配置。
    #[builder(into)]
    #[serde(rename = "HttpDDoSProtection")]
    pub http_ddos_protection: Option<HttpDDoSProtection>,
    /// 速率限制规则配置。
    #[builder(into)]
    pub rate_limiting_rules: Option<RateLimitingRules>,
    /// 例外规则配置。
    #[builder(into)]
    pub exception_rules: Option<ExceptionRules>,
    /// Bot 管理配置。
    #[builder(into)]
    pub bot_management: Option<BotManagement>,
    /// 基础 Bot 管理配置。
    #[builder(into)]
    pub bot_management_lite: Option<BotManagementLite>,
    /// 默认拦截动作配置。
    #[builder(into)]
    pub default_deny_security_action_parameters: Option<DefaultDenySecurityActionParameters>,
    /// 回源请求携带安全头部配置，配置生效后将携带对应 keyname 的请求头部回源。
    #[builder(into)]
    pub security_headers_to_origin: Option<SecurityHeadersToOrigin>,
}

/// 按权重分配的 SecurityAction。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SecurityWeightedAction {
    /// Bot 自定义规则的处置方式。取值有： Allow：放行，其中 AllowActionParameters 支持 MinDelayTime 和 MaxDelayTime 配置；
    /// Deny：拦截，其中 DenyActionParameters 中支持 BlockIp、ReturnCustomPage 和 Stall 配置； Monitor：观察；
    /// Challenge：挑战，其中 ChallengeActionParameters.ChallengeOption 支持 JSChallenge 和 ManagedChallenge；
    /// Redirect：重定向至URL。
    #[builder(into)]
    pub security_action: Option<SecurityAction>,
    /// 当前 SecurityAction 的权重，仅支持 10 ~ 100 且必须为 10 的倍数，其中 Weight 参数全部相加须等于 100。
    #[builder(into)]
    pub weight: Option<i64>,
}

/// 深度分析配置选项。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SemanticAnalysisRules {
    /// 深度分析规则是否开启。取值有： on：开启，深度分析规则生效； off：关闭，深度分析规则不生效。
    #[builder(into)]
    pub enabled: Option<String>,
    /// 深度分析下规则项的具体配置。
    #[builder(into)]
    pub rule_actions: Option<Vec<ManagedRuleAction>>,
    /// 深度分析配置信息，仅出参使用。
    #[builder(into)]
    pub meta_data: Option<ManagedRuleGroupMeta>,
}

/// https 服务端证书配置
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ServerCertInfo {
    /// 服务器证书 ID。来源于 SSL 侧，您可以前往 [SSL 证书列表](https://console.cloud.tencent.com/ssl) 查看 CertId。
    #[builder(into)]
    pub cert_id: Option<String>,
    /// 证书备注名。
    #[builder(into)]
    pub alias: Option<String>,
    /// 证书类型，取值有： default：默认证书； upload：用户上传； managed：腾讯云托管。
    pub r#type: Option<String>,
    /// 证书过期时间。
    #[builder(into)]
    pub expire_time: Option<String>,
    /// 证书部署时间。
    #[builder(into)]
    pub deploy_time: Option<String>,
    /// 签名算法。
    #[builder(into)]
    pub sign_algo: Option<String>,
    /// 证书归属域名名称。
    #[builder(into)]
    pub common_name: Option<String>,
}

/// 会话速率和周期特征校验配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SessionRateControl {
    /// 会话速率和周期特征校验配置是否开启。取值有： on：启用 off：关闭
    #[builder(into)]
    pub enabled: Option<String>,
    /// 会话速率和周期特征校验高风险的执行动作。 SecurityAction 的 Name 取值支持： Deny：拦截，其中 DenyActionParameters 中支持 Stall 配置；
    /// Monitor：观察； Allow：等待后响应，其中 AllowActionParameters 需要 MinDelayTime 和 MaxDelayTime 配置。
    #[builder(into)]
    pub high_rate_session_action: Option<SecurityAction>,
    /// 会话速率和周期特征校验中风险的执行动作。 SecurityAction 的 Name 取值支持： Deny：拦截，其中 DenyActionParameters 中支持 Stall 配置；
    /// Monitor：观察； Allow：等待后响应，其中 AllowActionParameters 需要 MinDelayTime 和 MaxDelayTime 配置。
    #[builder(into)]
    pub mid_rate_session_action: Option<SecurityAction>,
    /// 会话速率和周期特征校验低风险的执行动作。 SecurityAction 的 Name 取值支持： Deny：拦截，其中 DenyActionParameters 中支持 Stall 配置；
    /// Monitor：观察； Allow：等待后响应，其中 AllowActionParameters 需要 MinDelayTime 和 MaxDelayTime 配置。
    #[builder(into)]
    pub low_rate_session_action: Option<SecurityAction>,
}

/// 内容标识配置参数。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SetContentIdentifierParameters {
    /// 内容标识id
    #[builder(into)]
    pub content_identifier: Option<String>,
}

/// 自定义变量设置参数。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SetParameters {
    /// 自定义变量名称。自定义变量必须先被定义才可进行运算。
    #[builder(into)]
    pub name: Option<String>,
    /// 自定义变量赋值。支持使用常量字符串、变量以及公式，不支持中文。长度不能超过 1000 个字符。
    #[builder(into)]
    pub value: Option<String>,
}

/// 源站卸载配置参数。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ShieldParameters {
    /// 源站卸载空间 ID。
    #[builder(into)]
    pub shield_space_id: Option<String>,
}

/// 源站故障转移 配置参数内部结构。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SiteFailover {
    /// 源站故障转移类型。取值有： FailoverToHost:回源到指定 IP/域名； FailoverToCOS:回源到腾讯云 COS；
    /// FailoverToS3CompatibleObjectStorage:回源到 S3 兼容； FailoverRedirectToURL :重定向至指定 URL；
    /// FailoverCustomResponsePage:使用自定义响应页面。
    #[builder(into)]
    pub mode: Option<String>,
    /// 源站地址，根据 Mode 的取值分为以下情况： 当 Mode = FailoverToHost 时，该参数请填写 IPV4、IPV6 地址或域名； 当 Mode = FailoverToCOS
    /// 时，该参数请填写 COS 桶的访问域名； 当 Mode = FailoverToS3CompatibleObjectStorage，该参数请填写 S3 桶的访问域名。
    #[builder(into)]
    pub origin: Option<String>,
    /// 回源协议配置。当 Mode 取值为 FailoverToHost 时该参数必填。取值有： http：使用 HTTP 协议； https：使用 HTTPS 协议； follow：协议跟随。
    #[builder(into)]
    pub origin_protocol: Option<String>,
    /// HTTP 回源端口，取值范围 1～65535。当回源协议 OriginProtocol 为 http 或者 follow 时该参数必填。
    #[builder(into)]
    pub http_origin_port: Option<i64>,
    /// HTTPS 回源端口，取值范围 1～65535。当回源协议 OriginProtocol 为 https 或者 follow 时该参数必填。
    #[builder(into)]
    pub https_origin_port: Option<i64>,
    /// 回源Host Header 重写配置，
    #[builder(into)]
    pub upstream_host_header: Option<HostHeaderParameters>,
    /// 回源 URL 重写配置。
    #[builder(into)]
    pub upstream_url_rewrite: Option<UpstreamURLRewriteParameters>,
    /// 回源请求参数配置。
    #[builder(into)]
    pub upstream_request_parameters: Option<UpstreamRequestParameters>,
    /// HTTP2 回源配置参数。
    #[builder(into)]
    pub upstream_http2_parameters: Option<UpstreamHTTP2Parameters>,
    /// 指定是否允许访问私有对象存储源站，当源站类型 Mode = FailoverToCOS 或 FailoverToS3CompatibleObjectStorage 时该参数必填，取值有：
    /// on：使用私有鉴权； off：不使用私有鉴权。
    #[builder(into)]
    pub private_access: Option<String>,
    /// 私有鉴权使用参数，该参数仅当 Mode = FailoverToS3CompatibleObjectStorage 且 PrivateAccess = on 时会生效。
    #[builder(into)]
    pub private_parameters: Option<OriginPrivateParameters>,
    /// 重定向目标 URL。当 Mode 取值为 FailoverRedirectToURL 时该参数必填。
    #[builder(into)]
    pub redirect_url: Option<String>,
    /// 响应页面 ID。当 Mode 取值为 FailoverCustomResponsePage 时该参数必填。
    #[builder(into)]
    pub response_page_id: Option<String>,
    /// 响应状态码。当 Mode 取值为 FailoverRedirectToURL 或 FailoverCustomResponsePage 时该参数必填。取值有： 当 Mode =
    /// FailoverRedirectToURL 时，该参数取值为 301、302、303、307、308 之一； 当 Mode = FailoverCustomResponsePage
    /// 时，该参数取值为 400、403、404、405、414、416、451、500、501、502、503、504 之一。
    #[builder(into)]
    pub status_code: Option<i64>,
}

/// 源站故障转移配置参数。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SiteFailoverParameters {
    /// 源站故障转移条件状态码。当源站返回的响应状态码命中本字段返回时，才会按照SiteFailoverParams执行源站转移。该参数取值为 4xx、5xx 之一。
    #[builder(into)]
    pub site_failover_status_codes: Option<Vec<i64>>,
    /// 源站故障转移配置参数列表。最小长度为1，最大长度为2。
    #[builder(into)]
    pub site_failover_params: Option<Vec<SiteFailover>>,
}

/// 慢速攻击防护的具体配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SlowAttackDefense {
    /// 慢速攻击防护是否开启。取值有： on：开启； off：关闭。
    #[builder(into)]
    pub enabled: Option<String>,
    /// 慢速攻击防护的规则 ID，仅作为出参返回。
    #[builder(into)]
    pub id: Option<String>,
    /// 慢速攻击防护的处置方式，当 Enabled 为 on 时，此字段必填。SecurityAction 的 Name 取值支持： Monitor：观察； Deny：拦截；
    #[builder(into)]
    pub action: Option<SecurityAction>,
    /// 正文传输最小速率阈值的具体配置，当 Enabled 为 on 时，此字段必填。
    #[builder(into)]
    pub minimal_request_body_transfer_rate: Option<MinimalRequestBodyTransferRate>,
    /// 正文传输超时时长的具体配置，当 Enabled 为 on 时，此字段必填。
    #[builder(into)]
    pub request_body_transfer_timeout: Option<RequestBodyTransferTimeout>,
}

/// 智能加速配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SmartRoutingParameters {
    /// 智能加速配置开关，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub switch: Option<String>,
}

/// IDC 规则配置的具体内容。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SourceIDC {
    /// 来自指定 IDC 请求的处置方式。 SecurityAction 的 Name 取值支持： Deny：拦截； Monitor：观察； Disabled：未启用，不启用指定规则；
    /// Challenge：挑战，其中 ChallengeActionParameters 中的 ChallengeOption 支持 JSChallenge 和 ManagedChallenge；
    /// Allow：放行（待废弃）。
    #[builder(into)]
    pub base_action: Option<SecurityAction>,
    /// 指定 IDC 请求的处置方式。
    #[builder(into)]
    pub bot_management_action_overrides: Option<Vec<BotManagementActionOverrides>>,
}

/// Debug 调试结构体。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct StandardDebugParameters {
    /// Debug 功能开关，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub switch: Option<String>,
    /// 允许的客户端来源。支持填写 IPv4 以及 IPv6 的 IP 网段。0.0.0.0/0 表示允许所有 IPv4 客户端进行调试；::/0 表示允许所有 IPv6 客户端进行调试；不能填写
    /// 127.0.0.1。 注意：当 Switch 字段为 on 时，此字段必填，且填写个数为 1～100；当 Switch 为 off 时，无需填写此字段，若填写则不生效。
    #[builder(into)]
    pub allow_client_ip_list: Option<Vec<String>>,
    /// Debug 功能到期时间。超出设置的时间，则功能失效。 注意：当 Switch 为 on 时，此字段必填；当 Switch 为 off 时，无需填写此字段，若填写则不生效。
    #[builder(into)]
    pub expires: Option<String>,
}

/// 状态码缓存 TTL 配置参数内部结构。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct StatusCodeCacheParam {
    /// 状态码，取值为 400、 401、403、 404、 405、 407、 414、 500、 501、 502、 503、 504、 509、 514 之一。
    #[builder(into)]
    pub status_code: Option<i64>,
    /// 缓存时间数值，单位为秒，取值：0～31536000。
    #[builder(into)]
    pub cache_time: Option<i64>,
}

/// 状态码缓存 TTL 配置参数。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct StatusCodeCacheParameters {
    /// 状态码缓存 TTL 。
    #[builder(into)]
    pub status_code_cache_params: Option<Vec<StatusCodeCacheParam>>,
}

/// SSL/TLS 安全配置参数。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TLSConfigParameters {
    /// TLS 版本。至少填写一个，如果是多个时，需要为连续版本号，例如：开启 TLS1、1.1、1.2 和 1.3，不可仅开启 1 和 1.2 而关闭 1.1。取值有： TLSv1：TLSv1
    /// 版本； TLSv1.1：TLSv1.1 版本； TLSv1.2：TLSv1.2 版本； TLSv1.3：TLSv1.3 版本。
    #[builder(into)]
    pub version: Option<Vec<String>>,
    /// 密码套件。详细介绍请参考 [TLS 版本及密码套件说明](https://cloud.tencent.com/document/product/1552/86545)。取值有： loose-v2023：loose-v2023 密码套件； general-v2023：general-v2023 密码套件；
    /// strict-v2023：strict-v2023 密码套件。
    #[builder(into)]
    pub cipher_suite: Option<String>,
}

/// 标签配置
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Tag {
    /// 标签键。
    #[builder(into)]
    pub tag_key: Option<String>,
    /// 标签值。
    #[builder(into)]
    pub tag_value: Option<String>,
}

/// URL 规范化配置参数。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct URLNormalizationParameters {
    /// 是否开启 URL 规范化。 枚举值： on： 开启 URL 规范化。 off： 关闭 URL 规范化。 开启后，客户端请求到达边缘节点时按 RFC-3986
    /// 规范化；规则引擎、缓存刷新预热、安全防护等均基于规范化后的 URL。对客户端接入与回源请求双向生效。Token 鉴权计算仍使用规范化前的 URL。当 Switch 取值为 on 时，需要设置
    /// URL 规范化的行为（是否开启反斜杠规范为正斜杠 ConvertBackslashesToForwardSlashes、是否开启合并连续正斜杠
    /// CollapseConsecutiveSlashes、请求参数是否开启百分比编码 PercentEncodeRequestParams）。
    #[builder(into)]
    pub switch: Option<String>,
    /// 是否开启反斜杠规范为正斜杠。 枚举值： on： 开启反斜杠规范为正斜杠。 off： 不开启反斜杠规范为正斜杠。 默认值：off 该字段属于 URL
    /// 规范化的行为，若您需要开启反斜杠规范为正斜杠，则需要打开 URL 规范化开关，即 Switch 取值为 on。
    #[builder(into)]
    pub convert_backslashes_to_forward_slashes: Option<String>,
    /// 是否开启合并连续正斜杠。 枚举值： on： 表示开启合并连续正斜杠。 off： 表示不开启合并连续正斜杠。 默认值：off 该字段属于 URL
    /// 规范化的行为，若您需要开启合并连续正斜杠，则需要打开 URL 规范化开关，即 Switch 取值为 on。
    #[builder(into)]
    pub collapse_consecutive_slashes: Option<String>,
    /// 请求参数是否开启百分比编码。 枚举值： on： 请求参数开启百分比编码。 off： 请求参数不开启百分比编码。 默认值：off 该字段属于 URL
    /// 规范化的行为，若您需要请求参数开启百分比编码，则需要打开 URL 规范化开关，即 Switch 取值为 on。
    #[builder(into)]
    pub percent_encode_request_params: Option<String>,
}

/// 访问 URL 重定向路径配置参数。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct URLPath {
    /// 执行动作，取值有： follow：跟随请求； custom：自定义； regex：正则匹配。
    #[builder(into)]
    pub action: Option<String>,
    /// 正则匹配的表达式，长度范围为 1～1024。 注意：当 Action 为 regex 时，此字段必填；当 Action 为 follow 或 custom 时，无需填写此字段，若填写则不生效。
    #[builder(into)]
    pub regex: Option<String>,
    /// 重定向的目标URL，长度范围为 1～1024。 注意：当 Action 为 regex 或 custom 时，此字段必填；当 Action 为 follow
    /// 时，无需填写此字段，若填写则不生效。
    #[builder(into)]
    pub value: Option<String>,
}

/// 用于分别开启/关闭回源双向认证和源站证书校验。回源双向认证的证书用于 EO 回源时携带，源站可选择校验该证书用于确保请求来源于受信任的 EO 节点。源站证书校验开启时，证书配置用于 EO
/// 节点校验源站证书是否可信。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct UpstreamCertInfo {
    /// 在回源双向认证场景下，该字段为 EO 节点回源时携带的证书（包含公钥、私钥即可），部署在 EO 节点，用于源站对 EO 节点进行认证。在作为入参使用时，不填写表示保持原有配置。
    #[builder(into)]
    pub upstream_mutual_tls: Option<MutualTLS>,
    /// 在源站证书校验场景下，该字段为 EO 节点回源时用于验证的 CA 证书，部署在 EO 节点，用于 EO 节点对服务端证书进行认证。在作为入参使用时，不填写表示保持原有配置。
    #[builder(into)]
    pub upstream_certificate_verify: Option<OriginCertificateVerify>,
}

/// 回源跟随重定向参数配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct UpstreamFollowRedirectParameters {
    /// 回源跟随重定向配置开关，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub switch: Option<String>,
    /// 最大重定向次数。取值为 1-5。 注意：当 Switch 为 on 时，此字段必填；当 Switch 为 off 时，无需填写此字段，若填写则不生效。
    #[builder(into)]
    pub max_times: Option<i64>,
}

/// HTTP2 回源配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct UpstreamHTTP2Parameters {
    /// HTTP2 回源配置开关，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub switch: Option<String>,
}

/// 回源请求参数 Cookie 配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct UpstreamRequestCookie {
    /// 回源请求参数 Cookie 配置开关，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub switch: Option<String>,
    /// 回源请求参数 Cookie 模式。当 Switch 为 on 时，该参数必填。取值有： full：表示全部保留； ignore：表示全部忽略； includeCustom：表示保留部分参数；
    /// excludeCustom：表示忽略部分参数。
    #[builder(into)]
    pub action: Option<String>,
    /// 指定参数值。仅当查询字符串模式 Action 为 includeCustom 或者 excludeCustom 时该参数生效，用于指定需要保留或者忽略的参数。最大支持 10 个参数。
    #[builder(into)]
    pub values: Option<Vec<String>>,
}

/// 回源请求参数配置参数。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct UpstreamRequestParameters {
    /// 查询字符串配置。可选配置项，不填表示不配置。
    #[builder(into)]
    pub query_string: Option<UpstreamRequestQueryString>,
    /// Cookie 配置。可选配置项，不填表示不配置。
    #[builder(into)]
    pub cookie: Option<UpstreamRequestCookie>,
}

/// 回源请求参数查询字符串配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct UpstreamRequestQueryString {
    /// 回源请求参数查询字符串配置开关，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub switch: Option<String>,
    /// 查询字符串模式。当 Switch 为 on 时，该参数必填。取值有： full：全部保留； ignore：全部忽略； includeCustom：保留部分参数；
    /// excludeCustom：忽略部分参数。
    #[builder(into)]
    pub action: Option<String>,
    /// 指定参数值。仅当查询字符串模式 Action 为 includeCustom 或者 excludeCustom 时该参数生效，用于指定需要保留或者忽略的参数。最大支持 10 个参数。
    #[builder(into)]
    pub values: Option<Vec<String>>,
}

/// 回源 URL 重写 配置参数。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct UpstreamURLRewriteParameters {
    /// 回源 URL 重写类型。仅支持填写 Path。
    pub r#type: Option<String>,
    /// 回源 URL 重写动作。取值有： replace ：指替换完整路径。用于将完整的请求 URL Path 替换为指定路径。 addPrefix ：指增加路径前缀。用于增加指定路径前缀至请求
    /// URL Path。 rmvPrefix ：指移除路径前缀。用于移除请求 URL Path 的指定路径前缀。 regexReplace ：指正则替换完整路径。用于通过 Google RE2
    /// 正则表达式匹配和替换完整路径。
    #[builder(into)]
    pub action: Option<String>,
    /// 回源 URL 重写值。需要满足 URL Path 规范，且保证重写后的 Path 以 / 开头，以防止回源 URL 的 Host 被修改，长度范围为 1～1024。当 Action 为
    /// addPrefix 时，不能以 / 结尾；当 Action 为 rmvPrefix 时，不能存在 *；当 Action 为 regexReplace 时，支持用 $NUM 引用正则捕获组，其中
    /// NUM 代表组编号，如 $1，最多支持 $9。
    #[builder(into)]
    pub value: Option<String>,
    /// 回源 URL 重写用于正则替换匹配完整路径的正则表达式。需要满足 Google RE2 规范，长度范围为 1～1024。当 Action 为 regexReplace
    /// 时，此字段必填，否则无需填写此字段。
    #[builder(into)]
    pub regex: Option<String>,
}

/// 用户风险等级配置。风险分数范围为 0～100，分数越高表示风险越高。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct UserRiskProfile {
    /// 高风险请求的最低风险分数。分数大于等于该值时，判定为高风险。 取值范围：\[2, 99\] 默认值：50
    #[builder(into)]
    pub high_risk_min_score: Option<u64>,
    /// 高风险请求的处置方式。SecurityAction 的 Name 取值支持： Deny：拦截； Monitor：观察； Redirect：重定向； Challenge：挑战。
    /// 默认值：Monitor
    #[builder(into)]
    pub high_risk_request_action: Option<SecurityAction>,
    /// 中风险请求的最低风险分数。分数大于等于该值且小于 HighRiskMinScore 时，判定为中风险；低于该值时，判定为低风险。 取值范围：\[1, 98\] 默认值：15
    #[builder(into)]
    pub medium_risk_min_score: Option<u64>,
    /// 中风险请求的处置方式。SecurityAction 的 Name 取值支持： Deny：拦截； Monitor：观察； Redirect：重定向； Challenge：挑战。
    /// 默认值：Monitor
    #[builder(into)]
    pub medium_risk_request_action: Option<SecurityAction>,
}

/// Vary 特性 配置参数。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct VaryParameters {
    /// Vary 特性配置开关，取值有： on：开启； off：关闭。
    #[builder(into)]
    pub switch: Option<String>,
}

/// WebSocket 配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct WebSocketParameters {
    /// WebSocket 超时时间配置开关，取值有： on：使用 Timeout 作为 WebSocket 超时时间； off：平台仍支持 WebSocket 连接，此时使用系统默认的 15
    /// 秒为超时时间。
    #[builder(into)]
    pub switch: Option<String>,
    /// 超时时间，单位为秒，最大超时时间 120 秒。 注意：当 Switch 为 on 时，此字段必填，否则此字段不生效。
    #[builder(into)]
    pub timeout: Option<i64>,
}

/// 站点加速配置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ZoneConfig {
    /// 智能加速配置。
    #[builder(into)]
    pub smart_routing: Option<SmartRoutingParameters>,
    /// 缓存过期时间配置。
    #[builder(into)]
    pub cache: Option<CacheConfigParameters>,
    /// 浏览器缓存配置。
    #[builder(into)]
    pub max_age: Option<MaxAgeParameters>,
    /// 节点缓存键配置。
    #[builder(into)]
    pub cache_key: Option<CacheKeyConfigParameters>,
    /// 缓存预刷新配置。
    #[builder(into)]
    pub cache_prefresh: Option<CachePrefreshParameters>,
    /// 离线缓存配置。
    #[builder(into)]
    pub offline_cache: Option<OfflineCacheParameters>,
    /// 智能压缩配置。
    #[builder(into)]
    pub compression: Option<CompressionParameters>,
    /// 访问协议强制 HTTPS 跳转配置。
    #[builder(into)]
    pub force_redirect_https: Option<ForceRedirectHTTPSParameters>,
    /// HSTS 相关配置。
    #[builder(into)]
    pub hsts: Option<HSTSParameters>,
    /// TLS 相关配置。
    #[builder(into)]
    pub tls_config: Option<TLSConfigParameters>,
    /// OCSP 装订配置。
    #[builder(into)]
    pub ocsp_stapling: Option<OCSPStaplingParameters>,
    /// HTTP2 相关配置。
    #[builder(into)]
    pub http2: Option<HTTP2Parameters>,
    /// QUIC 访问配置。
    #[builder(into)]
    pub quic: Option<QUICParameters>,
    /// HTTP2 回源配置。
    #[builder(into)]
    pub upstream_http2: Option<UpstreamHTTP2Parameters>,
    /// IPv6 访问配置。
    #[builder(into)]
    #[serde(rename = "IPv6")]
    pub ipv6: Option<IPv6Parameters>,
    /// WebSocket 配置。
    #[builder(into)]
    pub web_socket: Option<WebSocketParameters>,
    /// POST 请求传输配置。
    #[builder(into)]
    pub post_max_size: Option<PostMaxSizeParameters>,
    /// 客户端 IP 回源请求头配置。
    #[builder(into)]
    pub client_ip_header: Option<ClientIPHeaderParameters>,
    /// 回源时是否携带客户端 IP 所属地域信息的配置。
    #[builder(into)]
    pub client_ip_country: Option<ClientIPCountryParameters>,
    /// gRPC 协议支持配置。
    #[builder(into)]
    pub grpc: Option<GrpcParameters>,
    /// 网络错误日志记录配置。
    #[builder(into)]
    pub network_error_logging: Option<NetworkErrorLoggingParameters>,
    /// 中国大陆加速优化配置。
    #[builder(into)]
    pub accelerate_mainland: Option<AccelerateMainlandParameters>,
    /// 标准 Debug 配置。
    #[builder(into)]
    pub standard_debug: Option<StandardDebugParameters>,
    /// URL 规范化配置。
    #[builder(into)]
    pub url_normalization: Option<URLNormalizationParameters>,
}
