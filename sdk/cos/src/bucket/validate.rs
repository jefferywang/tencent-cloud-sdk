//! Bucket 请求体 / 选项的 [`Validate`] 实现

use crate::{
    CosError, CosResult, Validate,
    bucket::{
        AccelerateConfiguration, BucketLoggingStatus, BucketPolicy, BucketPutAclOptions,
        BucketPutRapidOptions, CorsConfiguration, DomainConfiguration,
        IntelligentTieringConfiguration, InventoryConfiguration, LifecycleConfiguration,
        NotificationConfiguration, ObjectLockConfiguration, OriginConfiguration,
        RefererConfiguration, ReplicationConfiguration, ServerSideEncryptionConfiguration,
        VersioningConfiguration, WebsiteConfiguration,
    },
    ensure_exclusive, ensure_in_range, ensure_len_range, ensure_max_len, ensure_non_empty,
    ensure_non_empty_str, ensure_one_of, ensure_required_non_empty,
};

impl Validate for BucketPutRapidOptions {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.vpc_id, "BucketPutRapidOptions.vpc_id")?;
        ensure_non_empty_str(&self.subnet_id, "BucketPutRapidOptions.subnet_id")?;
        ensure_non_empty_str(&self.zone, "BucketPutRapidOptions.zone")?;
        Ok(())
    }
}

impl Validate for BucketPutAclOptions {
    fn validate(&self) -> CosResult<()> {
        let has_policy = self.access_control_policy.is_some();
        let has_headers = self.acl.as_ref().is_some_and(|a| !a.is_empty());
        ensure_exclusive(
            has_policy,
            has_headers,
            "put_acl requires either ACL headers or AccessControlPolicy body, exclusive",
        )?;
        if let Some(policy) = self.access_control_policy.as_ref() {
            policy.validate()?;
        }
        Ok(())
    }
}

impl Validate for CorsConfiguration {
    fn validate(&self) -> CosResult<()> {
        ensure_len_range(&self.rules, 1..=100, "CORSRule")?;
        for (i, rule) in self.rules.iter().enumerate() {
            ensure_required_non_empty(
                &rule.allowed_origins,
                &format!("CORSRule[{i}].AllowedOrigin"),
            )?;
            ensure_required_non_empty(
                &rule.allowed_methods,
                &format!("CORSRule[{i}].AllowedMethod"),
            )?;
        }
        Ok(())
    }
}

impl Validate for LifecycleConfiguration {
    fn validate(&self) -> CosResult<()> {
        ensure_len_range(&self.rules, 1..=1000, "LifecycleRule")?;
        for (i, rule) in self.rules.iter().enumerate() {
            ensure_one_of(
                &rule.status,
                &["Enabled", "Disabled"],
                &format!("LifecycleRule[{i}].Status"),
            )?;
        }
        Ok(())
    }
}

impl Validate for BucketPolicy {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty(&self.statement, "Statement")?;
        Ok(())
    }
}

impl Validate for NotificationConfiguration {
    fn validate(&self) -> CosResult<()> {
        // 空配置表示删除原有通知
        for (i, rule) in self.cloud_functions.iter().enumerate() {
            ensure_non_empty_str(
                &rule.cloud_function,
                &format!("CloudFunctionConfiguration[{i}].CloudFunction"),
            )?;
            ensure_required_non_empty(
                &rule.events,
                &format!("CloudFunctionConfiguration[{i}].Event"),
            )?;
            for (j, event) in rule.events.iter().enumerate() {
                ensure_non_empty_str(
                    event,
                    &format!("CloudFunctionConfiguration[{i}].Event[{j}]"),
                )?;
            }
            if let Some(filter) = rule.filter.as_ref()
                && let Some(key) = filter.s3_key.as_ref()
            {
                ensure_len_range(
                    &key.rules,
                    1..=2,
                    &format!("CloudFunctionConfiguration[{i}].Filter.S3Key.FilterRule"),
                )?;
                for (k, filter_rule) in key.rules.iter().enumerate() {
                    let name = filter_rule.name.as_deref().unwrap_or("");
                    ensure_one_of(
                        name,
                        &["Prefix", "Suffix"],
                        &format!(
                            "CloudFunctionConfiguration[{i}].Filter.S3Key.FilterRule[{k}].Name"
                        ),
                    )?;
                    ensure_non_empty_str(
                        filter_rule.value.as_deref().unwrap_or(""),
                        &format!(
                            "CloudFunctionConfiguration[{i}].Filter.S3Key.FilterRule[{k}].Value"
                        ),
                    )?;
                }
            }
        }
        Ok(())
    }
}

impl Validate for RefererConfiguration {
    fn validate(&self) -> CosResult<()> {
        ensure_one_of(
            &self.status,
            &["Enabled", "Disabled"],
            "RefererConfiguration.Status",
        )?;
        ensure_one_of(
            &self.referer_type,
            &["Black-List", "White-List"],
            "RefererConfiguration.RefererType",
        )?;
        ensure_non_empty(&self.domain_list.domains, "RefererConfiguration.DomainList")?;
        if let Some(empty) = self.empty_refer_configuration.as_deref() {
            ensure_one_of(
                empty,
                &["Allow", "Deny"],
                "RefererConfiguration.EmptyReferConfiguration",
            )?;
        }
        Ok(())
    }
}

impl Validate for DomainConfiguration {
    fn validate(&self) -> CosResult<()> {
        ensure_len_range(&self.rules, 1..=20, "DomainRule")?;
        for (i, rule) in self.rules.iter().enumerate() {
            let prefix = format!("DomainRule[{i}]");
            ensure_one_of(
                &rule.status,
                &["ENABLED", "DISABLED"],
                &format!("{prefix}.Status"),
            )?;
            ensure_non_empty_str(&rule.name, &format!("{prefix}.Name"))?;
            ensure_one_of(
                &rule.domain_type,
                &["REST", "WEBSITE", "ACCELERATE"],
                &format!("{prefix}.Type"),
            )?;
            if let Some(forced) = rule.forced_replacement.as_deref() {
                ensure_one_of(forced, &["CNAME"], &format!("{prefix}.ForcedReplacement"))?;
            }
        }
        Ok(())
    }
}

impl Validate for OriginConfiguration {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty(&self.rules, "OriginConfiguration.OriginRule")?;

        let mut priorities = std::collections::BTreeSet::new();
        for (i, rule) in self.rules.iter().enumerate() {
            let prefix = format!("OriginRule[{i}]");
            if !priorities.insert(rule.rule_priority) {
                return Err(CosError::InvalidParameter(format!(
                    "{prefix}.RulePriority values must be unique, duplicate {}",
                    rule.rule_priority
                )));
            }

            ensure_one_of(
                &rule.origin_type,
                &["Proxy", "Mirror", "Redirect"],
                &format!("{prefix}.OriginType"),
            )?;
            ensure_non_empty_str(
                &rule.origin_condition.http_status_code,
                &format!("{prefix}.OriginCondition.HTTPStatusCode"),
            )?;
            ensure_one_of(
                &rule.origin_parameter.protocol,
                &["HTTP", "HTTPS", "FOLLOW"],
                &format!("{prefix}.OriginParameter.Protocol"),
            )?;
            if let Some(code) = rule.origin_parameter.http_redirect_code.as_deref() {
                ensure_one_of(
                    code,
                    &["301", "302", "307"],
                    &format!("{prefix}.OriginParameter.HttpRedirectCode"),
                )?;
            }
            if rule.cache_error_code.is_some()
                && rule.origin_parameter.transparent_error_code == Some(true)
            {
                return Err(CosError::InvalidParameter(format!(
                    "{prefix}: CacheErrorCode and OriginParameter.TransparentErrorCode cannot both be set"
                )));
            }

            let host_infos = &rule.origin_info.host_infos;
            ensure_non_empty(host_infos, &format!("{prefix}.OriginInfo.HostInfo"))?;
            ensure_max_len(host_infos, 10, &format!("{prefix}.OriginInfo.HostInfo"))?;
            if rule.origin_type != "Mirror" && host_infos.len() > 1 {
                return Err(CosError::InvalidParameter(format!(
                    "{prefix}.OriginInfo.HostInfo: Proxy/Redirect allow only one HostInfo"
                )));
            }
            if rule.role.is_some() {
                if rule.origin_type != "Mirror" {
                    return Err(CosError::InvalidParameter(format!(
                        "{prefix}.Role is only supported for Mirror"
                    )));
                }
                if host_infos.len() != 1 {
                    return Err(CosError::InvalidParameter(format!(
                        "{prefix}.Role requires exactly one HostInfo"
                    )));
                }
                if !host_infos[0].standby_hosts.is_empty() {
                    return Err(CosError::InvalidParameter(format!(
                        "{prefix}.Role does not support StandbyHostName"
                    )));
                }
                if rule.origin_info.file_info.is_some() {
                    return Err(CosError::InvalidParameter(format!(
                        "{prefix}.Role does not support FileInfo"
                    )));
                }
            }

            for (j, host) in host_infos.iter().enumerate() {
                let host_prefix = format!("{prefix}.OriginInfo.HostInfo[{j}]");
                let has_public = host
                    .host_name
                    .as_deref()
                    .is_some_and(|s| !s.trim().is_empty());
                let has_private = host.private_host.is_some();
                if !has_public && !has_private {
                    return Err(CosError::InvalidParameter(format!(
                        "{host_prefix}: HostName or PrivateHost is required"
                    )));
                }
                ensure_max_len(
                    &host.standby_hosts,
                    10,
                    &format!("{host_prefix}.StandbyHostName"),
                )?;
                ensure_max_len(
                    &host.private_standby_hosts,
                    10,
                    &format!("{host_prefix}.PrivateStandbyHost"),
                )?;
                let mut standby_idx = std::collections::BTreeSet::new();
                for s in &host.standby_hosts {
                    ensure_in_range(
                        &s.index,
                        1..=10,
                        &format!("{host_prefix}.StandbyHostName.index"),
                    )?;
                    if !standby_idx.insert(s.index) {
                        return Err(CosError::InvalidParameter(format!(
                            "{host_prefix}.StandbyHostName.index must be unique, duplicate {}",
                            s.index
                        )));
                    }
                    ensure_non_empty_str(
                        &s.host_name,
                        &format!("{host_prefix}.StandbyHostName_{}", s.index),
                    )?;
                }
                let mut private_idx = std::collections::BTreeSet::new();
                for s in &host.private_standby_hosts {
                    ensure_in_range(
                        &s.index,
                        1..=10,
                        &format!("{host_prefix}.PrivateStandbyHost.index"),
                    )?;
                    if !private_idx.insert(s.index) {
                        return Err(CosError::InvalidParameter(format!(
                            "{host_prefix}.PrivateStandbyHost.index must be unique, duplicate {}",
                            s.index
                        )));
                    }
                    ensure_non_empty_str(
                        &s.host,
                        &format!("{host_prefix}.PrivateStandbyHost_{}.Host", s.index),
                    )?;
                }
            }

            if let Some(headers) = rule
                .origin_parameter
                .http_header
                .as_ref()
                .and_then(|h| h.new_http_headers.as_ref())
            {
                ensure_max_len(
                    &headers.headers,
                    10,
                    &format!("{prefix}.OriginParameter.HttpHeader.NewHttpHeaders"),
                )?;
            }
        }
        Ok(())
    }
}

impl Validate for WebsiteConfiguration {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.index_document.suffix, "IndexDocument.Suffix")?;

        if let Some(redirect) = self.redirect_all_requests_to.as_ref()
            && let Some(protocol) = redirect.protocol.as_deref()
        {
            ensure_one_of(protocol, &["https"], "RedirectAllRequestsTo.Protocol")?;
        }

        if let Some(auto) = self.auto_addressing.as_ref()
            && let Some(status) = auto.status.as_deref()
        {
            ensure_one_of(status, &["Enabled", "Disabled"], "AutoAddressing.Status")?;
        }

        if let Some(err_doc) = self.error_document.as_ref() {
            if let Some(v) = err_doc.original_http_status.as_deref() {
                ensure_one_of(
                    v,
                    &["Enabled", "Disabled"],
                    "ErrorDocument.OriginalHttpStatus",
                )?;
            }
            if let Some(v) = err_doc.charity_404.as_deref() {
                ensure_one_of(v, &["Enabled", "Disabled"], "ErrorDocument.Charity404")?;
            }
        }

        if let Some(rules) = self.routing_rules.as_ref() {
            ensure_max_len(&rules.rules, 100, "RoutingRule")?;
            for (i, rule) in rules.rules.iter().enumerate() {
                let has_code = rule.condition.http_error_code_returned_equals.is_some();
                let has_prefix = rule
                    .condition
                    .key_prefix_equals
                    .as_ref()
                    .is_some_and(|s| !s.is_empty());
                ensure_exclusive(
                    has_code,
                    has_prefix,
                    &format!(
                        "RoutingRule[{i}].Condition requires either HttpErrorCodeReturnedEquals or KeyPrefixEquals, exclusive"
                    ),
                )?;

                let has_replace = rule
                    .redirect
                    .replace_key_with
                    .as_ref()
                    .is_some_and(|s| !s.is_empty());
                let has_replace_prefix = rule
                    .redirect
                    .replace_key_prefix_with
                    .as_ref()
                    .is_some_and(|s| !s.is_empty());
                ensure_exclusive(
                    has_replace,
                    has_replace_prefix,
                    &format!(
                        "RoutingRule[{i}].Redirect requires either ReplaceKeyWith or ReplaceKeyPrefixWith, exclusive"
                    ),
                )?;

                if let Some(protocol) = rule.redirect.protocol.as_deref() {
                    ensure_one_of(
                        protocol,
                        &["https"],
                        &format!("RoutingRule[{i}].Redirect.Protocol"),
                    )?;
                }
                if let Some(v) = rule.redirect.url_redirect.as_deref() {
                    ensure_one_of(
                        v,
                        &["Enabled", "Disabled"],
                        &format!("RoutingRule[{i}].Redirect.URLRedirect"),
                    )?;
                }
            }
        }
        Ok(())
    }
}

impl Validate for IntelligentTieringConfiguration {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.id, "IntelligentTieringConfiguration.Id")?;
        ensure_one_of(
            &self.status,
            &["Enabled", "Disabled"],
            "IntelligentTieringConfiguration.Status",
        )?;
        ensure_non_empty(&self.tierings, "IntelligentTieringConfiguration.Tiering")?;

        let is_default = self.id == "default";
        if is_default && self.status != "Enabled" {
            return Err(crate::CosError::InvalidParameter(
                "IntelligentTieringConfiguration.Status must be Enabled when Id is default".into(),
            ));
        }

        for (i, tiering) in self.tierings.iter().enumerate() {
            let field = format!("Tiering[{i}].AccessTier");
            if is_default {
                ensure_one_of(&tiering.access_tier, &["INFREQUENT"], &field)?;
                if ![30, 60, 90].contains(&tiering.days) {
                    return Err(crate::CosError::InvalidParameter(format!(
                        "Tiering[{i}].Days must be 30, 60, or 90 when Id is default"
                    )));
                }
            } else {
                ensure_one_of(
                    &tiering.access_tier,
                    &["ARCHIVE_ACCESS", "DEEP_ARCHIVE_ACCESS"],
                    &field,
                )?;
                match tiering.access_tier.as_str() {
                    "ARCHIVE_ACCESS" => {
                        ensure_in_range(&tiering.days, 91..=730, &format!("Tiering[{i}].Days"))?;
                    }
                    "DEEP_ARCHIVE_ACCESS" => {
                        ensure_in_range(&tiering.days, 180..=730, &format!("Tiering[{i}].Days"))?;
                    }
                    _ => {}
                }
            }
        }

        if !is_default {
            let archive_days = self
                .tierings
                .iter()
                .find(|t| t.access_tier == "ARCHIVE_ACCESS")
                .map(|t| t.days);
            let deep_days = self
                .tierings
                .iter()
                .find(|t| t.access_tier == "DEEP_ARCHIVE_ACCESS")
                .map(|t| t.days);
            if let (Some(archive), Some(deep)) = (archive_days, deep_days)
                && deep <= archive
            {
                return Err(CosError::InvalidParameter(
                    "DEEP_ARCHIVE_ACCESS Days must be greater than ARCHIVE_ACCESS Days".into(),
                ));
            }
        }
        Ok(())
    }
}

impl InventoryConfiguration {
    /// 校验周期性清单（PUT Bucket inventory）
    pub fn validate_periodic(&self) -> CosResult<()> {
        self.validate_common()?;
        if self.is_enabled.is_none() {
            return Err(CosError::InvalidParameter(
                "InventoryConfiguration.IsEnabled is required for periodic inventory".into(),
            ));
        }
        let Some(schedule) = self.schedule.as_ref() else {
            return Err(CosError::InvalidParameter(
                "InventoryConfiguration.Schedule is required for periodic inventory".into(),
            ));
        };
        ensure_one_of(
            &schedule.frequency,
            &["Daily", "Weekly", "Monthly"],
            "Schedule.Frequency",
        )?;
        if schedule.frequency == "Monthly" {
            let Some(day) = schedule.monthly_date else {
                return Err(CosError::InvalidParameter(
                    "Schedule.MonthlyDate is required when Frequency is Monthly".into(),
                ));
            };
            ensure_in_range(&day, 1..=28, "Schedule.MonthlyDate")?;
        }
        Ok(())
    }

    /// 校验一次性清单（POST Bucket inventory）
    pub fn validate_once(&self) -> CosResult<()> {
        self.validate_common()?;
        if self.is_enabled.is_some() {
            return Err(CosError::InvalidParameter(
                "InventoryConfiguration.IsEnabled must not be set for one-time inventory".into(),
            ));
        }
        if self.schedule.is_some() {
            return Err(CosError::InvalidParameter(
                "InventoryConfiguration.Schedule must not be set for one-time inventory".into(),
            ));
        }
        Ok(())
    }

    fn validate_common(&self) -> CosResult<()> {
        ensure_inventory_id(&self.id)?;
        ensure_non_empty_str(
            &self.destination.cos_bucket_destination.format,
            "Destination.Format",
        )?;
        ensure_non_empty_str(
            &self.destination.cos_bucket_destination.bucket,
            "Destination.Bucket",
        )?;
        ensure_one_of(
            &self.included_object_versions,
            &["All", "Current"],
            "IncludedObjectVersions",
        )?;
        if let Some(fields) = self.optional_fields.as_ref() {
            ensure_non_empty(&fields.fields, "OptionalFields")?;
        }
        Ok(())
    }
}

/// 校验清单任务 id（`a-zA-Z0-9-_.`）
pub(crate) fn ensure_inventory_id(id: &str) -> CosResult<()> {
    ensure_non_empty_str(id, "id")?;
    if !id
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    {
        return Err(CosError::InvalidParameter(
            "id must only contain a-z, A-Z, 0-9, '-', '_', '.'".into(),
        ));
    }
    Ok(())
}

impl Validate for VersioningConfiguration {
    fn validate(&self) -> CosResult<()> {
        let Some(status) = self.status.as_deref() else {
            return Err(CosError::InvalidParameter(
                "VersioningConfiguration.Status is required".into(),
            ));
        };
        ensure_one_of(
            status,
            &["Enabled", "Suspended"],
            "VersioningConfiguration.Status",
        )?;
        Ok(())
    }
}

impl Validate for ObjectLockConfiguration {
    fn validate(&self) -> CosResult<()> {
        ensure_one_of(
            &self.object_lock_enabled,
            &["Enabled"],
            "ObjectLockConfiguration.ObjectLockEnabled",
        )?;
        if let Some(rule) = self.rule.as_ref() {
            ensure_in_range(
                &rule.default_retention.days,
                1..=36500,
                "ObjectLockConfiguration.Rule.DefaultRetention.Days",
            )?;
            if let Some(mode) = rule.default_retention.mode.as_deref() {
                ensure_one_of(
                    mode,
                    &["COMPLIANCE"],
                    "ObjectLockConfiguration.Rule.DefaultRetention.Mode",
                )?;
            }
        }
        Ok(())
    }
}

impl Validate for ReplicationConfiguration {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.role, "ReplicationConfiguration.Role")?;
        ensure_len_range(&self.rules, 1..=1000, "ReplicationRule")?;

        let priorities: Vec<_> = self.rules.iter().map(|r| r.priority).collect();
        let all_have = priorities.iter().all(|p| p.is_some());
        let none_have = priorities.iter().all(|p| p.is_none());
        if !all_have && !none_have {
            return Err(CosError::InvalidParameter(
                "ReplicationRule.Priority must be set on all rules or on none".into(),
            ));
        }
        if all_have {
            let mut seen = std::collections::BTreeSet::new();
            for (i, p) in priorities.into_iter().enumerate() {
                let p = p.expect("checked");
                ensure_in_range(&p, 1..=1000, &format!("ReplicationRule[{i}].Priority"))?;
                if !seen.insert(p) {
                    return Err(CosError::InvalidParameter(format!(
                        "ReplicationRule.Priority values must be unique, duplicate {p}"
                    )));
                }
            }
        }

        for (i, rule) in self.rules.iter().enumerate() {
            if let Some(status) = rule.status.as_deref() {
                ensure_one_of(
                    status,
                    &["Enabled", "Disabled"],
                    &format!("ReplicationRule[{i}].Status"),
                )?;
            }
            ensure_non_empty_str(
                &rule.destination.bucket,
                &format!("ReplicationRule[{i}].Destination.Bucket"),
            )?;

            let tag_count = rule
                .filter
                .as_ref()
                .and_then(|f| f.and.as_ref())
                .map(|a| a.tags.len())
                .unwrap_or(0);
            if tag_count > 10 {
                return Err(CosError::InvalidParameter(format!(
                    "ReplicationRule[{i}].Filter.And.Tag supports at most 10 entries"
                )));
            }
            if tag_count > 0 {
                let dm = rule
                    .delete_marker_replication
                    .as_ref()
                    .and_then(|d| d.status.as_deref());
                if dm != Some("Disabled") {
                    return Err(CosError::InvalidParameter(format!(
                        "ReplicationRule[{i}].DeleteMarkerReplication.Status must be Disabled when Tag filter is set"
                    )));
                }
            }

            if let Some(dm) = rule
                .delete_marker_replication
                .as_ref()
                .and_then(|d| d.status.as_deref())
            {
                ensure_one_of(
                    dm,
                    &["Enabled", "Disabled"],
                    &format!("ReplicationRule[{i}].DeleteMarkerReplication.Status"),
                )?;
            }

            if let Some(sse) = rule
                .source_selection_criteria
                .as_ref()
                .and_then(|s| s.sse_kms_encrypted_objects.as_ref())
                .and_then(|s| s.status.as_deref())
            {
                ensure_one_of(
                    sse,
                    &["Enabled", "Disabled"],
                    &format!("ReplicationRule[{i}].SseKmsEncryptedObjects.Status"),
                )?;
                if sse == "Enabled"
                    && rule
                        .destination
                        .encryption_configuration
                        .as_ref()
                        .and_then(|e| e.replica_kms_key_id.as_ref())
                        .is_none_or(|k| k.is_empty())
                {
                    return Err(CosError::InvalidParameter(format!(
                        "ReplicationRule[{i}].Destination.EncryptionConfiguration.ReplicaKmsKeyID is required when SseKmsEncryptedObjects is Enabled"
                    )));
                }
            }
        }
        Ok(())
    }
}

impl Validate for BucketLoggingStatus {
    fn validate(&self) -> CosResult<()> {
        if let Some(enabled) = self.logging_enabled.as_ref() {
            ensure_non_empty_str(&enabled.target_bucket, "LoggingEnabled.TargetBucket")?;
            ensure_non_empty_str(&enabled.target_prefix, "LoggingEnabled.TargetPrefix")?;
        }
        Ok(())
    }
}

impl Validate for AccelerateConfiguration {
    fn validate(&self) -> CosResult<()> {
        let Some(status) = self.status.as_deref() else {
            return Err(CosError::InvalidParameter(
                "AccelerateConfiguration.Status is required".into(),
            ));
        };
        ensure_one_of(
            status,
            &["Enabled", "Suspended"],
            "AccelerateConfiguration.Status",
        )?;
        Ok(())
    }
}

impl Validate for ServerSideEncryptionConfiguration {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty(&self.rules, "ServerSideEncryptionConfiguration.Rule")?;
        for (i, rule) in self.rules.iter().enumerate() {
            let alg = &rule.apply_server_side_encryption_by_default.sse_algorithm;
            ensure_one_of(
                alg,
                &["AES256", "SM4", "KMS"],
                &format!("Rule[{i}].SSEAlgorithm"),
            )?;
            if let Some(kms_alg) = rule
                .apply_server_side_encryption_by_default
                .kms_algorithm
                .as_deref()
            {
                ensure_one_of(
                    kms_alg,
                    &["AES256", "SM4"],
                    &format!("Rule[{i}].KMSAlgorithm"),
                )?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bucket::RefererDomainList;

    #[test]
    fn test_referer_validate() {
        let ok = RefererConfiguration::builder()
            .status("Enabled")
            .referer_type("White-List")
            .domain_list(
                RefererDomainList::builder()
                    .domains(vec!["*.qq.com".into()])
                    .build(),
            )
            .build();
        assert!(ok.validate().is_ok());

        let bad = RefererConfiguration::builder()
            .status("Maybe")
            .referer_type("White-List")
            .domain_list(
                RefererDomainList::builder()
                    .domains(vec!["*.qq.com".into()])
                    .build(),
            )
            .build();
        let err = bad.validate().unwrap_err().to_string();
        assert!(err.contains("Enabled or Disabled"), "{err}");
    }

    #[test]
    fn test_domain_validate() {
        use crate::bucket::DomainRule;

        let ok = DomainConfiguration {
            rules: vec![
                DomainRule::builder()
                    .status("ENABLED")
                    .name("www.example.com")
                    .domain_type("REST")
                    .build(),
            ],
        };
        assert!(ok.validate().is_ok());

        let bad = DomainConfiguration {
            rules: vec![
                DomainRule::builder()
                    .status("ON")
                    .name("www.example.com")
                    .domain_type("REST")
                    .build(),
            ],
        };
        let err = bad.validate().unwrap_err().to_string();
        assert!(err.contains("Status"), "{err}");
    }

    #[test]
    fn test_origin_validate() {
        use crate::bucket::{
            OriginCondition, OriginHostInfo, OriginInfo, OriginParameter, OriginRule,
        };

        let ok = OriginConfiguration {
            rules: vec![
                OriginRule::builder()
                    .rule_priority(1)
                    .origin_type("Proxy")
                    .origin_condition(OriginCondition::builder().http_status_code("404").build())
                    .origin_parameter(OriginParameter::builder().protocol("FOLLOW").build())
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
        assert!(ok.validate().is_ok());

        let bad_type = OriginConfiguration {
            rules: vec![
                OriginRule::builder()
                    .rule_priority(1)
                    .origin_type("Async")
                    .origin_condition(OriginCondition::builder().http_status_code("404").build())
                    .origin_parameter(OriginParameter::builder().protocol("FOLLOW").build())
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
        let err = bad_type.validate().unwrap_err().to_string();
        assert!(err.contains("OriginType"), "{err}");
    }

    #[test]
    fn test_cors_validate_requires_rule_fields() {
        let rule = crate::bucket::CorsRule {
            allowed_methods: vec!["GET".into()],
            ..Default::default()
        };
        let cfg = CorsConfiguration {
            rules: vec![rule],
            response_vary: None,
        };
        let err = cfg.validate().unwrap_err().to_string();
        assert!(err.contains("AllowedOrigin is required"), "{err}");
    }
}
