use anyhow::Result;
use tencent_cloud_cos::{
    AclHeaderOptions, Region,
    bucket::{
        ApplyServerSideEncryptionByDefault, BucketLoggingStatus, BucketPolicy,
        BucketPolicyPrincipal, BucketPolicyStatement, BucketPutAclOptions, CorsConfiguration,
        CorsRule, DomainConfiguration, DomainRule, IntelligentTieringConfiguration,
        IntelligentTieringFilter, IntelligentTieringTiering, InventoryConfiguration,
        InventoryCosBucketDestination, InventoryDestination, InventoryFilter,
        InventoryOptionalFields, InventorySchedule, LifecycleConfiguration, LifecycleExpiration,
        LifecycleFilter, LifecycleRule, LifecycleTransition, LoggingEnabled, OriginCondition,
        OriginConfiguration, OriginHostInfo, OriginInfo, OriginParameter, OriginRule,
        RefererConfiguration, RefererDomainList, ServerSideEncryptionConfiguration,
        ServerSideEncryptionRule, WebsiteConfiguration, WebsiteErrorDocument, WebsiteIndexDocument,
        WebsiteRoutingCondition, WebsiteRoutingRedirect, WebsiteRoutingRule, WebsiteRoutingRules,
    },
    is_cos_error, is_not_found_error,
    object::{
        ACL_GROUP_ALL_USERS, AccessControlList, AccessControlPolicy, Grant, Grantee, Tag, Tagging,
    },
    service::ServiceGetOptions,
};

mod common;

/// 测试存储桶是否存在
#[tokio::test]
async fn bucket_exist() -> Result<()> {
    common::init_tracing();
    let mut client = common::get_client()?;
    client.set_bucket_url("not-exist-10000", Region::Chengdu, true)?;

    let result = client.bucket().is_exist().await?;
    assert!(!result);

    Ok(())
}

/// 列举所有存储桶
#[tokio::test]
async fn list_buckets() -> Result<()> {
    common::init_tracing();
    let client = common::get_client()?;

    let bucket_name = std::env::var("TENCENT_COS_BUCKET").expect("TENCENT_COS_BUCKET not set");

    // 列出所有存储桶
    let page_count = 2;
    let mut marker: Option<String> = None;
    let mut buckets = vec![];
    loop {
        let opts = ServiceGetOptions::builder()
            .max_keys(page_count)
            .maybe_marker(marker.clone())
            .build();
        let result = client.service().get(Some(opts)).await?;
        for bucket in result.data.buckets.bucket {
            buckets.push(bucket.name);
        }
        if result.data.is_truncated {
            marker = Some(result.data.next_marker);
        } else {
            break;
        }
    }

    assert!(buckets.contains(&bucket_name));

    Ok(())
}

/// GET / PUT Bucket ACL
#[tokio::test]
async fn bucket_acl() -> Result<()> {
    common::init_tracing();
    let _guard = common::lock_bucket_config().await;
    let client = common::get_client()?;

    let put = client
        .bucket()
        .put_acl(
            BucketPutAclOptions::builder()
                .acl(AclHeaderOptions::builder().x_cos_acl("private").build())
                .build(),
        )
        .await?;
    assert_eq!(put.status_code, 200);

    let get = client.bucket().get_acl().await?;
    assert_eq!(get.status_code, 200);
    assert!(!get.data.owner.id.is_empty());

    // 通过 XML 覆盖：保留 owner FULL_CONTROL，并授予 AllUsers READ
    let owner = get.data.owner.clone();
    let policy = AccessControlPolicy {
        owner: owner.clone(),
        access_control_list: AccessControlList {
            grants: vec![
                Grant::builder()
                    .grantee(Grantee::canonical_user(
                        owner.id.clone(),
                        Some(owner.display_name.clone()),
                    ))
                    .permission("FULL_CONTROL")
                    .build(),
                Grant::builder()
                    .grantee(Grantee::group(ACL_GROUP_ALL_USERS))
                    .permission("READ")
                    .build(),
            ],
        },
    };
    let put_xml = client
        .bucket()
        .put_acl(
            BucketPutAclOptions::builder()
                .access_control_policy(policy)
                .build(),
        )
        .await?;
    assert_eq!(put_xml.status_code, 200);

    let get2 = client.bucket().get_acl().await?;
    let has_public_read =
        get2.data.access_control_list.grants.iter().any(|g| {
            g.permission == "READ" && g.grantee.uri.as_deref() == Some(ACL_GROUP_ALL_USERS)
        });
    assert!(has_public_read);

    // 恢复为 private，避免影响其他测试
    client
        .bucket()
        .put_acl(
            BucketPutAclOptions::builder()
                .acl(AclHeaderOptions::builder().x_cos_acl("private").build())
                .build(),
        )
        .await?;

    Ok(())
}

/// PUT / GET / DELETE Bucket cors
#[tokio::test]
async fn bucket_cors() -> Result<()> {
    common::init_tracing();
    let _guard = common::lock_bucket_config().await;
    let client = common::get_client()?;

    let cfg = CorsConfiguration {
        rules: vec![
            CorsRule::builder()
                .id("it-rule")
                .allowed_origins(vec!["https://example.com".into()])
                .allowed_methods(vec!["GET".into(), "PUT".into()])
                .allowed_headers(vec!["*".into()])
                .expose_headers(vec!["ETag".into()])
                .max_age_seconds(600)
                .build(),
        ],
        response_vary: Some(true),
    };

    let put = client.bucket().put_cors(cfg).await?;
    assert_eq!(put.status_code, 200);

    let get = client.bucket().get_cors().await?;
    assert_eq!(get.status_code, 200);
    assert_eq!(get.data.rules.len(), 1);
    assert_eq!(get.data.rules[0].id.as_deref(), Some("it-rule"));
    assert_eq!(
        get.data.rules[0].allowed_origins,
        vec!["https://example.com"]
    );
    assert!(get.data.rules[0].allowed_methods.contains(&"GET".into()));
    assert_eq!(get.data.response_vary, Some(true));

    let del = client.bucket().delete_cors().await?;
    assert_eq!(del.status_code, 204);

    Ok(())
}

/// PUT / GET / DELETE Bucket lifecycle
#[tokio::test]
async fn bucket_lifecycle() -> Result<()> {
    common::init_tracing();
    let _guard = common::lock_bucket_config().await;
    let client = common::get_client()?;

    let cfg = LifecycleConfiguration {
        rules: vec![
            LifecycleRule::builder()
                .id("sdk-it-lifecycle")
                .filter(
                    LifecycleFilter::builder()
                        .prefix("sdk-lifecycle-it/")
                        .build(),
                )
                .status("Enabled")
                .transitions(vec![
                    LifecycleTransition::builder()
                        .days(30)
                        .storage_class("STANDARD_IA")
                        .build(),
                ])
                .expiration(LifecycleExpiration::builder().days(365).build())
                .build(),
        ],
    };

    let put = client.bucket().put_lifecycle(cfg).await?;
    assert_eq!(put.status_code, 200);

    let get = client.bucket().get_lifecycle().await?;
    assert_eq!(get.status_code, 200);
    assert_eq!(get.data.rules.len(), 1);
    assert_eq!(get.data.rules[0].id.as_deref(), Some("sdk-it-lifecycle"));
    assert_eq!(get.data.rules[0].transitions[0].days, Some(30));
    assert_eq!(
        get.data.rules[0].expiration.as_ref().and_then(|e| e.days),
        Some(365)
    );

    let del = client.bucket().delete_lifecycle().await?;
    assert_eq!(del.status_code, 204);

    Ok(())
}

/// PUT / GET / DELETE Bucket policy
#[tokio::test]
async fn bucket_policy() -> Result<()> {
    common::init_tracing();
    let _guard = common::lock_bucket_config().await;
    let client = common::get_client()?;

    let bucket = std::env::var("TENCENT_COS_BUCKET")?;
    let appid = bucket
        .rsplit_once('-')
        .map(|(_, id)| id.to_string())
        .ok_or_else(|| anyhow::anyhow!("cannot parse appid from bucket name"))?;

    // 用当前 ACL owner 作为策略主体
    let acl = client.bucket().get_acl().await?;
    let owner_id = acl.data.owner.id;
    assert!(!owner_id.is_empty());

    let policy = BucketPolicy::builder()
        .version("2.0")
        .statement(vec![
            BucketPolicyStatement::builder()
                .sid("sdk-it-policy")
                .principal(BucketPolicyPrincipal::builder().qcs(vec![owner_id]).build())
                .effect("allow")
                .action(vec!["name/cos:GetBucket".into()])
                .resource(vec![format!("qcs::cos:ap-shanghai:uid/{appid}:{bucket}/*")])
                .build(),
        ])
        .build();

    let put = client.bucket().put_policy(policy).await?;
    assert!(put.status_code == 200 || put.status_code == 204);

    let get = client.bucket().get_policy().await?;
    assert_eq!(get.status_code, 200);
    assert_eq!(get.data.version, "2.0");
    assert!(!get.data.statement.is_empty());
    assert!(
        get.data
            .statement
            .iter()
            .any(|s| s.sid.as_deref() == Some("sdk-it-policy"))
    );

    let del = client.bucket().delete_policy().await?;
    assert_eq!(del.status_code, 204);

    Ok(())
}

/// PUT / GET / DELETE Bucket domain
///
/// 自定义域名需真实 CNAME；未配置 `TENCENT_COS_CUSTOM_DOMAIN` 时仅覆盖 GET/DELETE 路径。
#[tokio::test]
async fn bucket_domain() -> Result<()> {
    common::init_tracing();
    let _guard = common::lock_bucket_config().await;
    let client = common::get_client()?;

    if let Ok(name) = std::env::var("TENCENT_COS_CUSTOM_DOMAIN") {
        let cfg = DomainConfiguration {
            rules: vec![
                DomainRule::builder()
                    .status("ENABLED")
                    .name(name.clone())
                    .domain_type("REST")
                    .build(),
            ],
        };
        let put = client.bucket().put_domain(cfg).await?;
        assert_eq!(put.status_code, 200);

        let get = client.bucket().get_domain().await?;
        assert_eq!(get.status_code, 200);
        assert!(get.data.rules.iter().any(|r| r.name == name));
        assert_eq!(
            get.data
                .rules
                .iter()
                .find(|r| r.name == name)
                .map(|r| r.domain_type.as_str()),
            Some("REST")
        );

        let del = client.bucket().delete_domain().await?;
        assert_eq!(del.status_code, 204);
    } else {
        // 无域名时 GET 通常 404；DELETE 仍应成功（204）
        match client.bucket().get_domain().await {
            Ok(get) => {
                assert_eq!(get.status_code, 200);
            }
            Err(e) => {
                assert!(
                    is_not_found_error(&e) || is_cos_error(&e).is_some(),
                    "unexpected get_domain error: {e}"
                );
            }
        }
        let del = client.bucket().delete_domain().await?;
        assert_eq!(del.status_code, 204);
    }

    Ok(())
}

/// PUT / GET / DELETE Bucket origin
#[tokio::test]
async fn bucket_origin() -> Result<()> {
    common::init_tracing();
    let _guard = common::lock_bucket_config().await;
    let client = common::get_client()?;

    // 使用 Redirect 模式，避免真正拉取源站对象
    let cfg = OriginConfiguration {
        rules: vec![
            OriginRule::builder()
                .rule_priority(1)
                .origin_type("Redirect")
                .origin_condition(OriginCondition::builder().http_status_code("404").build())
                .origin_parameter(
                    OriginParameter::builder()
                        .protocol("FOLLOW")
                        .follow_query_string(true)
                        .http_redirect_code("302")
                        .build(),
                )
                .origin_info(
                    OriginInfo::builder()
                        .host_infos(vec![
                            OriginHostInfo::builder().host_name("example.com").build(),
                        ])
                        .build(),
                )
                .build(),
        ],
    };

    let put = client.bucket().put_origin(cfg).await?;
    assert_eq!(put.status_code, 200);

    let get = client.bucket().get_origin().await?;
    assert_eq!(get.status_code, 200);
    assert_eq!(get.data.rules.len(), 1);
    assert_eq!(get.data.rules[0].origin_type, "Redirect");
    assert_eq!(get.data.rules[0].origin_condition.http_status_code, "404");
    assert_eq!(
        get.data.rules[0].origin_info.host_infos[0]
            .host_name
            .as_deref(),
        Some("example.com")
    );

    let del = client.bucket().delete_origin().await?;
    assert_eq!(del.status_code, 204);

    Ok(())
}

/// PUT / GET Bucket referer
#[tokio::test]
async fn bucket_referer() -> Result<()> {
    common::init_tracing();
    let _guard = common::lock_bucket_config().await;
    let client = common::get_client()?;

    let cfg = RefererConfiguration::builder()
        .status("Enabled")
        .referer_type("White-List")
        .domain_list(
            RefererDomainList::builder()
                .domains(vec!["*.qq.com".into(), "*.qcloud.com".into()])
                .build(),
        )
        .empty_refer_configuration("Allow")
        .build();

    let put = client.bucket().put_referer(cfg).await?;
    assert_eq!(put.status_code, 200);

    let get = client.bucket().get_referer().await?;
    assert_eq!(get.status_code, 200);
    assert_eq!(get.data.status, "Enabled");
    assert_eq!(get.data.referer_type, "White-List");
    assert!(get.data.domain_list.domains.contains(&"*.qq.com".into()));
    assert_eq!(get.data.empty_refer_configuration.as_deref(), Some("Allow"));

    // 关闭防盗链，避免影响其他访问
    let off = RefererConfiguration::builder()
        .status("Disabled")
        .referer_type("White-List")
        .domain_list(
            RefererDomainList::builder()
                .domains(vec!["*.qq.com".into()])
                .build(),
        )
        .empty_refer_configuration("Deny")
        .build();
    client.bucket().put_referer(off).await?;

    Ok(())
}

/// PUT / GET / DELETE Bucket tagging
#[tokio::test]
async fn bucket_tagging() -> Result<()> {
    common::init_tracing();
    let _guard = common::lock_bucket_config().await;
    let client = common::get_client()?;

    let tagging = Tagging::from_tags([
        Tag::new("sdk-it", "referer-bucket"),
        Tag::new("env", "test"),
    ]);

    let put = client.bucket().put_tagging(tagging).await?;
    assert!(put.status_code == 200 || put.status_code == 204);

    let get = client.bucket().get_tagging().await?;
    assert_eq!(get.status_code, 200);
    assert_eq!(get.data.tag_set.tags.len(), 2);
    assert!(
        get.data
            .tag_set
            .tags
            .iter()
            .any(|t| t.key == "sdk-it" && t.value == "referer-bucket")
    );

    let del = client.bucket().delete_tagging().await?;
    assert_eq!(del.status_code, 204);

    Ok(())
}

/// PUT / GET / DELETE Bucket website
#[tokio::test]
async fn bucket_website() -> Result<()> {
    common::init_tracing();
    let _guard = common::lock_bucket_config().await;
    let client = common::get_client()?;

    let cfg = WebsiteConfiguration::builder()
        .index_document(WebsiteIndexDocument::builder().suffix("index.html").build())
        .error_document(WebsiteErrorDocument::builder().key("error.html").build())
        .routing_rules(
            WebsiteRoutingRules::builder()
                .rules(vec![
                    WebsiteRoutingRule::builder()
                        .condition(
                            WebsiteRoutingCondition::builder()
                                .http_error_code_returned_equals(404)
                                .build(),
                        )
                        .redirect(
                            WebsiteRoutingRedirect::builder()
                                .replace_key_with("404.html")
                                .build(),
                        )
                        .build(),
                ])
                .build(),
        )
        .build();

    let put = client.bucket().put_website(cfg).await?;
    assert_eq!(put.status_code, 200);

    let get = client.bucket().get_website().await?;
    assert_eq!(get.status_code, 200);
    assert_eq!(get.data.index_document.suffix, "index.html");
    assert_eq!(
        get.data
            .error_document
            .as_ref()
            .and_then(|e| e.key.as_deref()),
        Some("error.html")
    );
    assert_eq!(
        get.data
            .routing_rules
            .as_ref()
            .map(|r| r.rules.len())
            .unwrap_or(0),
        1
    );

    let del = client.bucket().delete_website().await?;
    assert_eq!(del.status_code, 204);

    Ok(())
}

/// GET / LIST / PUT / DELETE Bucket IntelligentTiering
///
/// `default` 规则不可删除；仅当桶已开启智能分层时，才创建临时归档规则做增删验证。
#[tokio::test]
async fn bucket_intelligent_tiering() -> Result<()> {
    common::init_tracing();
    let _guard = common::lock_bucket_config().await;
    let client = common::get_client()?;

    let listed = match client.bucket().list_intelligent_tiering().await {
        Ok(resp) => {
            assert_eq!(resp.status_code, 200);
            resp
        }
        Err(err)
            if is_not_found_error(&err)
                || is_cos_error(&err)
                    .is_some_and(|e| e.code == "IntelligentTieringConfigurationNotFoundError") =>
        {
            // 从未配置智能分层时，部分地域对 list 也可能返回 NotFound
            return Ok(());
        }
        Err(err) => return Err(err.into()),
    };

    match client.bucket().get_intelligent_tiering("default").await {
        Ok(get) => {
            assert_eq!(get.status_code, 200);
            assert_eq!(get.data.id, "default");
            assert_eq!(get.data.status, "Enabled");
            assert!(!get.data.tierings.is_empty());

            let rule_id = "sdk-it-archive";
            let cfg = IntelligentTieringConfiguration::builder()
                .id(rule_id)
                .status("Enabled")
                .filter(
                    IntelligentTieringFilter::builder()
                        .prefix("sdk-it-intelligent/")
                        .build(),
                )
                .tierings(vec![
                    IntelligentTieringTiering::builder()
                        .access_tier("ARCHIVE_ACCESS")
                        .days(91)
                        .build(),
                ])
                .build();

            let put = client.bucket().put_intelligent_tiering(cfg).await?;
            assert_eq!(put.status_code, 200);

            let get_rule = client.bucket().get_intelligent_tiering(rule_id).await?;
            assert_eq!(get_rule.data.id, rule_id);
            assert_eq!(get_rule.data.tierings[0].access_tier, "ARCHIVE_ACCESS");
            assert_eq!(get_rule.data.tierings[0].days, 91);

            let del = client.bucket().delete_intelligent_tiering(rule_id).await?;
            assert_eq!(del.status_code, 204);
        }
        Err(err)
            if is_not_found_error(&err)
                || is_cos_error(&err)
                    .is_some_and(|e| e.code == "IntelligentTieringConfigurationNotFoundError") =>
        {
            // 未开启智能分层：仅验证 list 可用，跳过会永久开启 default 的 PUT
            assert!(
                listed.data.configurations.is_empty()
                    || listed.data.configurations.iter().all(|c| c.id != "default")
            );
        }
        Err(err) => return Err(err.into()),
    }

    Ok(())
}

/// PUT / GET / LIST / DELETE Bucket inventory
#[tokio::test]
async fn bucket_inventory() -> Result<()> {
    common::init_tracing();
    let _guard = common::lock_bucket_config().await;
    let client = common::get_client()?;

    let bucket = std::env::var("TENCENT_COS_BUCKET")?;
    let id = "sdk-it-inventory";
    let cfg = InventoryConfiguration::builder()
        .id(id)
        .is_enabled(true)
        .destination(
            InventoryDestination::builder()
                .cos_bucket_destination(
                    InventoryCosBucketDestination::builder()
                        .format("CSV")
                        .bucket(format!("qcs::cos:ap-shanghai::{bucket}"))
                        .prefix("sdk-it-inventory-report")
                        .build(),
                )
                .build(),
        )
        .schedule(InventorySchedule::builder().frequency("Daily").build())
        .filter(
            InventoryFilter::builder()
                .prefix("sdk-it-inventory/")
                .build(),
        )
        .included_object_versions("Current")
        .optional_fields(
            InventoryOptionalFields::builder()
                .fields(vec![
                    "Size".into(),
                    "LastModifiedDate".into(),
                    "ETag".into(),
                    "StorageClass".into(),
                ])
                .build(),
        )
        .build();

    let put = client.bucket().put_inventory(cfg).await?;
    assert_eq!(put.status_code, 200);

    let get = client.bucket().get_inventory(id).await?;
    assert_eq!(get.status_code, 200);
    assert_eq!(get.data.id, id);
    assert_eq!(get.data.is_enabled, Some(true));
    assert_eq!(
        get.data.schedule.as_ref().map(|s| s.frequency.as_str()),
        Some("Daily")
    );

    let list = client.bucket().list_inventory(None).await?;
    assert_eq!(list.status_code, 200);
    assert!(list.data.configurations.iter().any(|c| c.id == id));

    let del = client.bucket().delete_inventory(id).await?;
    assert_eq!(del.status_code, 204);

    Ok(())
}

/// GET Bucket versioning（避免在测试桶上永久开启版本控制）
#[tokio::test]
async fn bucket_versioning() -> Result<()> {
    common::init_tracing();
    let _guard = common::lock_bucket_config().await;
    let client = common::get_client()?;

    let get = client.bucket().get_versioning().await?;
    assert_eq!(get.status_code, 200);
    if let Some(status) = get.data.status.as_deref() {
        assert!(status == "Enabled" || status == "Suspended", "{status}");
    }

    Ok(())
}

/// GET Bucket replication（完整 put 依赖版本控制与目标桶，此处仅做读/删幂等探活）
#[tokio::test]
async fn bucket_replication() -> Result<()> {
    common::init_tracing();
    let _guard = common::lock_bucket_config().await;
    let client = common::get_client()?;

    match client.bucket().get_replication().await {
        Ok(get) => {
            assert_eq!(get.status_code, 200);
            assert!(!get.data.role.is_empty());
        }
        Err(err)
            if is_not_found_error(&err)
                || is_cos_error(&err).is_some_and(|e| {
                    e.code.contains("ReplicationConfigurationNotFound")
                        || e.code.contains("NoSuchReplicationConfiguration")
                }) => {}
        Err(err) => return Err(err.into()),
    }

    Ok(())
}

/// PUT / GET Bucket logging
///
/// 开启日志依赖 CLS 写入授权；未授权时跳过写入，仅验证 GET。
#[tokio::test]
async fn bucket_logging() -> Result<()> {
    common::init_tracing();
    let _guard = common::lock_bucket_config().await;
    let client = common::get_client()?;

    let get0 = client.bucket().get_logging().await?;
    assert_eq!(get0.status_code, 200);

    let bucket = std::env::var("TENCENT_COS_BUCKET")?;
    let cfg = BucketLoggingStatus::builder()
        .logging_enabled(
            LoggingEnabled::builder()
                .target_bucket(&bucket)
                .target_prefix("sdk-it-access-log/")
                .build(),
        )
        .build();

    match client.bucket().put_logging(cfg).await {
        Ok(put) => {
            assert_eq!(put.status_code, 200);
            let get = client.bucket().get_logging().await?;
            let enabled = get.data.logging_enabled.expect("logging enabled");
            assert_eq!(enabled.target_bucket, bucket);
            assert_eq!(enabled.target_prefix, "sdk-it-access-log/");

            let off = client
                .bucket()
                .put_logging(BucketLoggingStatus::default())
                .await?;
            assert_eq!(off.status_code, 200);
        }
        Err(err)
            if is_cos_error(&err).is_some_and(|e| {
                e.code == "AccessDenied"
                    || e.code == "InternalError"
                    || e.message.contains("CLS")
                    || e.message.contains("logging")
            }) => {}
        Err(err) => return Err(err.into()),
    }

    Ok(())
}

/// GET Bucket accelerate（避免在测试桶上永久开启全球加速）
#[tokio::test]
async fn bucket_accelerate() -> Result<()> {
    common::init_tracing();
    let _guard = common::lock_bucket_config().await;
    let client = common::get_client()?;

    let get = client.bucket().get_accelerate().await?;
    assert_eq!(get.status_code, 200);
    if let Some(status) = get.data.status.as_deref() {
        assert!(status == "Enabled" || status == "Suspended", "{status}");
    }

    Ok(())
}

/// PUT / GET / DELETE Bucket encryption
#[tokio::test]
async fn bucket_encryption() -> Result<()> {
    common::init_tracing();
    let _guard = common::lock_bucket_config().await;
    let client = common::get_client()?;

    let cfg = ServerSideEncryptionConfiguration::builder()
        .rules(vec![
            ServerSideEncryptionRule::builder()
                .apply_server_side_encryption_by_default(
                    ApplyServerSideEncryptionByDefault::builder()
                        .sse_algorithm("AES256")
                        .build(),
                )
                .build(),
        ])
        .build();

    let put = client.bucket().put_encryption(cfg).await?;
    assert!(put.status_code == 200 || put.status_code == 204);

    let get = client.bucket().get_encryption().await?;
    assert_eq!(get.status_code, 200);
    assert_eq!(
        get.data.rules[0]
            .apply_server_side_encryption_by_default
            .sse_algorithm,
        "AES256"
    );

    let del = client.bucket().delete_encryption().await?;
    assert_eq!(del.status_code, 204);

    Ok(())
}
