//! 高层 Upload：小文件 `put_file`，大文件自动分块并发上传

use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

use futures_util::{StreamExt, stream};
use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;

use super::types::{Chunk, MAX_PART_SIZE, UploadOptions, UploadOutcome, split_size_into_chunks};
use crate::{
    CosError, CosResult, Validate,
    object::{
        CompleteMultipartUploadRequest, CompletedPart, FilePartRange, ListPartsOptions,
        ObjectService, UploadedPart,
    },
};

#[derive(Debug, Clone, Serialize, Deserialize)]
struct UploadCheckpoint {
    key: String,
    upload_id: String,
    part_size: u64,
    file_size: u64,
    file_mtime_secs: Option<i64>,
    completed: Vec<CheckpointPart>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct CheckpointPart {
    part_number: u32,
    etag: String,
    crc64: Option<u64>,
    size: u64,
}

impl<'a> ObjectService<'a> {
    /// 高层上传：小文件走 [`put_file`](Self::put_file)，大文件自动分块并发上传
    ///
    /// 官方文档：
    /// - 分块上传概览：<https://cloud.tencent.com/document/product/436/14112>
    /// - 简单上传：[PUT Object](https://cloud.tencent.com/document/product/436/7749)
    ///
    /// - 返回值按实际 HTTP 路径分流为 [`UploadOutcome`]，不伪造 Complete 响应
    /// - 图片处理请设置 `put.pic_operations` 或 `complete.pic_operations`
    /// - 开启 `checkpoint` 时写入 `{local_path}.cosupload`（或自定义路径）以支持断点续传
    /// - Complete 使用 [`complete_multipart_upload_with_head`](Self::complete_multipart_upload_with_head)：
    ///   若合并成功但客户端收到 `NoSuchUpload`，会 HEAD 确认对象是否已生成
    pub async fn upload(
        &self,
        key: impl Into<String>,
        local_path: impl AsRef<Path>,
        opt: Option<UploadOptions>,
    ) -> CosResult<UploadOutcome> {
        let key = key.into();
        let local_path = local_path.as_ref();
        let opt = opt.unwrap_or_default();
        opt.validate()?;

        let meta = tokio::fs::metadata(local_path)
            .await
            .map_err(CosError::Io)?;
        let total_bytes = meta.len();
        let file_mtime_secs = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs() as i64);

        let (mut chunks, part_size) = split_size_into_chunks(total_bytes, opt.part_size, true)?;

        if chunks.len() <= 1 {
            if total_bytes > MAX_PART_SIZE {
                return Err(CosError::InvalidParameter(
                    "object larger than 5 GiB must use multipart upload".into(),
                ));
            }
            let resp = self.put_file(&key, local_path, opt.put.clone()).await?;
            return Ok(UploadOutcome::Put(resp));
        }

        let cp_path = opt
            .checkpoint_file
            .clone()
            .unwrap_or_else(|| PathBuf::from(format!("{}.cosupload", local_path.display())));

        let mut upload_id = String::new();
        let mut completed: Vec<CompletedPart> = Vec::new();
        let mut resumed = false;
        let mut owned_upload = false;

        if opt.checkpoint
            && let Some(cp) =
                load_upload_checkpoint(&cp_path, &key, total_bytes, file_mtime_secs, part_size)
                    .await?
        {
            match self
                .reconcile_upload_checkpoint(&key, &cp, &mut chunks)
                .await
            {
                Ok(parts) => {
                    upload_id = cp.upload_id;
                    completed = parts;
                    resumed = true;
                }
                Err(err) if is_stale_upload_checkpoint(&err) => {
                    // 服务端分片会话已失效或分片状态不一致，清理旧 checkpoint 并自动降级从头重传
                    for chunk in &mut chunks {
                        chunk.done = false;
                    }
                    let _ = tokio::fs::remove_file(&cp_path).await;
                }
                Err(err) => return Err(err),
            }
        }

        if !resumed {
            let init = self
                .initiate_multipart_upload(&key, opt.initiate.clone())
                .await?;
            upload_id = init.data.upload_id;
            owned_upload = true;
            if opt.checkpoint {
                let cp = UploadCheckpoint {
                    key: key.clone(),
                    upload_id: upload_id.clone(),
                    part_size,
                    file_size: total_bytes,
                    file_mtime_secs,
                    completed: Vec::new(),
                };
                save_upload_checkpoint(&cp_path, &cp).await?;
            }
        }

        let concurrency = opt.concurrency.unwrap_or(1).max(1);
        let part_opt = opt.part.clone();
        let pending: Vec<Chunk> = chunks.iter().filter(|c| !c.done).cloned().collect();
        let cp_state = Arc::new(Mutex::new(UploadCheckpoint {
            key: key.clone(),
            upload_id: upload_id.clone(),
            part_size,
            file_size: total_bytes,
            file_mtime_secs,
            completed: completed
                .iter()
                .map(|p| CheckpointPart {
                    part_number: p.part_number,
                    etag: p.etag.clone(),
                    crc64: p.crc64,
                    size: p.size.unwrap_or(0),
                })
                .collect(),
        }));

        let mut stream = stream::iter(pending.into_iter().map(|chunk| {
            let this = self;
            let key = key.clone();
            let upload_id = upload_id.clone();
            let path = local_path.to_path_buf();
            let part_opt = part_opt.clone();
            let cp_path = cp_path.clone();
            let cp_state = Arc::clone(&cp_state);
            let checkpoint = opt.checkpoint;
            async move {
                let resp = this
                    .upload_part_file(
                        &key,
                        &upload_id,
                        chunk.number,
                        &path,
                        FilePartRange::new(chunk.offset, chunk.size),
                        part_opt,
                    )
                    .await?;
                let part = CompletedPart::from_upload_part(chunk.number, chunk.size, &resp);
                if checkpoint {
                    let mut guard = cp_state.lock().await;
                    guard.completed.push(CheckpointPart {
                        part_number: part.part_number,
                        etag: part.etag.clone(),
                        crc64: part.crc64,
                        size: chunk.size,
                    });
                    save_upload_checkpoint(&cp_path, &guard).await?;
                }
                Ok::<_, CosError>(part)
            }
        }))
        .buffer_unordered(concurrency);

        let mut first_err: Option<CosError> = None;
        while let Some(r) = stream.next().await {
            match r {
                Ok(part) => completed.push(part),
                Err(e) => {
                    first_err = Some(e);
                    drop(stream);
                    break;
                }
            }
        }

        if let Some(e) = first_err {
            if owned_upload && !opt.checkpoint {
                let _ = self.abort_multipart_upload(&key, &upload_id).await;
            }
            return Err(e);
        }

        completed.sort_by_key(|p| p.part_number);
        let expected_crc64 = self
            .client
            .config
            .enable_crc
            .then(|| super::super::multipart::combine_completed_part_crcs(&completed))
            .flatten();

        let resp = self
            .complete_multipart_upload_with_head(
                &key,
                &upload_id,
                CompleteMultipartUploadRequest { parts: completed },
                opt.complete.clone(),
                expected_crc64,
            )
            .await;

        match resp {
            Ok(r) => {
                if opt.checkpoint {
                    let _ = tokio::fs::remove_file(&cp_path).await;
                }
                Ok(UploadOutcome::Multipart(r))
            }
            Err(e) => {
                // HEAD 兜底仍失败后再 abort。对象已合并时 abort 返回 NoSuchUpload，对象保留。
                if owned_upload && !opt.checkpoint {
                    let _ = self.abort_multipart_upload(&key, &upload_id).await;
                }
                Err(e)
            }
        }
    }

    async fn reconcile_upload_checkpoint(
        &self,
        key: &str,
        cp: &UploadCheckpoint,
        chunks: &mut [Chunk],
    ) -> CosResult<Vec<CompletedPart>> {
        let remote = self.list_all_parts(key, &cp.upload_id).await?;
        let mut completed = Vec::new();
        for part in &cp.completed {
            let idx = part.part_number as usize;
            if idx == 0 || idx > chunks.len() {
                return Err(CosError::InvalidParameter(format!(
                    "checkpoint part {} out of range",
                    part.part_number
                )));
            }
            if chunks[idx - 1].size != part.size {
                return Err(CosError::InvalidParameter(format!(
                    "checkpoint part {} size mismatch",
                    part.part_number
                )));
            }
            let remote_part = remote
                .iter()
                .find(|p| p.part_number == part.part_number)
                .ok_or_else(|| {
                    CosError::InvalidParameter(format!(
                        "checkpoint part {} missing on server",
                        part.part_number
                    ))
                })?;
            if remote_part.size != part.size || remote_part.etag != part.etag {
                return Err(CosError::InvalidParameter(format!(
                    "remote part {} inconsistent with checkpoint",
                    part.part_number
                )));
            }
            chunks[idx - 1].done = true;
            let mut entry = CompletedPart::new(part.part_number, part.etag.clone());
            if let Some(crc) = part.crc64 {
                entry = entry.with_integrity(crc, part.size);
            }
            completed.push(entry);
        }
        Ok(completed)
    }

    async fn list_all_parts(&self, key: &str, upload_id: &str) -> CosResult<Vec<UploadedPart>> {
        let mut marker: Option<String> = None;
        let mut uploaded = Vec::new();
        loop {
            let mut opt = ListPartsOptions::builder().encoding_type("url").build();
            opt.part_number_marker = marker.clone();
            let page = self.list_parts(key, upload_id, Some(opt)).await?;
            uploaded.extend(page.data.parts);
            if !page.data.is_truncated {
                break;
            }
            marker = page.data.next_part_number_marker;
            if marker.as_ref().is_none_or(|m| m.is_empty()) {
                break;
            }
        }
        Ok(uploaded)
    }
}

async fn load_upload_checkpoint(
    path: &Path,
    key: &str,
    file_size: u64,
    file_mtime_secs: Option<i64>,
    part_size: u64,
) -> CosResult<Option<UploadCheckpoint>> {
    let data = match tokio::fs::read(path).await {
        Ok(d) => d,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(CosError::Io(e)),
    };
    let cp: UploadCheckpoint = match serde_json::from_slice(&data) {
        Ok(v) => v,
        Err(_) => return Ok(None),
    };
    if cp.key != key
        || cp.file_size != file_size
        || cp.part_size != part_size
        || cp.file_mtime_secs != file_mtime_secs
        || cp.upload_id.is_empty()
    {
        return Ok(None);
    }
    Ok(Some(cp))
}

/// 判断断点续传校验错误是否属于服务端分片失效/不一致（可安全降级从头重传）。
fn is_stale_upload_checkpoint(err: &CosError) -> bool {
    crate::is_no_such_upload_error(err) || matches!(err, CosError::InvalidParameter(_))
}

async fn save_upload_checkpoint(path: &Path, cp: &UploadCheckpoint) -> CosResult<()> {
    let data = serde_json::to_vec_pretty(cp)
        .map_err(|e| CosError::Internal(format!("checkpoint serialize: {e}")))?;
    super::atomic_write_file(path, &data).await
}
