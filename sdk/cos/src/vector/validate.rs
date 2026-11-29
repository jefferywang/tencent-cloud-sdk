//! Vector 请求参数校验

use crate::{
    CosError, CosResult, Validate, ensure_exclusive, ensure_in_range, ensure_len_range,
    ensure_max_len, ensure_non_empty_str, ensure_one_of, ensure_str_len,
    vector::{
        CreateIndexRequest, CreateNamespaceRequest, CreateVectorBucketRequest,
        DeleteDocumentsRequest, DeleteVectorsRequest, DocumentWriteRequest, GetVectorsRequest,
        IndexIdentity, ListDocumentsRequest, ListIndexesRequest, ListNamespacesRequest,
        ListVectorBucketsRequest, ListVectorsRequest, ModifyNamespaceRequest,
        PutVectorBucketPolicyRequest, PutVectorsRequest, QueryDocumentsRequest,
        QueryVectorsRequest, VectorBucketIdentity,
    },
};

fn has_str(v: &Option<String>) -> bool {
    v.as_ref().is_some_and(|s| !s.is_empty())
}

fn ensure_any(ok: bool, message: &str) -> CosResult<()> {
    if !ok {
        return Err(CosError::InvalidParameter(message.into()));
    }
    Ok(())
}

/// 校验命名空间名称（3–63，小写字母/数字/.-，首尾字母或数字）
pub(crate) fn ensure_namespace(name: &str) -> CosResult<()> {
    ensure_str_len(name, 3..=63, "namespace")?;
    let bytes = name.as_bytes();
    let first = bytes[0];
    let last = bytes[bytes.len() - 1];
    if !(first.is_ascii_lowercase() || first.is_ascii_digit())
        || !(last.is_ascii_lowercase() || last.is_ascii_digit())
    {
        return Err(CosError::InvalidParameter(
            "namespace must start and end with a lowercase letter or digit".into(),
        ));
    }
    if name.contains("..") {
        return Err(CosError::InvalidParameter(
            "namespace must not contain '..'".into(),
        ));
    }
    if !name
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '.')
    {
        return Err(CosError::InvalidParameter(
            "namespace may only contain lowercase letters, digits, '-' and '.'".into(),
        ));
    }
    Ok(())
}

fn ensure_bucket_name(name: &str, field: &str) -> CosResult<()> {
    ensure_str_len(name, 3..=63, field)
}

fn ensure_bucket_identity(name: &Option<String>, qcs: &Option<String>) -> CosResult<()> {
    ensure_any(
        has_str(name) || has_str(qcs),
        "vector_bucket_name or vector_bucket_qcs is required",
    )?;
    if let Some(n) = name.as_ref().filter(|s| !s.is_empty()) {
        ensure_bucket_name(n, "vector_bucket_name")?;
    }
    Ok(())
}

fn ensure_index_target(
    index_qcs: &Option<String>,
    index_name: &Option<String>,
    vector_bucket_name: &Option<String>,
) -> CosResult<()> {
    if has_str(index_qcs) {
        return Ok(());
    }
    ensure_any(
        has_str(index_name) && has_str(vector_bucket_name),
        "index_qcs, or both index_name and vector_bucket_name, is required",
    )?;
    if let Some(n) = index_name.as_ref().filter(|s| !s.is_empty()) {
        ensure_str_len(n, 3..=63, "index_name")?;
    }
    if let Some(n) = vector_bucket_name.as_ref().filter(|s| !s.is_empty()) {
        ensure_bucket_name(n, "vector_bucket_name")?;
    }
    Ok(())
}

impl Validate for CreateVectorBucketRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_bucket_name(&self.vector_bucket_name, "vector_bucket_name")?;
        if let Some(mode) = self.mode.as_deref().filter(|s| !s.is_empty()) {
            ensure_one_of(mode, &["CLASSIC", "ENHANCED"], "mode")?;
        }
        if let Some(enc) = &self.encryption_configuration
            && let Some(sse) = enc.sse_type.as_deref().filter(|s| !s.is_empty())
        {
            ensure_one_of(sse, &["AES256"], "encryption_configuration.sse_type")?;
        }
        Ok(())
    }
}

impl Validate for VectorBucketIdentity {
    fn validate(&self) -> CosResult<()> {
        ensure_bucket_identity(&self.vector_bucket_name, &self.vector_bucket_qcs)
    }
}

impl Validate for ListVectorBucketsRequest {
    fn validate(&self) -> CosResult<()> {
        if let Some(max) = self.max_results {
            ensure_in_range(&max, 1..=500, "max_results")?;
        }
        if let Some(token) = self.next_token.as_deref().filter(|s| !s.is_empty()) {
            ensure_str_len(token, 1..=512, "next_token")?;
        }
        if let Some(prefix) = self.prefix.as_deref().filter(|s| !s.is_empty()) {
            ensure_str_len(prefix, 1..=63, "prefix")?;
        }
        if let Some(mode) = self.mode.as_deref().filter(|s| !s.is_empty()) {
            ensure_one_of(mode, &["CLASSIC", "ENHANCED"], "mode")?;
        }
        Ok(())
    }
}

impl Validate for PutVectorBucketPolicyRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.policy, "policy")?;
        ensure_bucket_identity(&self.vector_bucket_name, &self.vector_bucket_qcs)
    }
}

impl Validate for CreateIndexRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_bucket_identity(&self.vector_bucket_name, &self.vector_bucket_qcs)?;
        ensure_str_len(&self.index_name, 3..=63, "index_name")?;
        ensure_non_empty_str(&self.data_type, "data_type")?;
        ensure_in_range(&self.dimension, 1..=4096, "dimension")?;
        ensure_one_of(
            &self.distance_metric,
            &["euclidean", "cosine"],
            "distance_metric",
        )?;
        if let Some(meta) = &self.metadata_configuration {
            ensure_len_range(
                &meta.non_filterable_metadata_keys,
                1..=10,
                "non_filterable_metadata_keys",
            )?;
            for key in &meta.non_filterable_metadata_keys {
                ensure_str_len(key, 1..=63, "non_filterable_metadata_keys[]")?;
            }
        }
        Ok(())
    }
}

impl Validate for IndexIdentity {
    fn validate(&self) -> CosResult<()> {
        ensure_index_target(&self.index_qcs, &self.index_name, &self.vector_bucket_name)
    }
}

impl Validate for ListIndexesRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_bucket_identity(&self.vector_bucket_name, &self.vector_bucket_qcs)?;
        if let Some(max) = self.max_results {
            ensure_in_range(&max, 1..=500, "max_results")?;
        }
        Ok(())
    }
}

impl Validate for PutVectorsRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_index_target(&self.index_qcs, &self.index_name, &self.vector_bucket_name)?;
        ensure_len_range(&self.vectors, 1..=500, "vectors")?;
        for v in &self.vectors {
            ensure_str_len(&v.key, 1..=1024, "vectors[].key")?;
            if v.data.float32.is_empty() {
                return Err(CosError::InvalidParameter(
                    "vectors[].data.float32 must not be empty".into(),
                ));
            }
        }
        Ok(())
    }
}

impl Validate for GetVectorsRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_index_target(&self.index_qcs, &self.index_name, &self.vector_bucket_name)?;
        ensure_len_range(&self.keys, 1..=100, "keys")?;
        for key in &self.keys {
            ensure_str_len(key, 1..=1024, "keys[]")?;
        }
        Ok(())
    }
}

impl Validate for ListVectorsRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_index_target(&self.index_qcs, &self.index_name, &self.vector_bucket_name)?;
        if let Some(max) = self.max_results {
            ensure_in_range(&max, 1..=500, "max_results")?;
        }
        match (self.segment_count, self.segment_index) {
            (None, None) => {}
            (Some(count), Some(index)) => {
                ensure_in_range(&count, 1..=16, "segment_count")?;
                if index >= count {
                    return Err(CosError::InvalidParameter(
                        "segment_index must be less than segment_count".into(),
                    ));
                }
            }
            _ => {
                return Err(CosError::InvalidParameter(
                    "segment_count and segment_index must be set together".into(),
                ));
            }
        }
        Ok(())
    }
}

impl Validate for DeleteVectorsRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_index_target(&self.index_qcs, &self.index_name, &self.vector_bucket_name)?;
        ensure_len_range(&self.keys, 1..=500, "keys")?;
        for key in &self.keys {
            ensure_str_len(key, 1..=1024, "keys[]")?;
        }
        Ok(())
    }
}

impl Validate for QueryVectorsRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_index_target(&self.index_qcs, &self.index_name, &self.vector_bucket_name)?;
        if self.query_vector.float32.is_empty() {
            return Err(CosError::InvalidParameter(
                "query_vector.float32 must not be empty".into(),
            ));
        }
        ensure_in_range(&self.top_k, 1..=500, "top_k")?;
        Ok(())
    }
}

impl Validate for CreateNamespaceRequest {
    fn validate(&self) -> CosResult<()> {
        if let Some(pk) = self.schema.primary_key.as_deref().filter(|s| !s.is_empty())
            && !self.schema.fields.contains_key(pk)
        {
            return Err(CosError::InvalidParameter(
                "schema.primary_key must exist in schema.fields".into(),
            ));
        }
        Ok(())
    }
}

impl Validate for ListNamespacesRequest {
    fn validate(&self) -> CosResult<()> {
        if let Some(max) = self.max_results {
            ensure_in_range(&max, 1..=500, "max_results")?;
        }
        if let Some(token) = self.next_token.as_deref().filter(|s| !s.is_empty()) {
            ensure_str_len(token, 1..=512, "next_token")?;
        }
        if let Some(prefix) = self.prefix.as_deref().filter(|s| !s.is_empty()) {
            ensure_str_len(prefix, 1..=63, "prefix")?;
        }
        Ok(())
    }
}

impl Validate for ModifyNamespaceRequest {
    fn validate(&self) -> CosResult<()> {
        let has_add = !self.add_columns.is_empty();
        let has_drop = !self.drop_columns.is_empty();
        ensure_exclusive(
            has_add,
            has_drop,
            "add_columns and drop_columns are mutually exclusive; exactly one is required",
        )?;
        if has_add {
            ensure_max_len(&self.add_columns, 100, "add_columns")?;
            for col in &self.add_columns {
                ensure_non_empty_str(&col.name, "add_columns[].name")?;
                ensure_non_empty_str(&col.r#type, "add_columns[].type")?;
            }
        } else {
            ensure_max_len(&self.drop_columns, 100, "drop_columns")?;
            for name in &self.drop_columns {
                ensure_non_empty_str(name, "drop_columns[]")?;
            }
        }
        Ok(())
    }
}

impl Validate for DocumentWriteRequest {
    fn validate(&self) -> CosResult<()> {
        let has_rows = !self.rows.is_empty();
        let has_cols = self.columns.is_some();
        ensure_exclusive(
            has_rows,
            has_cols,
            "rows and columns are mutually exclusive; exactly one is required",
        )?;
        if has_rows {
            ensure_max_len(&self.rows, 500, "rows")?;
        }
        Ok(())
    }
}

impl Validate for DeleteDocumentsRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_len_range(&self.ids, 1..=500, "ids")?;
        for id in &self.ids {
            ensure_non_empty_str(id, "ids[]")?;
        }
        Ok(())
    }
}

impl Validate for QueryDocumentsRequest {
    fn validate(&self) -> CosResult<()> {
        let has_query = self.query.is_some();
        let has_queries = !self.queries.is_empty();
        let has_filter = self.filter.is_some();
        if has_query && has_queries {
            return Err(CosError::InvalidParameter(
                "query and queries are mutually exclusive".into(),
            ));
        }
        ensure_any(
            has_query || has_queries || has_filter,
            "at least one of query, queries, or filter is required",
        )?;
        if has_queries {
            ensure_len_range(&self.queries, 1..=10, "queries")?;
        }
        if self.fusion.is_some() && !has_queries {
            return Err(CosError::InvalidParameter("fusion requires queries".into()));
        }
        if let Some(limit) = self.limit {
            ensure_in_range(&limit, 1..=500, "limit")?;
        }
        if let Some(offset) = self.offset {
            ensure_in_range(&offset, 0..=100_000, "offset")?;
        }
        if let Some(proj) = &self.projection {
            let has_inc = !proj.includes.is_empty();
            let has_exc = !proj.excludes.is_empty();
            ensure_exclusive(
                has_inc,
                has_exc,
                "projection.includes and projection.excludes are mutually exclusive; exactly one is required",
            )?;
        }
        Ok(())
    }
}

impl Validate for ListDocumentsRequest {
    fn validate(&self) -> CosResult<()> {
        if let Some(max) = self.max_results {
            ensure_in_range(&max, 1..=500, "max_results")?;
        }
        match (self.segment_count, self.segment_index) {
            (None, None) => {}
            (Some(count), Some(index)) => {
                ensure_in_range(&count, 1..=16, "segment_count")?;
                if index >= count {
                    return Err(CosError::InvalidParameter(
                        "segment_index must be less than segment_count".into(),
                    ));
                }
            }
            _ => {
                return Err(CosError::InvalidParameter(
                    "segment_count and segment_index must be set together".into(),
                ));
            }
        }
        if let Some(proj) = &self.projection {
            let has_inc = !proj.includes.is_empty();
            let has_exc = !proj.excludes.is_empty();
            ensure_exclusive(
                has_inc,
                has_exc,
                "projection.includes and projection.excludes are mutually exclusive; exactly one is required",
            )?;
        }
        Ok(())
    }
}
