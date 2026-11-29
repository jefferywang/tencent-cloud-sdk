//! 高层 Download：小对象单次 GET，大对象并行 Range + 断点续载

use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

use futures_util::{StreamExt, stream};
use serde::{Deserialize, Serialize};
use tokio::{
    io::{AsyncSeekExt, AsyncWriteExt},
    sync::Mutex,
};

use super::types::{
    Chunk, DownloadObjectOptions, DownloadOptions, DownloadResult, split_size_into_chunks,
};
use crate::{
    CosError, CosResult, FromResponseHeaders, ResponseMeta, Validate,
    helper::{Crc64Hasher, crc64_combine, verify_crc64},
    object::{ObjectGetOptions, ObjectHeadOptions, ObjectService},
};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct DownloadCheckpoint {
    last_modified: String,
    etag: String,
    crc64: String,
    size: u64,
    part_size: u64,
    downloaded_blocks: Vec<DownloadedBlock>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct DownloadedBlock {
    from: u64,
    to: u64,
    crc64: Option<u64>,
}

impl<'a> ObjectService<'a> {
    /// 高层下载到本地文件
    ///
    /// 底层 REST：[GET Object](https://cloud.tencent.com/document/product/436/7753)
    ///（大对象通过 `Range` 并行拉取）
    ///
    /// - 未指定分块 / 并发 / 断点时走单次 [`get_to_file`](Self::get_to_file)
    /// - 否则先 HEAD，再按需并行 Range 下载；分块 GET 自动带上 HEAD 的 `If-Match`
    /// - 开启 `checkpoint` 时写入 `{local_path}.cosdownload`（或自定义路径）
    pub async fn download(
        &self,
        key: impl Into<String>,
        local_path: impl AsRef<Path>,
        opt: Option<DownloadOptions>,
    ) -> CosResult<DownloadResult> {
        let key = key.into();
        let local_path = local_path.as_ref();
        let opt = opt.unwrap_or_default();
        opt.validate()?;

        if !opt.needs_parallel() {
            return self.download_simple(&key, local_path, &opt).await;
        }

        let obj = opt.object.clone().unwrap_or_default();
        let head = self.head(&key, Some(obj.to_head())).await?;
        let total_bytes =
            head.headers
                .content_length
                .ok_or_else(|| CosError::InvalidResponseHeader {
                    name: "content-length".into(),
                    reason: "missing".into(),
                })?;
        let server_crc = head.headers.crc64;
        let etag = head.headers.etag.clone();
        let last_modified = head.headers.last_modified.clone();
        let version_id = head.data.version_id.clone();

        let (mut chunks, part_size) = split_size_into_chunks(total_bytes, opt.part_size, false)?;

        if chunks.len() <= 1 {
            return self.download_simple(&key, local_path, &opt).await;
        }

        let cp_path = opt
            .checkpoint_file
            .clone()
            .unwrap_or_else(|| PathBuf::from(format!("{}.cosdownload", local_path.display())));

        let expected_cp = DownloadCheckpoint {
            last_modified: last_modified.clone().unwrap_or_default(),
            etag: etag.clone().unwrap_or_default(),
            crc64: server_crc.map(|c| c.to_string()).unwrap_or_default(),
            size: total_bytes,
            part_size,
            downloaded_blocks: Vec::new(),
        };

        let mut resumable = false;
        let mut part_crcs = std::collections::BTreeMap::<u32, (u64, u64)>::new();
        if opt.checkpoint
            && let Some(info) =
                load_download_checkpoint(&cp_path, &expected_cp, &mut chunks).await?
        {
            resumable = true;
            for b in &info.downloaded_blocks {
                if let Some(crc) = b.crc64 {
                    let num = ((b.from / part_size) + 1) as u32;
                    part_crcs.insert(num, (crc, b.to - b.from + 1));
                }
            }
        }

        let file = if resumable {
            tokio::fs::OpenOptions::new()
                .read(true)
                .write(true)
                .open(local_path)
                .await
        } else {
            tokio::fs::OpenOptions::new()
                .write(true)
                .create(true)
                .truncate(true)
                .open(local_path)
                .await
        }
        .map_err(CosError::Io)?;
        file.set_len(total_bytes).await.map_err(CosError::Io)?;
        let file = Arc::new(Mutex::new(file));

        let cp_state = Arc::new(Mutex::new(if resumable {
            load_download_checkpoint_raw(&cp_path)
                .await?
                .unwrap_or(expected_cp.clone())
        } else {
            expected_cp.clone()
        }));

        let concurrency = opt.concurrency.unwrap_or(1).max(1);
        let pending: Vec<Chunk> = chunks.iter().filter(|c| !c.done).cloned().collect();
        let if_match = etag.clone();

        let mut stream = stream::iter(pending.into_iter().map(|chunk| {
            let this = self;
            let key = key.clone();
            let obj = obj.clone();
            let file = Arc::clone(&file);
            let cp_state = Arc::clone(&cp_state);
            let cp_path = cp_path.clone();
            let checkpoint = opt.checkpoint;
            let if_match = if_match.clone();
            let enable_crc = this.client.config.enable_crc;
            async move {
                let get_opt = obj.to_get(
                    Some(crate::format_range(
                        chunk.offset,
                        Some(chunk.offset + chunk.size - 1),
                    )),
                    if_match,
                );
                let resp = this.get(&key, Some(get_opt)).await?;
                let (written, part_crc) =
                    write_range_stream(resp, &file, chunk.offset, chunk.size, enable_crc).await?;

                if checkpoint {
                    let mut guard = cp_state.lock().await;
                    guard.downloaded_blocks.push(DownloadedBlock {
                        from: chunk.offset,
                        to: chunk.offset + chunk.size - 1,
                        crc64: part_crc,
                    });
                    save_download_checkpoint(&cp_path, &guard).await?;
                }
                Ok::<_, CosError>((chunk.number, written, part_crc))
            }
        }))
        .buffer_unordered(concurrency);

        let mut first_err: Option<CosError> = None;
        while let Some(r) = stream.next().await {
            match r {
                Ok((num, size, crc)) => {
                    if let Some(crc) = crc {
                        part_crcs.insert(num, (crc, size));
                    }
                }
                Err(e) => {
                    first_err = Some(e);
                    drop(stream);
                    break;
                }
            }
        }

        if let Some(e) = first_err {
            return Err(e);
        }

        // 断点已完成但未带 CRC 的分块：按需补算
        if self.client.config.enable_crc && server_crc.is_some() {
            for c in &chunks {
                if c.done && !part_crcs.contains_key(&c.number) {
                    let crc = crc_file_range(local_path, c.offset, c.size).await?;
                    part_crcs.insert(c.number, (crc, c.size));
                }
            }
        }

        if let Some(expected) = server_crc
            && self.client.config.enable_crc
        {
            let mut local = 0u64;
            for i in 1..=chunks.len() as u32 {
                let (crc, size) = part_crcs.get(&i).ok_or_else(|| {
                    CosError::Internal(format!("missing crc for download part {i}"))
                })?;
                local = if i == 1 {
                    *crc
                } else {
                    crc64_combine(local, *crc, *size)
                };
            }
            verify_crc64(true, Some(expected), local)?;
        }

        if opt.checkpoint {
            let _ = tokio::fs::remove_file(&cp_path).await;
        }

        Ok(DownloadResult {
            content_length: total_bytes,
            etag,
            crc64: server_crc,
            last_modified,
            version_id,
        })
    }

    async fn download_simple(
        &self,
        key: &str,
        local_path: &Path,
        opt: &DownloadOptions,
    ) -> CosResult<DownloadResult> {
        let obj = opt.object.clone().unwrap_or_default();
        let get_opt = obj.to_get(None, None);
        let resp = self.get(key, Some(get_opt)).await?;
        let headers = resp.headers().clone();
        let meta = ResponseMeta::from_headers(&headers)?;
        let version_id = headers
            .get("x-cos-version-id")
            .and_then(|v| v.to_str().ok())
            .map(str::to_string);

        let mut file = tokio::fs::File::create(local_path)
            .await
            .map_err(CosError::Io)?;
        resp.write_to(&mut file).await?;

        Ok(DownloadResult {
            content_length: meta.content_length.unwrap_or(0),
            etag: meta.etag,
            crc64: meta.crc64,
            last_modified: meta.last_modified,
            version_id,
        })
    }
}

impl DownloadObjectOptions {
    fn to_head(&self) -> ObjectHeadOptions {
        ObjectHeadOptions {
            version_id: self.version_id.clone(),
            if_modified_since: None,
            if_unmodified_since: None,
            if_match: None,
            if_none_match: None,
            sse_c: self.sse_c.clone(),
        }
    }

    fn to_get(&self, range: Option<String>, if_match: Option<String>) -> ObjectGetOptions {
        ObjectGetOptions {
            range,
            if_modified_since: None,
            if_unmodified_since: None,
            if_match,
            if_none_match: None,
            traffic_limit: self.traffic_limit,
            response_cache_control: None,
            response_content_disposition: None,
            response_content_encoding: None,
            response_content_language: None,
            response_content_type: None,
            response_expires: None,
            version_id: self.version_id.clone(),
            ci_process: None,
            sse_c: self.sse_c.clone(),
        }
    }
}

async fn write_range_stream(
    resp: crate::object::ObjectGetResponse,
    file: &Mutex<tokio::fs::File>,
    offset: u64,
    expected_size: u64,
    hash_crc: bool,
) -> CosResult<(u64, Option<u64>)> {
    use futures_util::StreamExt;

    let raw = resp.into_raw();
    let mut stream = raw.bytes_stream();
    let mut hasher = hash_crc.then(Crc64Hasher::new);
    let mut written = 0u64;

    let mut guard = file.lock().await;
    guard
        .seek(std::io::SeekFrom::Start(offset))
        .await
        .map_err(CosError::Io)?;

    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(CosError::Http)?;
        if let Some(hasher) = hasher.as_mut() {
            hasher.update(&chunk);
        }
        guard.write_all(&chunk).await.map_err(CosError::Io)?;
        written += chunk.len() as u64;
    }
    guard.flush().await.map_err(CosError::Io)?;
    drop(guard);

    if written != expected_size {
        return Err(CosError::InvalidResponseHeader {
            name: "content-length".into(),
            reason: format!("range body size mismatch: got {written}, want {expected_size}"),
        });
    }
    Ok((written, hasher.map(|h| h.finalize())))
}

async fn crc_file_range(path: &Path, offset: u64, size: u64) -> CosResult<u64> {
    use tokio::io::AsyncReadExt;
    let mut file = tokio::fs::File::open(path).await.map_err(CosError::Io)?;
    file.seek(std::io::SeekFrom::Start(offset))
        .await
        .map_err(CosError::Io)?;
    let mut hasher = Crc64Hasher::new();
    let mut remaining = size;
    let mut buf = vec![0u8; (8 * 1024 * 1024).min(size.max(1) as usize)];
    while remaining > 0 {
        let to_read = (buf.len() as u64).min(remaining) as usize;
        file.read_exact(&mut buf[..to_read])
            .await
            .map_err(CosError::Io)?;
        hasher.update(&buf[..to_read]);
        remaining -= to_read as u64;
    }
    Ok(hasher.finalize())
}

async fn load_download_checkpoint(
    path: &Path,
    expected: &DownloadCheckpoint,
    chunks: &mut [Chunk],
) -> CosResult<Option<DownloadCheckpoint>> {
    let Some(info) = load_download_checkpoint_raw(path).await? else {
        return Ok(None);
    };
    if info.crc64 != expected.crc64
        || info.etag != expected.etag
        || info.size != expected.size
        || info.last_modified != expected.last_modified
        || info.part_size != expected.part_size
        || info.downloaded_blocks.is_empty()
    {
        return Ok(None);
    }
    for b in &info.downloaded_blocks {
        if info.part_size == 0 {
            return Ok(None);
        }
        let index = (b.from / info.part_size) as usize;
        if index >= chunks.len() {
            return Ok(None);
        }
        let to = chunks[index].offset + chunks[index].size - 1;
        if chunks[index].offset != b.from || to != b.to {
            return Ok(None);
        }
        chunks[index].done = true;
    }
    Ok(Some(info))
}

async fn load_download_checkpoint_raw(path: &Path) -> CosResult<Option<DownloadCheckpoint>> {
    let data = match tokio::fs::read(path).await {
        Ok(d) => d,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(CosError::Io(e)),
    };
    match serde_json::from_slice(&data) {
        Ok(v) => Ok(Some(v)),
        Err(_) => Ok(None),
    }
}

async fn save_download_checkpoint(path: &Path, info: &DownloadCheckpoint) -> CosResult<()> {
    let data = serde_json::to_vec_pretty(info)
        .map_err(|e| CosError::Internal(format!("checkpoint serialize: {e}")))?;
    tokio::fs::write(path, data).await.map_err(CosError::Io)?;
    Ok(())
}
