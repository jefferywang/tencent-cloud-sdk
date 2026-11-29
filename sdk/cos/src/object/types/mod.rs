mod acl;
mod append;
mod copy;
mod delete;
mod fetch;
mod get;
mod head;
mod options;
mod post;
mod put;
mod rename;
mod restore;
mod retention;
mod sse;
mod symlink;
mod tagging;

pub use acl::*;
pub use append::*;
pub use copy::*;
pub use delete::*;
pub use fetch::*;
pub use get::*;
pub use head::*;
pub use options::*;
pub use post::*;
pub use put::*;
pub use rename::*;
pub use restore::*;
pub use retention::*;
pub use sse::*;
pub use symlink::*;
pub use tagging::*;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AclHeaderOptions, CosResult, RequestParts, service::Owner};

    #[test]
    fn test_sse_enum_cos_applies_headers() -> CosResult<()> {
        let opt = ObjectPutOptions::builder()
            .sse(SseHeaderOptions::Cos(
                SseCosHeaderOptions::builder().encryption("AES256").build(),
            ))
            .build();
        let parts = RequestParts::from_options(Some(&opt))?;
        assert_eq!(parts.headers["x-cos-server-side-encryption"], "AES256");
        assert!(
            !parts
                .headers
                .contains_key("x-cos-server-side-encryption-customer-key")
        );
        Ok(())
    }

    #[test]
    fn test_sse_enum_customer_applies_headers() -> CosResult<()> {
        let opt = ObjectPutOptions::builder()
            .sse(SseHeaderOptions::Customer(
                SseCHeaderOptions::builder()
                    .customer_algorithm("AES256")
                    .customer_key("key")
                    .customer_key_md5("md5")
                    .build(),
            ))
            .build();
        let parts = RequestParts::from_options(Some(&opt))?;
        assert_eq!(
            parts.headers["x-cos-server-side-encryption-customer-algorithm"],
            "AES256"
        );
        assert_eq!(
            parts.headers["x-cos-server-side-encryption-customer-key"],
            "key"
        );
        Ok(())
    }

    #[test]
    fn test_get_options_only_sse_c() -> CosResult<()> {
        let opt = ObjectGetOptions::builder()
            .sse_c(
                SseCHeaderOptions::builder()
                    .customer_algorithm("AES256")
                    .customer_key("key")
                    .build(),
            )
            .build();
        let parts = RequestParts::from_options(Some(&opt))?;
        assert_eq!(
            parts.headers["x-cos-server-side-encryption-customer-algorithm"],
            "AES256"
        );
        assert!(!parts.headers.contains_key("x-cos-server-side-encryption"));
        Ok(())
    }

    #[test]
    fn test_get_options_byte_range() -> CosResult<()> {
        let opt = ObjectGetOptions::default().with_byte_range(0, Some(99));
        let parts = RequestParts::from_options(Some(&opt))?;
        assert_eq!(parts.headers["range"], "bytes=0-99");

        let opt = ObjectGetOptions::default().with_byte_range(100, None);
        let parts = RequestParts::from_options(Some(&opt))?;
        assert_eq!(parts.headers["range"], "bytes=100-");
        Ok(())
    }

    #[test]
    fn test_sse_resp_detect_cos() -> CosResult<()> {
        let mut headers = http::HeaderMap::new();
        headers.insert("x-cos-server-side-encryption", "AES256".parse().unwrap());

        match detect_sse(&headers)? {
            Some(SseRespHeaderEnum::SseCos(h)) => {
                assert_eq!(h.encryption.as_deref(), Some("AES256"));
            }
            other => panic!("expected SseCos, got {other:?}"),
        }
        Ok(())
    }

    #[test]
    fn test_sse_resp_detect_kms() -> CosResult<()> {
        let mut headers = http::HeaderMap::new();
        headers.insert("x-cos-server-side-encryption", "cos/kms".parse().unwrap());
        headers.insert(
            "x-cos-server-side-encryption-cos-kms-key-id",
            "key-123".parse().unwrap(),
        );

        match detect_sse(&headers)? {
            Some(SseRespHeaderEnum::SseKms(h)) => {
                assert_eq!(h.encryption.as_deref(), Some("cos/kms"));
                assert_eq!(h.kms_key_id.as_deref(), Some("key-123"));
            }
            other => panic!("expected SseKms, got {other:?}"),
        }
        Ok(())
    }

    #[test]
    fn test_sse_resp_detect_customer() -> CosResult<()> {
        let mut headers = http::HeaderMap::new();
        headers.insert(
            "x-cos-server-side-encryption-customer-algorithm",
            "AES256".parse().unwrap(),
        );
        headers.insert(
            "x-cos-server-side-encryption-customer-key-md5",
            "md5hash".parse().unwrap(),
        );

        match detect_sse(&headers)? {
            Some(SseRespHeaderEnum::SseC(h)) => {
                assert_eq!(h.customer_algorithm.as_deref(), Some("AES256"));
                assert_eq!(h.customer_key_md5.as_deref(), Some("md5hash"));
            }
            other => panic!("expected SseC, got {other:?}"),
        }
        Ok(())
    }

    #[test]
    fn test_sse_resp_none_when_no_sse_headers() -> CosResult<()> {
        let headers = http::HeaderMap::new();
        assert!(detect_sse(&headers)?.is_none());
        Ok(())
    }

    #[test]
    fn test_delete_multiple_request_xml() -> CosResult<()> {
        let req = DeleteMultipleObjectsRequest::builder()
            .quiet(false)
            .objects(vec![
                DeleteObjectIdentifier::from("example-object-1.jpg"),
                DeleteObjectIdentifier::builder()
                    .key("example-object-2.jpg")
                    .version_id("MTg0NDUxNzc2ODcwMjYyNjIwMTM")
                    .build(),
            ])
            .build();
        let xml = quick_xml::se::to_string(&req)?;
        assert_eq!(
            xml,
            concat!(
                "<Delete>",
                "<Quiet>false</Quiet>",
                "<Object><Key>example-object-1.jpg</Key></Object>",
                "<Object><Key>example-object-2.jpg</Key>",
                "<VersionId>MTg0NDUxNzc2ODcwMjYyNjIwMTM</VersionId></Object>",
                "</Delete>",
            )
        );
        Ok(())
    }

    #[test]
    fn test_delete_multiple_result_xml() -> CosResult<()> {
        let xml = r#"<DeleteResult>
            <Deleted>
                <Key>example-object-1.jpg</Key>
                <DeleteMarker>true</DeleteMarker>
                <DeleteMarkerVersionId>MTg0NDUxNzc2ODQ2NjU3ODM4NTc</DeleteMarkerVersionId>
            </Deleted>
            <Deleted>
                <Key>example-object-2.jpg</Key>
                <VersionId>MTg0NDUxNzc2ODcwMjYyNjIwMTM</VersionId>
            </Deleted>
            <Error>
                <Key>example-object-4.jpg</Key>
                <VersionId>MTg0NDUxNzc2ODQ2NjQ0NjI0MDQ</VersionId>
                <Code>PathConflict</Code>
                <Message>Path conflict.</Message>
            </Error>
        </DeleteResult>"#;
        let result: DeleteMultipleObjectsResult = quick_xml::de::from_str(xml)?;
        assert_eq!(result.deleted.len(), 2);
        assert_eq!(result.deleted[0].key, "example-object-1.jpg");
        assert_eq!(result.deleted[0].delete_marker, Some(true));
        assert_eq!(
            result.deleted[0].delete_marker_version_id.as_deref(),
            Some("MTg0NDUxNzc2ODQ2NjU3ODM4NTc")
        );
        assert_eq!(result.deleted[1].key, "example-object-2.jpg");
        assert_eq!(
            result.deleted[1].version_id.as_deref(),
            Some("MTg0NDUxNzc2ODcwMjYyNjIwMTM")
        );
        assert_eq!(result.errors.len(), 1);
        assert_eq!(result.errors[0].key, "example-object-4.jpg");
        assert_eq!(result.errors[0].code, "PathConflict");
        assert_eq!(result.errors[0].message, "Path conflict.");
        Ok(())
    }

    #[test]
    fn test_delete_multiple_result_quiet_empty() -> CosResult<()> {
        let result: DeleteMultipleObjectsResult = quick_xml::de::from_str("<DeleteResult/>")?;
        assert!(result.deleted.is_empty());
        assert!(result.errors.is_empty());
        Ok(())
    }

    #[test]
    fn test_restore_request_xml_archive() -> CosResult<()> {
        let req = RestoreObjectRequest::builder()
            .days(1)
            .cas_job_parameters(CasJobParameters::builder().tier("Expedited").build())
            .build();
        let xml = quick_xml::se::to_string(&req)?;
        assert_eq!(
            xml,
            concat!(
                "<RestoreRequest>",
                "<Days>1</Days>",
                "<CASJobParameters><Tier>Expedited</Tier></CASJobParameters>",
                "</RestoreRequest>",
            )
        );
        Ok(())
    }

    #[test]
    fn test_restore_request_xml_intelligent_tiering() -> CosResult<()> {
        // 智能分层归档层：只需 Tier，不指定 Days
        let req = RestoreObjectRequest::builder()
            .cas_job_parameters(CasJobParameters::builder().tier("Expedited").build())
            .build();
        let xml = quick_xml::se::to_string(&req)?;
        assert_eq!(
            xml,
            concat!(
                "<RestoreRequest>",
                "<CASJobParameters><Tier>Expedited</Tier></CASJobParameters>",
                "</RestoreRequest>",
            )
        );
        Ok(())
    }

    #[test]
    fn test_acl_policy_xml_roundtrip() -> CosResult<()> {
        let xml = concat!(
            r#"<AccessControlPolicy>"#,
            r#"<Owner>"#,
            r#"<ID>qcs::cam::uin/100000000001:uin/100000000001</ID>"#,
            r#"<DisplayName>100000000001</DisplayName>"#,
            r#"</Owner>"#,
            r#"<AccessControlList>"#,
            r#"<Grant>"#,
            r#"<Grantee xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" xsi:type="Group">"#,
            r#"<URI>http://cam.qcloud.com/groups/global/AllUsers</URI>"#,
            r#"</Grantee>"#,
            r#"<Permission>READ</Permission>"#,
            r#"</Grant>"#,
            r#"<Grant>"#,
            r#"<Grantee xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" xsi:type="CanonicalUser">"#,
            r#"<ID>qcs::cam::uin/100000000001:uin/100000000001</ID>"#,
            r#"<DisplayName>100000000001</DisplayName>"#,
            r#"</Grantee>"#,
            r#"<Permission>FULL_CONTROL</Permission>"#,
            r#"</Grant>"#,
            r#"</AccessControlList>"#,
            r#"</AccessControlPolicy>"#,
        );
        let policy: AccessControlPolicy = quick_xml::de::from_str(xml)?;
        assert_eq!(
            policy.owner.id,
            "qcs::cam::uin/100000000001:uin/100000000001"
        );
        assert_eq!(policy.access_control_list.grants.len(), 2);
        assert_eq!(
            policy.access_control_list.grants[0]
                .grantee
                .xsi_type
                .as_deref(),
            Some("Group")
        );
        assert_eq!(
            policy.access_control_list.grants[0].grantee.uri.as_deref(),
            Some(ACL_GROUP_ALL_USERS)
        );
        assert_eq!(policy.access_control_list.grants[0].permission, "READ");
        assert_eq!(
            policy.access_control_list.grants[1]
                .grantee
                .xsi_type
                .as_deref(),
            Some("CanonicalUser")
        );
        assert_eq!(
            policy.access_control_list.grants[1].permission,
            "FULL_CONTROL"
        );

        let encoded = quick_xml::se::to_string(&policy)?;
        let again: AccessControlPolicy = quick_xml::de::from_str(&encoded)?;
        assert_eq!(again.owner.id, policy.owner.id);
        assert_eq!(
            again.access_control_list.grants.len(),
            policy.access_control_list.grants.len()
        );
        Ok(())
    }

    #[test]
    fn test_put_acl_options_headers() -> CosResult<()> {
        let opt = ObjectPutAclOptions::builder()
            .acl(
                AclHeaderOptions::builder()
                    .x_cos_acl("public-read")
                    .x_cos_grant_read_acp(r#"id="100000000002""#)
                    .build(),
            )
            .build();
        let parts = RequestParts::from_options(Some(&opt))?;
        assert_eq!(parts.headers["x-cos-acl"], "public-read");
        assert_eq!(
            parts.headers["x-cos-grant-read-acp"],
            r#"id="100000000002""#
        );
        assert!(parts.body.is_none());
        Ok(())
    }

    #[test]
    fn test_put_acl_options_body() -> CosResult<()> {
        let policy = AccessControlPolicy {
            owner: Owner {
                id: "qcs::cam::uin/100000000001:uin/100000000001".into(),
                display_name: "100000000001".into(),
            },
            access_control_list: AccessControlList {
                grants: vec![
                    Grant::builder()
                        .grantee(Grantee::group(ACL_GROUP_ALL_USERS))
                        .permission("READ")
                        .build(),
                ],
            },
        };
        let opt = ObjectPutAclOptions::builder()
            .access_control_policy(policy)
            .build();
        let parts = RequestParts::from_options(Some(&opt))?;
        let body = std::str::from_utf8(parts.body.as_deref().unwrap_or_default()).unwrap();
        assert!(body.contains("<AccessControlPolicy>"));
        assert!(body.contains("<Permission>READ</Permission>"));
        assert!(body.contains("xsi:type"));
        assert!(parts.headers.get("x-cos-acl").is_none());
        Ok(())
    }

    #[test]
    fn test_object_retention_xml_roundtrip() -> CosResult<()> {
        use crate::Validate;

        let xml = concat!(
            "<Retention>",
            "<Mode>COMPLIANCE</Mode>",
            "<RetainUntilDate>2022-12-10T08:34:48.000Z</RetainUntilDate>",
            "</Retention>",
        );
        let retention: ObjectRetention = quick_xml::de::from_str(xml)?;
        assert_eq!(retention.mode, "COMPLIANCE");
        assert_eq!(retention.retain_until_date, "2022-12-10T08:34:48.000Z");

        let encoded = quick_xml::se::to_string(&retention)?;
        assert!(encoded.contains("<Mode>COMPLIANCE</Mode>"));
        assert!(encoded.contains("<RetainUntilDate>2022-12-10T08:34:48.000Z</RetainUntilDate>"));

        retention.validate()?;
        assert!(
            ObjectRetention {
                mode: "GOVERNANCE".into(),
                retain_until_date: "2022-12-10T08:34:48.000Z".into(),
            }
            .validate()
            .is_err()
        );
        Ok(())
    }

    #[test]
    fn test_object_append_response_headers() -> CosResult<()> {
        use crate::FromResponseHeaders;
        let mut headers = http::HeaderMap::new();
        headers.insert("x-cos-next-append-position", "4096".parse().unwrap());
        headers.insert("etag", "\"abc\"".parse().unwrap());
        let resp = ObjectAppendResponse::from_headers(&headers)?;
        assert_eq!(resp.next_append_position, Some(4096));
        assert_eq!(resp.etag.as_deref(), Some("\"abc\""));
        Ok(())
    }

    #[test]
    fn test_delete_options_rapid_recursive() -> CosResult<()> {
        let opt = ObjectDeleteOptions::builder()
            .version_id("v1")
            .delete_recursive(true)
            .build();
        let parts = RequestParts::from_options(Some(&opt))?;
        assert_eq!(parts.query.get("versionId").map(String::as_str), Some("v1"));
        assert_eq!(parts.headers["x-cos-delete-recursive"], "true");
        Ok(())
    }

    #[test]
    fn test_rename_options_forbid_overwrite() -> CosResult<()> {
        let opt = ObjectRenameOptions::builder()
            .forbid_overwrite(true)
            .build();
        let parts = RequestParts::from_options(Some(&opt))?;
        assert_eq!(parts.headers["x-cos-forbid-overwrite"], "true");
        Ok(())
    }

    #[test]
    fn test_put_symlink_options_headers() -> CosResult<()> {
        let opt = ObjectPutSymlinkOptions::builder()
            .acl(AclHeaderOptions::builder().x_cos_acl("private").build())
            .storage_class("STANDARD")
            .content_type("image/jpeg")
            .forbid_overwrite(true)
            .build();
        let parts = RequestParts::from_options(Some(&opt))?;
        assert_eq!(parts.headers["x-cos-acl"], "private");
        assert_eq!(parts.headers["x-cos-storage-class"], "STANDARD");
        assert_eq!(parts.headers["content-type"], "image/jpeg");
        assert_eq!(parts.headers["x-cos-forbid-overwrite"], "true");
        Ok(())
    }

    #[test]
    fn test_get_symlink_options_version_id() -> CosResult<()> {
        let opt = ObjectGetSymlinkOptions::builder().version_id("v1").build();
        let parts = RequestParts::from_options(Some(&opt))?;
        assert_eq!(parts.query.get("versionId").map(String::as_str), Some("v1"));
        Ok(())
    }

    #[test]
    fn test_get_symlink_response_headers() -> CosResult<()> {
        use crate::FromResponseHeaders;
        let mut headers = http::HeaderMap::new();
        headers.insert("x-cos-symlink-target", "dir/photo.jpg".parse().unwrap());
        headers.insert("etag", "\"abc\"".parse().unwrap());
        headers.insert(
            "x-cos-hash-crc64ecma",
            "16749565679157681890".parse().unwrap(),
        );
        let resp = ObjectGetSymlinkResponse::from_headers(&headers)?;
        assert_eq!(resp.symlink_target, "dir/photo.jpg");
        assert_eq!(resp.etag.as_deref(), Some("\"abc\""));
        assert_eq!(resp.crc64, Some(16749565679157681890));
        Ok(())
    }

    #[test]
    fn test_tagging_xml_roundtrip() -> CosResult<()> {
        let xml = concat!(
            "<Tagging>",
            "<TagSet>",
            "<Tag><Key>age</Key><Value>18</Value></Tag>",
            "<Tag><Key>name</Key><Value>xiaoming</Value></Tag>",
            "</TagSet>",
            "</Tagging>",
        );
        let tagging: Tagging = quick_xml::de::from_str(xml)?;
        assert_eq!(tagging.tag_set.tags.len(), 2);
        assert_eq!(tagging.tag_set.tags[0].key, "age");
        assert_eq!(tagging.tag_set.tags[0].value, "18");
        assert_eq!(tagging.tag_set.tags[1].key, "name");
        assert_eq!(tagging.tag_set.tags[1].value, "xiaoming");

        let encoded = quick_xml::se::to_string(&Tagging::from_tags([
            Tag::new("age", "18"),
            Tag::new("name", "xiaoming"),
        ]))?;
        assert_eq!(encoded, xml);
        Ok(())
    }
}
