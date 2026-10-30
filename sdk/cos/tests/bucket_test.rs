use anyhow::Result;
use tencent_cloud_cos::{
    AclHeaderOptions, Region,
    bucket::{
        BucketPolicy, BucketPolicyPrincipal, BucketPolicyStatement, BucketPutAclOptions,
        CorsConfiguration, CorsRule, LifecycleConfiguration, LifecycleExpiration, LifecycleFilter,
        LifecycleRule, LifecycleTransition,
    },
    object::{ACL_GROUP_ALL_USERS, AccessControlList, AccessControlPolicy, Grant, Grantee},
    service::ServiceGetOptions,
};

mod common;

/// 测试存储桶是否存在
#[tokio::test]
async fn bucket_exist() -> Result<()> {
    common::init_tracing();
    let mut client = common::get_client()?;
    client.set_bucket_url("not-exist-10000", Region::Chengdu, true);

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
