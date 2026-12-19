mod accelerate;
mod basic;
mod cors;
mod domain;
mod encryption;
mod intelligent_tiering;
mod inventory;
mod lifecycle;
mod list;
mod location;
mod logging;
mod meta;
mod notification;
mod object_lock;
mod origin;
mod policy;
mod referer;
mod replication;
mod session;
mod versioning;
mod website;

pub use accelerate::*;
pub use basic::*;
pub use cors::*;
pub use domain::*;
pub use encryption::*;
pub use intelligent_tiering::*;
pub use inventory::*;
pub use lifecycle::*;
pub use list::*;
pub use location::*;
pub use logging::*;
pub use meta::*;
pub use notification::*;
pub use object_lock::*;
pub use origin::*;
pub use policy::*;
pub use referer::*;
pub use replication::*;
pub use session::*;
pub use versioning::*;
pub use website::*;

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::Result;
    use http::header::CONTENT_TYPE;

    use crate::{AclHeaderOptions, FromResponseHeaders, Region, RequestParts};

    #[test]
    fn test_create_bucket_config_to_body() -> Result<()> {
        let config = CreateBucketConfiguration::builder()
            .bucket_az_config("MAZ")
            .build();
        let xml = quick_xml::se::to_string(&config)?;
        assert_eq!(
            xml,
            "<CreateBucketConfiguration><BucketAZConfig>MAZ</BucketAZConfig></CreateBucketConfiguration>"
        );
        Ok(())
    }

    #[test]
    fn test_put_options_to_headers_and_body() -> Result<()> {
        let opt = BucketPutOptions::builder()
            .acl(
                AclHeaderOptions::builder()
                    .x_cos_acl("private")
                    .x_cos_grant_read("id=\"100000000001\"")
                    .build(),
            )
            .bucket_config(
                CreateBucketConfiguration::builder()
                    .bucket_az_config("MAZ")
                    .build(),
            )
            .x_cos_tagging("k1=v1&k2=v2")
            .build();

        let RequestParts {
            headers,
            query,
            body,
            ..
        } = RequestParts::from_options(Some(&opt))?;
        assert!(query.is_empty());
        assert_eq!(headers.len(), 4);
        assert_eq!(headers["x-cos-acl"], "private");
        assert_eq!(headers["x-cos-grant-read"], "id=\"100000000001\"");
        assert_eq!(headers["x-cos-tagging"], "k1=v1&k2=v2");
        assert_eq!(headers[CONTENT_TYPE], "application/xml");
        assert_eq!(
            body.as_deref(),
            Some(b"<CreateBucketConfiguration><BucketAZConfig>MAZ</BucketAZConfig></CreateBucketConfiguration>".as_slice())
        );
        Ok(())
    }

    /// 对照官方文档的多 AZ 存储桶响应示例
    #[test]
    fn test_bucket_head_result() -> Result<()> {
        let mut headers = http::HeaderMap::new();
        headers.insert("x-cos-bucket-az-type", "MAZ".parse()?);
        headers.insert("x-cos-bucket-region", "ap-beijing".parse()?);
        headers.insert("x-cos-bucket-arch", "OFS".parse()?);
        let result = BucketHeadResult::from_headers(&headers)?;
        assert_eq!(result.region, Some(Region::Beijing));
        assert_eq!(result.az_type.as_deref(), Some("MAZ"));
        assert_eq!(result.arch.as_deref(), Some("OFS"));

        // 单 AZ 存储桶不返回 x-cos-bucket-az-type
        let result = BucketHeadResult::from_headers(&http::HeaderMap::new())?;
        assert_eq!(result, BucketHeadResult::default());
        Ok(())
    }

    #[test]
    fn test_bucket_head_result_rapid_headers() -> Result<()> {
        let mut headers = http::HeaderMap::new();
        headers.insert("x-cos-bucket-status", "Available".parse()?);
        headers.insert("x-cos-vpc-id", "vpc-xxx".parse()?);
        headers.insert("x-cos-subnet-id", "subnet-xxx".parse()?);
        headers.insert("x-cos-zone", "ap-guangzhou-3".parse()?);
        headers.insert("x-cos-fusionfs-id", "cfs-xxx".parse()?);
        headers.insert("x-cos-owner-uin", "100000000001".parse()?);
        headers.insert("x-cos-creation-date", "2026-01-01T00:00:00Z".parse()?);
        let result = BucketHeadResult::from_headers(&headers)?;
        assert_eq!(result.bucket_status.as_deref(), Some("Available"));
        assert_eq!(result.vpc_id.as_deref(), Some("vpc-xxx"));
        assert_eq!(result.subnet_id.as_deref(), Some("subnet-xxx"));
        assert_eq!(result.zone.as_deref(), Some("ap-guangzhou-3"));
        assert_eq!(result.fusionfs_id.as_deref(), Some("cfs-xxx"));
        assert_eq!(result.owner_uin.as_deref(), Some("100000000001"));
        assert_eq!(
            result.creation_date.as_deref(),
            Some("2026-01-01T00:00:00Z")
        );
        Ok(())
    }

    #[test]
    fn test_put_rapid_options_headers() -> Result<()> {
        let opt = BucketPutRapidOptions::builder()
            .vpc_id("vpc-xxx")
            .subnet_id("subnet-xxx")
            .zone("ap-guangzhou-3")
            .build();
        let parts = RequestParts::from_options(Some(&opt))?;
        assert_eq!(parts.headers["x-cos-vpc-id"], "vpc-xxx");
        assert_eq!(parts.headers["x-cos-subnet-id"], "subnet-xxx");
        assert_eq!(parts.headers["x-cos-zone"], "ap-guangzhou-3");
        Ok(())
    }

    #[test]
    fn test_create_session_options_header() -> Result<()> {
        let opt = CreateSessionOptions::builder().mode("ReadOnly").build();
        let parts = RequestParts::from_options(Some(&opt))?;
        assert_eq!(parts.headers["x-cos-create-session-mode"], "ReadOnly");
        Ok(())
    }

    #[test]
    fn test_create_session_credentials_to_credential() {
        let creds = CreateSessionCredentials {
            access_key_id: "SKID".into(),
            secret_access_key: "SECRET".into(),
            session_token: "TOKEN".into(),
            expiration: "2026-07-24T12:00:00Z".into(),
        };
        let c = creds.to_credential();
        assert_eq!(c.secret_id(), "SKID");
        assert_eq!(c.secret_key(), "SECRET");
        assert_eq!(c.token(), Some("TOKEN"));
    }

    #[test]
    fn test_create_session_result_xml() -> Result<()> {
        let xml = concat!(
            "<CreateSessionResult>",
            "<Credentials>",
            "<AccessKeyId>SKIDEXAMPLE</AccessKeyId>",
            "<SecretAccessKey>TMPSECRETKEYEXAMPLE</SecretAccessKey>",
            "<SessionToken>TOKENEXAMPLE</SessionToken>",
            "<Expiration>2026-07-24T12:00:00Z</Expiration>",
            "</Credentials>",
            "</CreateSessionResult>",
        );
        let result: CreateSessionResult = quick_xml::de::from_str(xml)?;
        assert_eq!(result.credentials.access_key_id, "SKIDEXAMPLE");
        assert_eq!(result.credentials.secret_access_key, "TMPSECRETKEYEXAMPLE");
        assert_eq!(result.credentials.session_token, "TOKENEXAMPLE");
        assert_eq!(result.credentials.expiration, "2026-07-24T12:00:00Z");
        Ok(())
    }

    #[test]
    fn test_list_bucket_result_decodes_url_encoding() -> Result<()> {
        let xml = concat!(
            "<ListBucketResult>",
            "<Name>examplebucket-1250000000</Name>",
            "<EncodingType>url</EncodingType>",
            "<Prefix>dir%2F</Prefix>",
            "<Marker>Tencent%20Cloud.jpg</Marker>",
            "<NextMarker>%E8%85%BE%E8%AE%AF%E4%BA%91.jpg</NextMarker>",
            "<MaxKeys>1000</MaxKeys>",
            "<IsTruncated>true</IsTruncated>",
            "<Delimiter>%2F</Delimiter>",
            "<Contents><Key>dir%2F%E8%85%BE%E8%AE%AF%E4%BA%91.jpg</Key></Contents>",
            "<CommonPrefixes><Prefix>dir%2Fsub%2F</Prefix></CommonPrefixes>",
            "</ListBucketResult>",
        );
        let mut result: ListBucketResult = quick_xml::de::from_str(xml)?;
        result.decode_url_encoding()?;
        assert_eq!(result.prefix, "dir/");
        assert_eq!(result.marker, "Tencent Cloud.jpg");
        assert_eq!(result.next_marker, "腾讯云.jpg");
        assert_eq!(result.delimiter, "/");
        assert_eq!(result.contents[0].key, "dir/腾讯云.jpg");
        assert_eq!(result.common_prefixes[0].prefix, "dir/sub/");
        assert_eq!(result.encoding_type, "url");
        Ok(())
    }

    #[test]
    fn test_list_versions_result_decodes_url_encoding() -> Result<()> {
        let xml = concat!(
            "<ListVersionsResult>",
            "<EncodingType>url</EncodingType>",
            "<Name>examplebucket-1250000000</Name>",
            "<Prefix>a%2Fb</Prefix>",
            "<KeyMarker>k%201</KeyMarker>",
            "<VersionIdMarker>vid</VersionIdMarker>",
            "<MaxKeys>10</MaxKeys>",
            "<IsTruncated>true</IsTruncated>",
            "<NextKeyMarker>k%202</NextKeyMarker>",
            "<NextVersionIdMarker>vid2</NextVersionIdMarker>",
            "<Delimiter>%2F</Delimiter>",
            "<Version><Key>%E8%85%BE%E8%AE%AF%E4%BA%91.jpg</Key><VersionId>v1</VersionId></Version>",
            "<DeleteMarker><Key>gone%2Fkey</Key><VersionId>v2</VersionId></DeleteMarker>",
            "<CommonPrefixes><Prefix>p%2F</Prefix></CommonPrefixes>",
            "</ListVersionsResult>",
        );
        let mut result: BucketGetObjectVersionsResult = quick_xml::de::from_str(xml)?;
        result.decode_url_encoding()?;
        assert_eq!(result.prefix, "a/b");
        assert_eq!(result.key_marker, "k 1");
        assert_eq!(result.next_key_marker, "k 2");
        assert_eq!(result.version_id_marker, "vid");
        assert_eq!(result.next_version_id_marker, "vid2");
        assert_eq!(result.delimiter.as_deref(), Some("/"));
        assert_eq!(result.versions[0].key, "腾讯云.jpg");
        assert_eq!(result.delete_markers[0].key, "gone/key");
        assert_eq!(result.common_prefixes[0].prefix, "p/");
        Ok(())
    }

    #[test]
    fn test_get_objects_options_for_rapid() -> Result<()> {
        let opt = BucketGetObjectsOptions::for_rapid(Some("dir/"), None::<String>, Some(100))?;
        assert_eq!(opt.delimiter.as_deref(), Some("/"));
        assert_eq!(opt.prefix.as_deref(), Some("dir/"));
        assert_eq!(opt.max_keys, Some(100));

        assert!(BucketGetObjectsOptions::for_rapid(Some("dir"), None::<String>, None).is_err());
        Ok(())
    }

    /// 未设置任何字段时，不产生请求头与请求体
    #[test]
    fn test_put_options_empty() -> Result<()> {
        let opt = BucketPutOptions::builder().build();
        let RequestParts {
            headers,
            query,
            body,
            ..
        } = RequestParts::from_options(Some(&opt))?;
        assert!(headers.is_empty());
        assert!(query.is_empty());
        assert!(body.is_none());
        Ok(())
    }

    #[test]
    fn test_put_acl_options_headers() -> Result<()> {
        let opt = BucketPutAclOptions::builder()
            .acl(
                AclHeaderOptions::builder()
                    .x_cos_acl("public-read")
                    .x_cos_grant_write(r#"id="100000000002""#)
                    .build(),
            )
            .build();
        let parts = RequestParts::from_options(Some(&opt))?;
        assert_eq!(parts.headers["x-cos-acl"], "public-read");
        assert_eq!(parts.headers["x-cos-grant-write"], r#"id="100000000002""#);
        assert!(parts.body.is_none());
        Ok(())
    }

    #[test]
    fn test_cors_configuration_xml_roundtrip() -> Result<()> {
        let xml = concat!(
            "<CORSConfiguration>",
            "<CORSRule>",
            "<ID>rule1</ID>",
            "<AllowedOrigin>*</AllowedOrigin>",
            "<AllowedMethod>GET</AllowedMethod>",
            "<AllowedMethod>PUT</AllowedMethod>",
            "<AllowedHeader>*</AllowedHeader>",
            "<ExposeHeader>ETag</ExposeHeader>",
            "<ExposeHeader>x-cos-meta-author</ExposeHeader>",
            "<MaxAgeSeconds>600</MaxAgeSeconds>",
            "</CORSRule>",
            "<CORSRule>",
            "<AllowedOrigin>https://example.com</AllowedOrigin>",
            "<AllowedMethod>GET</AllowedMethod>",
            "<ExposeHeader>ETag</ExposeHeader>",
            "<MaxAgeSeconds>600</MaxAgeSeconds>",
            "</CORSRule>",
            "<ResponseVary>true</ResponseVary>",
            "</CORSConfiguration>",
        );
        let cfg: CorsConfiguration = quick_xml::de::from_str(xml)?;
        assert_eq!(cfg.rules.len(), 2);
        assert_eq!(cfg.response_vary, Some(true));
        assert_eq!(cfg.rules[0].id.as_deref(), Some("rule1"));
        assert_eq!(cfg.rules[0].allowed_origins, vec!["*"]);
        assert_eq!(cfg.rules[0].allowed_methods, vec!["GET", "PUT"]);
        assert_eq!(cfg.rules[0].allowed_headers, vec!["*"]);
        assert_eq!(
            cfg.rules[0].expose_headers,
            vec!["ETag", "x-cos-meta-author"]
        );
        assert_eq!(cfg.rules[0].max_age_seconds, Some(600));
        assert_eq!(cfg.rules[1].allowed_origins, vec!["https://example.com"]);

        let encoded = quick_xml::se::to_string(&cfg)?;
        let again: CorsConfiguration = quick_xml::de::from_str(&encoded)?;
        assert_eq!(again.rules.len(), 2);
        assert_eq!(again.response_vary, Some(true));
        Ok(())
    }

    #[test]
    fn test_notification_configuration_xml_roundtrip() -> Result<()> {
        use crate::Validate;

        let xml = concat!(
            "<NotificationConfiguration>",
            "<CloudFunctionConfiguration>",
            "<Id>id1</Id>",
            "<Filter>",
            "<S3Key>",
            "<FilterRule><Name>Prefix</Name><Value>images/</Value></FilterRule>",
            "<FilterRule><Name>Suffix</Name><Value>.jpg</Value></FilterRule>",
            "</S3Key>",
            "</Filter>",
            "<CloudFunction>qcs:0:lambda:ap-guangzhou:appid/1250000000:default.Function.Latest</CloudFunction>",
            "<Event>cos:ObjectCreated:*</Event>",
            "<Event>cos:ObjectRemove:Delete</Event>",
            "</CloudFunctionConfiguration>",
            "</NotificationConfiguration>",
        );
        let cfg: NotificationConfiguration = quick_xml::de::from_str(xml)?;
        assert_eq!(cfg.cloud_functions.len(), 1);
        let rule = &cfg.cloud_functions[0];
        assert_eq!(rule.id.as_deref(), Some("id1"));
        assert_eq!(
            rule.cloud_function,
            "qcs:0:lambda:ap-guangzhou:appid/1250000000:default.Function.Latest"
        );
        assert_eq!(
            rule.events,
            vec!["cos:ObjectCreated:*", "cos:ObjectRemove:Delete"]
        );
        let rules = rule
            .filter
            .as_ref()
            .and_then(|f| f.s3_key.as_ref())
            .map(|k| k.rules.as_slice())
            .unwrap();
        assert_eq!(rules[0].name.as_deref(), Some("Prefix"));
        assert_eq!(rules[0].value.as_deref(), Some("images/"));
        assert_eq!(rules[1].name.as_deref(), Some("Suffix"));
        cfg.validate()?;

        let encoded = quick_xml::se::to_string(&cfg)?;
        let again: NotificationConfiguration = quick_xml::de::from_str(&encoded)?;
        assert_eq!(again.cloud_functions.len(), 1);
        assert_eq!(again.cloud_functions[0].events.len(), 2);

        let empty: NotificationConfiguration =
            quick_xml::de::from_str("<NotificationConfiguration></NotificationConfiguration>")?;
        assert!(empty.cloud_functions.is_empty());
        empty.validate()?;

        let encoded_empty = quick_xml::se::to_string(&NotificationConfiguration::default())?;
        assert_eq!(encoded_empty, "<NotificationConfiguration/>");

        assert!(
            NotificationConfiguration {
                cloud_functions: vec![CloudFunctionConfiguration {
                    cloud_function: String::new(),
                    events: vec!["cos:ObjectCreated:*".into()],
                    ..Default::default()
                }],
            }
            .validate()
            .is_err()
        );
        Ok(())
    }

    #[test]
    fn test_lifecycle_configuration_xml_roundtrip() -> Result<()> {
        let xml = concat!(
            "<LifecycleConfiguration>",
            "<Rule>",
            "<ID>id1</ID>",
            "<Filter><Prefix>documents/</Prefix></Filter>",
            "<Status>Enabled</Status>",
            "<Transition>",
            "<Days>100</Days>",
            "<StorageClass>ARCHIVE</StorageClass>",
            "</Transition>",
            "</Rule>",
            "<Rule>",
            "<ID>id2</ID>",
            "<Filter><Prefix>logs/</Prefix></Filter>",
            "<Status>Enabled</Status>",
            "<Expiration><Days>10</Days></Expiration>",
            "<AbortIncompleteMultipartUpload>",
            "<DaysAfterInitiation>7</DaysAfterInitiation>",
            "</AbortIncompleteMultipartUpload>",
            "</Rule>",
            "</LifecycleConfiguration>",
        );
        let cfg: LifecycleConfiguration = quick_xml::de::from_str(xml)?;
        assert_eq!(cfg.rules.len(), 2);
        assert_eq!(cfg.rules[0].id.as_deref(), Some("id1"));
        assert_eq!(
            cfg.rules[0]
                .filter
                .as_ref()
                .and_then(|f| f.prefix.as_deref()),
            Some("documents/")
        );
        assert_eq!(cfg.rules[0].transitions.len(), 1);
        assert_eq!(cfg.rules[0].transitions[0].days, Some(100));
        assert_eq!(
            cfg.rules[0].transitions[0].storage_class.as_deref(),
            Some("ARCHIVE")
        );
        assert_eq!(
            cfg.rules[1].expiration.as_ref().and_then(|e| e.days),
            Some(10)
        );
        assert_eq!(
            cfg.rules[1]
                .abort_incomplete_multipart_upload
                .as_ref()
                .map(|a| a.days_after_initiation),
            Some(7)
        );

        let encoded = quick_xml::se::to_string(&cfg)?;
        let again: LifecycleConfiguration = quick_xml::de::from_str(&encoded)?;
        assert_eq!(again.rules.len(), 2);
        Ok(())
    }

    #[test]
    fn test_bucket_policy_json_roundtrip() -> Result<()> {
        let json = r#"{
            "version": "2.0",
            "Statement": [{
                "Sid": "policy01",
                "Principal": {"qcs": ["qcs::cam::uin/100000000001:uin/100000000001"]},
                "Effect": "allow",
                "Action": ["name/cos:GetBucket"],
                "Resource": ["qcs::cos:ap-guangzhou:uid/1250000000:examplebucket-1250000000/*"]
            }]
        }"#;
        let policy: BucketPolicy = serde_json::from_str(json)?;
        assert_eq!(policy.version, "2.0");
        assert_eq!(policy.statement.len(), 1);
        assert_eq!(policy.statement[0].sid.as_deref(), Some("policy01"));
        assert_eq!(policy.statement[0].effect, "allow");
        assert_eq!(
            policy.statement[0].action,
            vec!["name/cos:GetBucket".to_string()]
        );

        // lowercase alias
        let lower =
            r#"{"version":"2.0","statement":[{"effect":"allow","action":["a"],"resource":["r"]}]}"#;
        let p2: BucketPolicy = serde_json::from_str(lower)?;
        assert_eq!(p2.statement[0].effect, "allow");

        let encoded = serde_json::to_string(&policy)?;
        assert!(encoded.contains("\"Statement\""));
        assert!(encoded.contains("\"version\""));
        Ok(())
    }

    #[test]
    fn test_referer_configuration_xml_roundtrip() -> Result<()> {
        let xml = concat!(
            "<RefererConfiguration>",
            "<Status>Enabled</Status>",
            "<RefererType>White-List</RefererType>",
            "<DomainList>",
            "<Domain>*.qq.com</Domain>",
            "<Domain>*.qcloud.com</Domain>",
            "</DomainList>",
            "<EmptyReferConfiguration>Allow</EmptyReferConfiguration>",
            "</RefererConfiguration>",
        );
        let cfg: RefererConfiguration = quick_xml::de::from_str(xml)?;
        assert_eq!(cfg.status, "Enabled");
        assert_eq!(cfg.referer_type, "White-List");
        assert_eq!(cfg.domain_list.domains, vec!["*.qq.com", "*.qcloud.com"]);
        assert_eq!(cfg.empty_refer_configuration.as_deref(), Some("Allow"));

        let encoded = quick_xml::se::to_string(&cfg)?;
        let again: RefererConfiguration = quick_xml::de::from_str(&encoded)?;
        assert_eq!(again.domain_list.domains.len(), 2);
        assert_eq!(again.empty_refer_configuration.as_deref(), Some("Allow"));
        Ok(())
    }

    #[test]
    fn test_website_configuration_xml_roundtrip() -> Result<()> {
        let xml = concat!(
            "<WebsiteConfiguration>",
            "<IndexDocument><Suffix>index.html</Suffix></IndexDocument>",
            "<RedirectAllRequestsTo><Protocol>https</Protocol></RedirectAllRequestsTo>",
            "<ErrorDocument><Key>pages/error.html</Key></ErrorDocument>",
            "<RoutingRules>",
            "<RoutingRule>",
            "<Condition><HttpErrorCodeReturnedEquals>404</HttpErrorCodeReturnedEquals></Condition>",
            "<Redirect><ReplaceKeyWith>pages/404.html</ReplaceKeyWith></Redirect>",
            "</RoutingRule>",
            "<RoutingRule>",
            "<Condition><KeyPrefixEquals>article/</KeyPrefixEquals></Condition>",
            "<Redirect>",
            "<Protocol>https</Protocol>",
            "<ReplaceKeyPrefixWith>archived/</ReplaceKeyPrefixWith>",
            "</Redirect>",
            "</RoutingRule>",
            "</RoutingRules>",
            "</WebsiteConfiguration>",
        );
        let cfg: WebsiteConfiguration = quick_xml::de::from_str(xml)?;
        assert_eq!(cfg.index_document.suffix, "index.html");
        assert_eq!(
            cfg.redirect_all_requests_to
                .as_ref()
                .and_then(|r| r.protocol.as_deref()),
            Some("https")
        );
        assert_eq!(
            cfg.error_document.as_ref().and_then(|e| e.key.as_deref()),
            Some("pages/error.html")
        );
        let rules = cfg.routing_rules.as_ref().unwrap();
        assert_eq!(rules.rules.len(), 2);
        assert_eq!(
            rules.rules[0].condition.http_error_code_returned_equals,
            Some(404)
        );
        assert_eq!(
            rules.rules[1].redirect.replace_key_prefix_with.as_deref(),
            Some("archived/")
        );

        let encoded = quick_xml::se::to_string(&cfg)?;
        let again: WebsiteConfiguration = quick_xml::de::from_str(&encoded)?;
        assert_eq!(again.routing_rules.as_ref().unwrap().rules.len(), 2);
        Ok(())
    }

    #[test]
    fn test_domain_configuration_xml_roundtrip() -> Result<()> {
        let xml = concat!(
            "<DomainConfiguration>",
            "<DomainRule>",
            "<Status>ENABLED</Status>",
            "<Name>cos.cloud.tencent.com</Name>",
            "<Type>REST</Type>",
            "</DomainRule>",
            "<DomainRule>",
            "<Status>ENABLED</Status>",
            "<Name>www.cos.cloud.tencent.com</Name>",
            "<Type>WEBSITE</Type>",
            "<ForcedReplacement>CNAME</ForcedReplacement>",
            "</DomainRule>",
            "</DomainConfiguration>",
        );
        let cfg: DomainConfiguration = quick_xml::de::from_str(xml)?;
        assert_eq!(cfg.rules.len(), 2);
        assert_eq!(cfg.rules[0].status, "ENABLED");
        assert_eq!(cfg.rules[0].name, "cos.cloud.tencent.com");
        assert_eq!(cfg.rules[0].domain_type, "REST");
        assert_eq!(cfg.rules[1].domain_type, "WEBSITE");
        assert_eq!(cfg.rules[1].forced_replacement.as_deref(), Some("CNAME"));

        let encoded = quick_xml::se::to_string(&cfg)?;
        assert!(encoded.contains("<Type>REST</Type>"));
        assert!(encoded.contains("<ForcedReplacement>CNAME</ForcedReplacement>"));
        let again: DomainConfiguration = quick_xml::de::from_str(&encoded)?;
        assert_eq!(again.rules.len(), 2);
        assert_eq!(again.rules[1].name, "www.cos.cloud.tencent.com");
        Ok(())
    }

    #[test]
    fn test_origin_configuration_xml_roundtrip() -> Result<()> {
        let xml = concat!(
            "<OriginConfiguration>",
            "<OriginRule>",
            "<RulePriority>1</RulePriority>",
            "<OriginType>Mirror</OriginType>",
            "<OriginCondition>",
            "<HTTPStatusCode>404</HTTPStatusCode>",
            "</OriginCondition>",
            "<OriginParameter>",
            "<Protocol>HTTP</Protocol>",
            "<FollowQueryString>false</FollowQueryString>",
            "<HttpHeader>",
            "<NewHttpHeaders>",
            "<Header><Key>x-cos</Key><Value>exampleHeader</Value></Header>",
            "</NewHttpHeaders>",
            "<FollowHttpHeaders>",
            "<Header><Key>exampleHeaderKey</Key></Header>",
            "</FollowHttpHeaders>",
            "</HttpHeader>",
            "<FollowRedirection>true</FollowRedirection>",
            "<HttpRedirectCode>302</HttpRedirectCode>",
            "</OriginParameter>",
            "<OriginInfo>",
            "<HostInfo>",
            "<HostName>examplebucket1-1250000000.cos.ap-shanghai.myqcloud.com</HostName>",
            "<Weight>10</Weight>",
            "<StandbyHostName_1>hostname1</StandbyHostName_1>",
            "<StandbyHostName_2>hostname2</StandbyHostName_2>",
            "</HostInfo>",
            "<HostInfo>",
            "<HostName>examplebucket2-1250000000.cos.ap-shanghai.myqcloud.com</HostName>",
            "<Weight>2</Weight>",
            "</HostInfo>",
            "</OriginInfo>",
            "</OriginRule>",
            "</OriginConfiguration>",
        );
        let cfg: OriginConfiguration = quick_xml::de::from_str(xml)?;
        assert_eq!(cfg.rules.len(), 1);
        assert_eq!(cfg.rules[0].origin_type, "Mirror");
        assert_eq!(cfg.rules[0].origin_condition.http_status_code, "404");
        assert_eq!(cfg.rules[0].origin_parameter.protocol, "HTTP");
        assert_eq!(
            cfg.rules[0].origin_parameter.follow_query_string,
            Some(false)
        );
        assert_eq!(cfg.rules[0].origin_info.host_infos.len(), 2);
        assert_eq!(
            cfg.rules[0].origin_info.host_infos[0].host_name.as_deref(),
            Some("examplebucket1-1250000000.cos.ap-shanghai.myqcloud.com")
        );
        assert_eq!(cfg.rules[0].origin_info.host_infos[0].weight, Some(10));
        assert_eq!(
            cfg.rules[0].origin_info.host_infos[0].standby_hosts.len(),
            2
        );
        assert_eq!(
            cfg.rules[0].origin_info.host_infos[0].standby_hosts[0].index,
            1
        );
        assert_eq!(
            cfg.rules[0].origin_info.host_infos[0].standby_hosts[0].host_name,
            "hostname1"
        );

        let encoded = quick_xml::se::to_string(&cfg)?;
        assert!(encoded.contains("<StandbyHostName_1>hostname1</StandbyHostName_1>"));
        assert!(encoded.contains("<StandbyHostName_2>hostname2</StandbyHostName_2>"));
        let again: OriginConfiguration = quick_xml::de::from_str(&encoded)?;
        assert_eq!(
            again.rules[0].origin_info.host_infos[0].standby_hosts.len(),
            2
        );
        assert_eq!(
            again.rules[0].origin_info.host_infos[1]
                .host_name
                .as_deref(),
            Some("examplebucket2-1250000000.cos.ap-shanghai.myqcloud.com")
        );
        Ok(())
    }

    #[test]
    fn test_intelligent_tiering_xml_roundtrip() -> Result<()> {
        let default_xml = concat!(
            "<IntelligentTieringConfiguration>",
            "<Id>default</Id>",
            "<Status>Enabled</Status>",
            "<Tiering>",
            "<AccessTier>INFREQUENT</AccessTier>",
            "<Days>30</Days>",
            "<RequestFrequent>1</RequestFrequent>",
            "</Tiering>",
            "</IntelligentTieringConfiguration>",
        );
        let default_cfg: IntelligentTieringConfiguration = quick_xml::de::from_str(default_xml)?;
        assert_eq!(default_cfg.id, "default");
        assert_eq!(default_cfg.tierings[0].access_tier, "INFREQUENT");
        assert_eq!(default_cfg.tierings[0].days, 30);
        assert_eq!(default_cfg.tierings[0].request_frequent, Some(1));

        let archive_xml = concat!(
            "<IntelligentTieringConfiguration>",
            "<Id>rule1</Id>",
            "<Status>Enabled</Status>",
            "<Filter><Prefix>folder1/</Prefix></Filter>",
            "<Tiering>",
            "<AccessTier>ARCHIVE_ACCESS</AccessTier>",
            "<Days>100</Days>",
            "</Tiering>",
            "<Tiering>",
            "<AccessTier>DEEP_ARCHIVE_ACCESS</AccessTier>",
            "<Days>200</Days>",
            "</Tiering>",
            "</IntelligentTieringConfiguration>",
        );
        let archive: IntelligentTieringConfiguration = quick_xml::de::from_str(archive_xml)?;
        assert_eq!(archive.id, "rule1");
        assert_eq!(
            archive.filter.as_ref().and_then(|f| f.prefix.as_deref()),
            Some("folder1/")
        );
        assert_eq!(archive.tierings.len(), 2);

        let list_xml = format!(
            "<ListBucketIntelligentTieringConfigurationOutput>{default_xml}{archive_xml}</ListBucketIntelligentTieringConfigurationOutput>"
        );
        let list: ListBucketIntelligentTieringConfigurations = quick_xml::de::from_str(&list_xml)?;
        assert_eq!(list.configurations.len(), 2);
        assert_eq!(list.configurations[0].id, "default");
        assert_eq!(list.configurations[1].id, "rule1");
        Ok(())
    }

    #[test]
    fn test_inventory_configuration_xml_roundtrip() -> Result<()> {
        let xml = concat!(
            "<InventoryConfiguration>",
            "<Id>list1</Id>",
            "<IsEnabled>true</IsEnabled>",
            "<Destination>",
            "<COSBucketDestination>",
            "<Format>CSV</Format>",
            "<AccountId>100000000001</AccountId>",
            "<Bucket>qcs::cos:ap-guangzhou::examplebucket-1250000000</Bucket>",
            "<Prefix>list1</Prefix>",
            "<Encryption><SSE-COS/></Encryption>",
            "</COSBucketDestination>",
            "</Destination>",
            "<Schedule><Frequency>Daily</Frequency></Schedule>",
            "<Filter>",
            "<Prefix>myPrefix</Prefix>",
            "<Period><StartTime>1568688761</StartTime><EndTime>1568688762</EndTime></Period>",
            "</Filter>",
            "<IncludedObjectVersions>All</IncludedObjectVersions>",
            "<OptionalFields>",
            "<Field>Size</Field>",
            "<Field>ETag</Field>",
            "</OptionalFields>",
            "</InventoryConfiguration>",
        );
        let cfg: InventoryConfiguration = quick_xml::de::from_str(xml)?;
        assert_eq!(cfg.id, "list1");
        assert_eq!(cfg.is_enabled, Some(true));
        assert_eq!(cfg.destination.cos_bucket_destination.format, "CSV");
        assert!(
            cfg.destination
                .cos_bucket_destination
                .encryption
                .as_ref()
                .and_then(|e| e.sse_cos.as_ref())
                .is_some()
        );
        assert_eq!(
            cfg.schedule.as_ref().map(|s| s.frequency.as_str()),
            Some("Daily")
        );
        assert_eq!(
            cfg.filter.as_ref().and_then(|f| f.prefix.as_deref()),
            Some("myPrefix")
        );
        assert_eq!(
            cfg.optional_fields.as_ref().map(|f| f.fields.len()),
            Some(2)
        );

        let encoded = quick_xml::se::to_string(&cfg)?;
        let again: InventoryConfiguration = quick_xml::de::from_str(&encoded)?;
        assert_eq!(again.id, "list1");
        assert_eq!(again.is_enabled, Some(true));
        Ok(())
    }

    #[test]
    fn test_list_inventory_and_post_result_xml() -> Result<()> {
        let list_xml = concat!(
            "<ListInventoryConfigurationResult>",
            "<InventoryConfiguration>",
            "<Id>list1</Id>",
            "<IsEnabled>true</IsEnabled>",
            "<Destination><COSBucketDestination>",
            "<Format>CSV</Format>",
            "<Bucket>qcs::cos:ap-beijing::examplebucket-1250000000</Bucket>",
            "</COSBucketDestination></Destination>",
            "<Schedule><Frequency>Daily</Frequency></Schedule>",
            "<IncludedObjectVersions>All</IncludedObjectVersions>",
            "</InventoryConfiguration>",
            "<IsTruncated>false</IsTruncated>",
            "</ListInventoryConfigurationResult>",
        );
        let list: ListInventoryConfigurationResult = quick_xml::de::from_str(list_xml)?;
        assert_eq!(list.configurations.len(), 1);
        assert!(!list.is_truncated);

        let post_xml = "<PostInventoryResult><JobId>job-123</JobId></PostInventoryResult>";
        let post: PostInventoryResult = quick_xml::de::from_str(post_xml)?;
        assert_eq!(post.job_id, "job-123");
        Ok(())
    }

    #[test]
    fn test_object_lock_configuration_xml_roundtrip() -> Result<()> {
        use crate::Validate;

        let enabled_only = concat!(
            "<ObjectLockConfiguration>",
            "<ObjectLockEnabled>Enabled</ObjectLockEnabled>",
            "</ObjectLockConfiguration>",
        );
        let cfg: ObjectLockConfiguration = quick_xml::de::from_str(enabled_only)?;
        assert_eq!(cfg.object_lock_enabled, "Enabled");
        assert!(cfg.rule.is_none());

        let with_rule = concat!(
            "<ObjectLockConfiguration>",
            "<ObjectLockEnabled>Enabled</ObjectLockEnabled>",
            "<Rule>",
            "<DefaultRetention>",
            "<Mode>COMPLIANCE</Mode>",
            "<Days>30</Days>",
            "</DefaultRetention>",
            "</Rule>",
            "</ObjectLockConfiguration>",
        );
        let cfg: ObjectLockConfiguration = quick_xml::de::from_str(with_rule)?;
        let rule = cfg.rule.as_ref().expect("rule");
        assert_eq!(rule.default_retention.days, 30);
        assert_eq!(rule.default_retention.mode.as_deref(), Some("COMPLIANCE"));

        let encoded = quick_xml::se::to_string(&ObjectLockConfiguration {
            object_lock_enabled: "Enabled".into(),
            rule: Some(ObjectLockRule {
                default_retention: ObjectLockDefaultRetention {
                    days: 10,
                    mode: Some("COMPLIANCE".into()),
                },
            }),
        })?;
        assert!(encoded.contains("<ObjectLockEnabled>Enabled</ObjectLockEnabled>"));
        assert!(encoded.contains("<Days>10</Days>"));
        assert!(encoded.contains("<Mode>COMPLIANCE</Mode>"));

        ObjectLockConfiguration {
            object_lock_enabled: "Enabled".into(),
            rule: Some(ObjectLockRule {
                default_retention: ObjectLockDefaultRetention {
                    days: 1,
                    mode: None,
                },
            }),
        }
        .validate()?;

        assert!(
            ObjectLockConfiguration {
                object_lock_enabled: "Disabled".into(),
                rule: None,
            }
            .validate()
            .is_err()
        );
        assert!(
            ObjectLockConfiguration {
                object_lock_enabled: "Enabled".into(),
                rule: Some(ObjectLockRule {
                    default_retention: ObjectLockDefaultRetention {
                        days: 0,
                        mode: None,
                    },
                }),
            }
            .validate()
            .is_err()
        );
        Ok(())
    }

    #[test]
    fn test_versioning_configuration_xml_roundtrip() -> Result<()> {
        let enabled: VersioningConfiguration = quick_xml::de::from_str(
            "<VersioningConfiguration><Status>Enabled</Status></VersioningConfiguration>",
        )?;
        assert_eq!(enabled.status.as_deref(), Some("Enabled"));

        let empty: VersioningConfiguration =
            quick_xml::de::from_str("<VersioningConfiguration></VersioningConfiguration>")?;
        assert_eq!(empty.status, None);

        let encoded = quick_xml::se::to_string(&VersioningConfiguration {
            status: Some("Suspended".into()),
        })?;
        assert!(encoded.contains("<Status>Suspended</Status>"));
        Ok(())
    }

    #[test]
    fn test_replication_configuration_xml_roundtrip() -> Result<()> {
        let xml = concat!(
            "<ReplicationConfiguration>",
            "<Role>qcs::cam::uin/100000000001:uin/100000000001</Role>",
            "<Rule>",
            "<Status>Enabled</Status>",
            "<ID>RuleId_01</ID>",
            "<Prefix>testPrefix</Prefix>",
            "<Priority>1</Priority>",
            "<Destination>",
            "<Bucket>qcs::cos:ap-guangzhou::destinationbucket-1250000000</Bucket>",
            "<StorageClass>STANDARD</StorageClass>",
            "</Destination>",
            "</Rule>",
            "</ReplicationConfiguration>",
        );
        let cfg: ReplicationConfiguration = quick_xml::de::from_str(xml)?;
        assert!(cfg.role.contains("100000000001"));
        assert_eq!(cfg.rules.len(), 1);
        assert_eq!(cfg.rules[0].id.as_deref(), Some("RuleId_01"));
        assert_eq!(cfg.rules[0].prefix.as_deref(), Some("testPrefix"));
        assert_eq!(cfg.rules[0].priority, Some(1));

        let encoded = quick_xml::se::to_string(&cfg)?;
        let again: ReplicationConfiguration = quick_xml::de::from_str(&encoded)?;
        assert_eq!(
            again.rules[0].destination.storage_class.as_deref(),
            Some("STANDARD")
        );
        Ok(())
    }

    #[test]
    fn test_bucket_location_result_xml() -> Result<()> {
        let xml = "<LocationConstraint>ap-beijing</LocationConstraint>";
        let result: BucketLocationResult = quick_xml::de::from_str(xml)?;
        assert_eq!(result.location, Region::Beijing);

        let empty: BucketLocationResult =
            quick_xml::de::from_str("<LocationConstraint></LocationConstraint>")?;
        assert_eq!(empty.location, Region::default());
        Ok(())
    }

    #[test]
    fn test_logging_accelerate_encryption_xml_roundtrip() -> Result<()> {
        let logging_xml = concat!(
            "<BucketLoggingStatus>",
            "<LoggingEnabled>",
            "<TargetBucket>examplebucket-1250000000</TargetBucket>",
            "<TargetPrefix>prefix/</TargetPrefix>",
            "</LoggingEnabled>",
            "</BucketLoggingStatus>",
        );
        let logging: BucketLoggingStatus = quick_xml::de::from_str(logging_xml)?;
        assert_eq!(
            logging
                .logging_enabled
                .as_ref()
                .map(|e| e.target_bucket.as_str()),
            Some("examplebucket-1250000000")
        );

        let off: BucketLoggingStatus =
            quick_xml::de::from_str("<BucketLoggingStatus></BucketLoggingStatus>")?;
        assert!(off.logging_enabled.is_none());

        let accel: AccelerateConfiguration = quick_xml::de::from_str(
            "<AccelerateConfiguration><Status>Enabled</Status><Type>COS</Type></AccelerateConfiguration>",
        )?;
        assert_eq!(accel.status.as_deref(), Some("Enabled"));
        assert_eq!(accel.r#type.as_deref(), Some("COS"));

        let enc_xml = concat!(
            "<ServerSideEncryptionConfiguration>",
            "<Rule><ApplyServerSideEncryptionByDefault>",
            "<SSEAlgorithm>AES256</SSEAlgorithm>",
            "</ApplyServerSideEncryptionByDefault></Rule>",
            "</ServerSideEncryptionConfiguration>",
        );
        let enc: ServerSideEncryptionConfiguration = quick_xml::de::from_str(enc_xml)?;
        assert_eq!(enc.rules.len(), 1);
        assert_eq!(
            enc.rules[0]
                .apply_server_side_encryption_by_default
                .sse_algorithm,
            "AES256"
        );
        Ok(())
    }
}
