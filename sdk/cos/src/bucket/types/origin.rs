//! Bucket Origin（回源）配置类型
//!
//! 官方文档：
//! - PUT：<https://cloud.tencent.com/document/product/436/34533>
//! - GET：<https://cloud.tencent.com/document/product/436/82859>
//! - DELETE：<https://cloud.tencent.com/document/product/436/82860>

use std::fmt;

use bon::Builder;
use serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{self, MapAccess, Visitor},
    ser::SerializeMap,
};

use crate::FromHttpResponse;

/// 存储桶回源配置（`OriginConfiguration`）
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "OriginConfiguration")]
pub struct OriginConfiguration {
    /// 回源规则列表（按 [`OriginRule::rule_priority`] 区分执行顺序）
    #[builder(default)]
    #[serde(rename = "OriginRule", default)]
    pub rules: Vec<OriginRule>,
}

/// 单条回源规则
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct OriginRule {
    /// 规则优先级（数值越小优先级越高）
    #[serde(rename = "RulePriority")]
    pub rule_priority: i32,

    /// 回源类型：`Proxy`（异步）/ `Mirror`（同步）/ `Redirect`（重定向）
    #[builder(into)]
    #[serde(rename = "OriginType")]
    pub origin_type: String,

    /// 触发条件
    #[serde(rename = "OriginCondition")]
    pub origin_condition: OriginCondition,

    /// 回源参数（协议、头部透传等）
    #[serde(rename = "OriginParameter")]
    pub origin_parameter: OriginParameter,

    /// 源站信息
    #[serde(rename = "OriginInfo")]
    pub origin_info: OriginInfo,

    /// 404 错误码缓存；与 [`OriginParameter::transparent_error_code`] 不可同时设置
    #[builder(into)]
    #[serde(
        rename = "CacheErrorCode",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub cache_error_code: Option<String>,

    /// 切备错误码（配置备站后，默认 5XX 切备；可追加 4XX）
    #[serde(
        rename = "HTTPStandbyCode",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub http_standby_code: Option<OriginHttpStandbyCode>,

    /// 回源同账号 COS 私有桶的服务角色 ARN（仅 Mirror；限制见官方文档）
    #[builder(into)]
    #[serde(rename = "Role", default, skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
}

/// 回源触发条件
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct OriginCondition {
    /// 触发回源的 HTTP 状态码；Proxy/Mirror 支持 `404`，Redirect 支持 `4XX`/`5XX`
    #[builder(into)]
    #[serde(rename = "HTTPStatusCode")]
    pub http_status_code: String,

    /// 触发回源的对象前缀；空表示任意
    #[builder(into)]
    #[serde(rename = "Prefix", default, skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,

    /// 触发回源的对象后缀；空表示任意；与前缀同时存在时为与关系
    #[builder(into)]
    #[serde(rename = "Suffix", default, skip_serializing_if = "Option::is_none")]
    pub suffix: Option<String>,

    /// 触发回源的 Host 过滤（可屏蔽指定域名）
    #[serde(
        rename = "FilterHost",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_host: Option<OriginFilterHost>,
}

/// Host 过滤
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct OriginFilterHost {
    /// 屏蔽指定域名的回源
    #[serde(
        rename = "ForbidHost",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub forbid_host: Option<OriginForbidHost>,
}

/// 屏蔽回源的域名集合
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct OriginForbidHost {
    /// 域名列表
    #[serde(
        rename = "DomainList",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub domain_list: Option<OriginDomainList>,
}

/// 域名列表
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct OriginDomainList {
    /// 单条域名（自定义域名或桶默认域名）
    #[builder(default)]
    #[serde(rename = "Domain", default)]
    pub domains: Vec<String>,
}

/// 回源参数
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct OriginParameter {
    /// 回源协议：`HTTP` / `HTTPS` / `FOLLOW`（默认）
    #[builder(into)]
    #[serde(rename = "Protocol")]
    pub protocol: String,

    /// 是否保留源站错误码
    #[serde(
        rename = "TransparentErrorCode",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub transparent_error_code: Option<bool>,

    /// 是否透传查询串，默认 `true`
    #[serde(
        rename = "FollowQueryString",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub follow_query_string: Option<bool>,

    /// HTTP 头部传输配置
    #[serde(
        rename = "HttpHeader",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub http_header: Option<OriginHttpHeaderConfig>,

    /// 源站 3XX 策略：`true` 跟随并落盘，`false` 透传；默认 `true`
    #[serde(
        rename = "FollowRedirection",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub follow_redirection: Option<bool>,

    /// follow 3xx 后是否透传回源头部等
    #[serde(
        rename = "FollowRedirectionConfiguration",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub follow_redirection_configuration: Option<OriginFollowRedirectionConfiguration>,

    /// 重定向返回码：`301` / `302` / `307`（Redirect/Proxy）；默认 `302`
    #[builder(into)]
    #[serde(
        rename = "HttpRedirectCode",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub http_redirect_code: Option<String>,

    /// 是否拷贝源站数据（Go SDK 扩展字段）
    #[serde(
        rename = "CopyOriginData",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub copy_origin_data: Option<bool>,
}

/// follow 3xx 附加配置
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct OriginFollowRedirectionConfiguration {
    /// 是否透传回源头部，默认 `false`
    #[serde(
        rename = "FollowOriginHeaders",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub follow_origin_headers: Option<bool>,

    /// 是否自动解码 URL（Go SDK 扩展字段）
    #[serde(
        rename = "FollowUrlAutoDecode",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub follow_url_auto_decode: Option<bool>,
}

/// 回源 HTTP 头部配置
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct OriginHttpHeaderConfig {
    /// 是否传输全部请求头，默认 `false`
    #[serde(
        rename = "FollowAllHeaders",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub follow_all_headers: Option<bool>,

    /// 回源时新增的头部（最多 10 个）
    #[serde(
        rename = "NewHttpHeaders",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub new_http_headers: Option<OriginHttpHeaderList>,

    /// 透传原始请求的指定头部
    #[serde(
        rename = "FollowHttpHeaders",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub follow_http_headers: Option<OriginHttpHeaderList>,

    /// 不透传的原始请求指定头部
    #[serde(
        rename = "ForbidFollowHttpHeaders",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub forbid_follow_http_headers: Option<OriginHttpHeaderList>,
}

/// Header 列表容器（`NewHttpHeaders` / `FollowHttpHeaders` 等）
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct OriginHttpHeaderList {
    /// 头部条目
    #[builder(default)]
    #[serde(rename = "Header", default)]
    pub headers: Vec<OriginHttpHeader>,
}

/// 单个 HTTP 头部
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct OriginHttpHeader {
    /// 头部名
    #[builder(into)]
    #[serde(rename = "Key")]
    pub key: String,

    /// 头部值（透传类头部可省略）
    #[builder(into)]
    #[serde(rename = "Value", default, skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}

/// 切备错误码
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct OriginHttpStandbyCode {
    /// 状态码列表，如 `403`、`404`
    #[builder(default)]
    #[serde(rename = "StatusCode", default)]
    pub status_codes: Vec<String>,
}

/// 源站信息
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct OriginInfo {
    /// 源站列表；Mirror 可多条并按权重分流（最多 10）；Proxy/Redirect 仅一条
    #[builder(default)]
    #[serde(rename = "HostInfo", default)]
    pub host_infos: Vec<OriginHostInfo>,

    /// 回源路径改写
    #[serde(rename = "FileInfo", default, skip_serializing_if = "Option::is_none")]
    pub file_info: Option<OriginFileInfo>,
}

/// 备份源站（序列化为 `StandbyHostName_{index}`）
#[derive(Debug, Clone, Default, Builder, PartialEq, Eq)]
pub struct OriginStandbyHost {
    /// 编号，范围 1–10
    pub index: i64,
    /// 备份源站域名或 IP
    #[builder(into)]
    pub host_name: String,
}

/// 私有源站凭证
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize, PartialEq, Eq)]
pub struct OriginCredentialProvider {
    /// 鉴权算法
    #[builder(into)]
    #[serde(
        rename = "AuthorizationAlgorithm",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub authorization_algorithm: Option<String>,

    /// 地域
    #[builder(into)]
    #[serde(rename = "Region", default, skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,

    /// SecretId
    #[builder(into)]
    #[serde(rename = "SecretId", default, skip_serializing_if = "Option::is_none")]
    pub secret_id: Option<String>,

    /// SecretKey
    #[builder(into)]
    #[serde(rename = "SecretKey", default, skip_serializing_if = "Option::is_none")]
    pub secret_key: Option<String>,

    /// 加密后的 SecretKey
    #[builder(into)]
    #[serde(
        rename = "EncryptedSecretKey",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub encrypted_secret_key: Option<String>,

    /// 服务角色 ARN
    #[builder(into)]
    #[serde(rename = "Role", default, skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
}

/// 私有源站（`PrivateHost`）
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize, PartialEq, Eq)]
pub struct OriginPrivateHost {
    /// 源站 Host
    #[builder(into)]
    #[serde(rename = "Host")]
    pub host: String,

    /// 访问凭证
    #[serde(
        rename = "CredentialProvider",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub credential_provider: Option<OriginCredentialProvider>,
}

/// 私有备份源站（序列化为 `PrivateStandbyHost_{index}`）
#[derive(Debug, Clone, Default, Builder, PartialEq, Eq)]
pub struct OriginPrivateStandbyHost {
    /// 编号，范围 1–10
    pub index: i64,
    /// 源站 Host
    #[builder(into)]
    pub host: String,
    /// 访问凭证
    pub credential_provider: Option<OriginCredentialProvider>,
}

/// 单个源站（含权重与备站；`StandbyHostName_N` / `PrivateStandbyHost_N` 为动态节点名）
#[derive(Debug, Clone, Default, Builder, PartialEq, Eq)]
pub struct OriginHostInfo {
    /// 源站域名或 IP
    #[builder(into)]
    pub host_name: Option<String>,

    /// 权重（Mirror 多源站时按权重比例回源）
    pub weight: Option<i64>,

    /// 备份源站列表
    #[builder(default)]
    pub standby_hosts: Vec<OriginStandbyHost>,

    /// 私有主站
    pub private_host: Option<OriginPrivateHost>,

    /// 私有备份源站列表
    #[builder(default)]
    pub private_standby_hosts: Vec<OriginPrivateStandbyHost>,
}

impl Serialize for OriginHostInfo {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut len = 0;
        if self.host_name.is_some() {
            len += 1;
        }
        if self.weight.is_some() {
            len += 1;
        }
        if self.private_host.is_some() {
            len += 1;
        }
        len += self.standby_hosts.len();
        len += self.private_standby_hosts.len();

        let mut map = serializer.serialize_map(Some(len))?;
        if let Some(ref host) = self.host_name {
            map.serialize_entry("HostName", host)?;
        }
        if let Some(weight) = self.weight {
            map.serialize_entry("Weight", &weight)?;
        }
        if let Some(ref private) = self.private_host {
            map.serialize_entry("PrivateHost", private)?;
        }
        for standby in &self.standby_hosts {
            if !(1..=10).contains(&standby.index) {
                return Err(serde::ser::Error::custom(format!(
                    "StandbyHostName.index must be 1..=10, got {}",
                    standby.index
                )));
            }
            let key = format!("StandbyHostName_{}", standby.index);
            map.serialize_entry(&key, &standby.host_name)?;
        }
        for standby in &self.private_standby_hosts {
            if !(1..=10).contains(&standby.index) {
                return Err(serde::ser::Error::custom(format!(
                    "PrivateStandbyHost.index must be 1..=10, got {}",
                    standby.index
                )));
            }
            let key = format!("PrivateStandbyHost_{}", standby.index);
            let body = OriginPrivateHost {
                host: standby.host.clone(),
                credential_provider: standby.credential_provider.clone(),
            };
            map.serialize_entry(&key, &body)?;
        }
        map.end()
    }
}

impl<'de> Deserialize<'de> for OriginHostInfo {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct HostInfoVisitor;

        impl<'de> Visitor<'de> for HostInfoVisitor {
            type Value = OriginHostInfo;

            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                write!(f, "OriginInfo.HostInfo")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut access: A) -> Result<Self::Value, A::Error> {
                let mut host_name = None;
                let mut weight = None;
                let mut private_host = None;
                let mut standby_hosts = Vec::new();
                let mut private_standby_hosts = Vec::new();

                while let Some(key) = access.next_key::<String>()? {
                    if key == "HostName" {
                        host_name = Some(access.next_value()?);
                    } else if key == "Weight" {
                        weight = Some(access.next_value()?);
                    } else if key == "PrivateHost" {
                        private_host = Some(access.next_value()?);
                    } else if let Some(idx) = key.strip_prefix("StandbyHostName_") {
                        let index: i64 = idx.parse().map_err(de::Error::custom)?;
                        let name: String = access.next_value()?;
                        standby_hosts.push(OriginStandbyHost {
                            index,
                            host_name: name,
                        });
                    } else if let Some(idx) = key.strip_prefix("PrivateStandbyHost_") {
                        let index: i64 = idx.parse().map_err(de::Error::custom)?;
                        let body: OriginPrivateHost = access.next_value()?;
                        private_standby_hosts.push(OriginPrivateStandbyHost {
                            index,
                            host: body.host,
                            credential_provider: body.credential_provider,
                        });
                    } else {
                        let _: de::IgnoredAny = access.next_value()?;
                    }
                }

                standby_hosts.sort_by_key(|s| s.index);
                private_standby_hosts.sort_by_key(|s| s.index);

                Ok(OriginHostInfo {
                    host_name,
                    weight,
                    standby_hosts,
                    private_host,
                    private_standby_hosts,
                })
            }
        }

        deserializer.deserialize_map(HostInfoVisitor)
    }
}

/// 回源路径改写
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct OriginFileInfo {
    /// 前缀改写
    #[serde(
        rename = "PrefixConfiguration",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub prefix_configuration: Option<OriginPrefixConfiguration>,

    /// 后缀改写
    #[serde(
        rename = "SuffixConfiguration",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub suffix_configuration: Option<OriginSuffixConfiguration>,

    /// 固定文件回源
    #[serde(
        rename = "FixedFileConfiguration",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub fixed_file_configuration: Option<OriginFixedFileConfiguration>,
}

/// 回源前缀配置
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct OriginPrefixConfiguration {
    /// 新增前缀
    #[builder(into)]
    #[serde(rename = "Prefix", default, skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,

    /// 前缀替换（仅 Redirect，且已配置条件前缀）
    #[builder(into)]
    #[serde(
        rename = "ReplacedWithPrefix",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub replaced_with_prefix: Option<String>,
}

/// 回源后缀配置
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct OriginSuffixConfiguration {
    /// 新增后缀
    #[builder(into)]
    #[serde(rename = "Suffix", default, skip_serializing_if = "Option::is_none")]
    pub suffix: Option<String>,

    /// 后缀替换（仅 Redirect，且已配置条件后缀）
    #[builder(into)]
    #[serde(
        rename = "ReplacedWithSuffix",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub replaced_with_suffix: Option<String>,
}

/// 回源到固定文件
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct OriginFixedFileConfiguration {
    /// 固定文件路径
    #[builder(into)]
    #[serde(
        rename = "FixedFilePath",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub fixed_file_path: Option<String>,
}
