//! 高层 Upload / Download 选项、结果与分块描述

use std::path::PathBuf;

use bon::Builder;

use crate::{
    CosResult, Validate, ensure_in_range,
    object::{
        CompleteMultipartUploadOptions, CompleteMultipartUploadResult, CopyObjectResult,
        InitiateMultipartUploadOptions, ObjectCopyOptions, ObjectPutOptions, ObjectPutResponse,
        SseCHeaderOptions, UploadPartOptions,
    },
};

/// 1 MiB
pub(crate) const MIB: u64 = 1024 * 1024;
/// 分块大小下限（COS Upload Part）
pub(crate) const MIN_PART_SIZE: u64 = MIB;
/// 分块 / 简单 PUT 大小上限（5 GiB）
pub(crate) const MAX_PART_SIZE: u64 = 5 * 1024 * MIB;
/// 分块数上限
pub(crate) const MAX_PARTS: u64 = 10_000;
/// 未指定 `part_size` 时的默认分块大小
pub(crate) const DEFAULT_PART_SIZE: u64 = 16 * MIB;

/// 高层上传结果（按实际走的 HTTP 路径分流，不伪造响应体）
#[derive(Debug, Clone)]
pub enum UploadOutcome {
    /// 小文件走 [`put_file`](crate::object::ObjectService::put_file)
    Put(crate::CosResponse<ObjectPutResponse>),
    /// 大文件走分块上传并 Complete
    Multipart(crate::CosResponse<CompleteMultipartUploadResult>),
}

/// 高层分片拷贝结果（按实际走的 HTTP 路径分流）
#[derive(Debug, Clone)]
pub enum MultiCopyOutcome {
    /// 小对象走 [`copy`](crate::object::ObjectService::copy)
    Copy(crate::CosResponse<CopyObjectResult>),
    /// 大对象走 Initiate + Upload Part - Copy + Complete
    Multipart(crate::CosResponse<CompleteMultipartUploadResult>),
}

/// 高层下载结果
#[derive(Debug, Clone)]
pub struct DownloadResult {
    /// 对象字节数
    pub content_length: u64,
    /// 对象 ETag
    pub etag: Option<String>,
    /// 对象 CRC64（若服务端返回）
    pub crc64: Option<u64>,
    /// 最后修改时间
    pub last_modified: Option<String>,
    /// 版本 ID
    pub version_id: Option<String>,
}

/// 高层上传选项（编排用；不 derive `CosOptions`）
///
/// 各阶段选项原样传入对应 REST，不做交叉推导：
/// - 简单上传：[`put`](Self::put)
/// - 分片：[`initiate`](Self::initiate) / [`part`](Self::part) / [`complete`](Self::complete)
///
/// 图片处理请写在 `put.pic_operations` 或 `complete.pic_operations`。
#[derive(Debug, Clone, Default, Builder)]
pub struct UploadOptions {
    /// 分块大小（字节）。`None` 时由 SDK 自动选择（默认 16 MiB，并保证分块数 ≤ 10000）
    pub part_size: Option<u64>,

    /// 并发上传分块数；`None` 视为 1
    pub concurrency: Option<usize>,

    /// 是否启用本地 checkpoint 断点续传
    #[builder(default)]
    pub checkpoint: bool,

    /// checkpoint 文件路径；缺省为 `{local_path}.cosupload`
    pub checkpoint_file: Option<PathBuf>,

    /// 简单上传（单分块 / 空文件）使用的 PUT 选项
    pub put: Option<ObjectPutOptions>,

    /// Initiate Multipart Upload 选项
    pub initiate: Option<InitiateMultipartUploadOptions>,

    /// Upload Part 选项
    pub part: Option<UploadPartOptions>,

    /// Complete Multipart Upload 选项
    pub complete: Option<CompleteMultipartUploadOptions>,
}

impl Validate for UploadOptions {
    fn validate(&self) -> CosResult<()> {
        if let Some(part_size) = self.part_size {
            ensure_in_range(&part_size, MIN_PART_SIZE..=MAX_PART_SIZE, "part_size")?;
        }
        if let Some(concurrency) = self.concurrency {
            ensure_in_range(&concurrency, 1..=1024, "concurrency")?;
        }
        Ok(())
    }
}

/// 高层下载时作用于对象的选项（白名单；不含 Range / CI / response-*）
#[derive(Debug, Clone, Default, Builder)]
pub struct DownloadObjectOptions {
    /// 版本 ID
    #[builder(into)]
    pub version_id: Option<String>,

    /// SSE-C（下载加密对象时必填）
    #[builder(into)]
    pub sse_c: Option<SseCHeaderOptions>,

    /// 限速（bit/s）
    pub traffic_limit: Option<u32>,
}

/// 高层下载选项（编排用；不 derive `CosOptions`）
#[derive(Debug, Clone, Default, Builder)]
pub struct DownloadOptions {
    /// 分块大小（字节）。`None` 时由 SDK 自动选择
    pub part_size: Option<u64>,

    /// 并发下载分块数；`None` 视为 1
    pub concurrency: Option<usize>,

    /// 是否启用本地 checkpoint 断点续载
    #[builder(default)]
    pub checkpoint: bool,

    /// checkpoint 文件路径；缺省为 `{local_path}.cosdownload`
    pub checkpoint_file: Option<PathBuf>,

    /// 作用于对象的选项（versionId / SSE-C / 限速）
    pub object: Option<DownloadObjectOptions>,
}

impl Validate for DownloadOptions {
    fn validate(&self) -> CosResult<()> {
        if let Some(part_size) = self.part_size {
            ensure_in_range(&part_size, MIN_PART_SIZE..=MAX_PART_SIZE, "part_size")?;
        }
        if let Some(concurrency) = self.concurrency {
            ensure_in_range(&concurrency, 1..=1024, "concurrency")?;
        }
        Ok(())
    }
}

impl DownloadOptions {
    /// 未指定分块/并发/断点时走单次 `get_to_file`，无需先 HEAD
    pub(crate) fn needs_parallel(&self) -> bool {
        self.checkpoint || self.part_size.is_some() || self.concurrency.is_some_and(|c| c > 1)
    }
}

/// 高层分片拷贝选项（编排用；不 derive `CosOptions`）
#[derive(Debug, Clone, Default, Builder)]
pub struct MultiCopyOptions {
    /// 分块大小（字节）。`None` 时由 SDK 自动选择
    pub part_size: Option<u64>,

    /// 并发拷贝分块数；`None` 视为 1
    pub concurrency: Option<usize>,

    /// 单次拷贝 / Initiate 元数据与条件拷贝选项
    pub copy: Option<ObjectCopyOptions>,
}

impl Validate for MultiCopyOptions {
    fn validate(&self) -> CosResult<()> {
        if let Some(part_size) = self.part_size {
            ensure_in_range(&part_size, MIN_PART_SIZE..=MAX_PART_SIZE, "part_size")?;
        }
        if let Some(concurrency) = self.concurrency {
            ensure_in_range(&concurrency, 1..=1024, "concurrency")?;
        }
        Ok(())
    }
}

/// 从 URL 下载并上传到 COS 的选项
#[derive(Debug, Clone, Default, Builder)]
pub struct PutFromUrlOptions {
    /// 分块大小（字节）。`None` 时默认 8 MiB
    pub part_size: Option<u64>,

    /// 下载大小上限（字节）。`None` 时为 `10000 * part_size`，避免超大或无限响应一直占用缓冲
    pub max_size: Option<u64>,

    /// Initiate Multipart Upload 选项
    pub initiate: Option<InitiateMultipartUploadOptions>,
}

impl Validate for PutFromUrlOptions {
    fn validate(&self) -> CosResult<()> {
        if let Some(part_size) = self.part_size {
            ensure_in_range(&part_size, MIN_PART_SIZE..=MAX_PART_SIZE, "part_size")?;
        }
        if let Some(max_size) = self.max_size
            && max_size == 0
        {
            return Err(crate::CosError::InvalidParameter(
                "max_size must be greater than 0".into(),
            ));
        }
        Ok(())
    }
}

/// 文件/对象字节分块
#[derive(Debug, Clone)]
pub(crate) struct Chunk {
    pub number: u32,
    pub offset: u64,
    pub size: u64,
    pub done: bool,
}

/// 将总大小切分为分块；`part_size == None` 时自动选择
pub(crate) fn split_size_into_chunks(
    total_bytes: u64,
    part_size: Option<u64>,
    enforce_max_parts: bool,
) -> crate::CosResult<(Vec<Chunk>, u64)> {
    use crate::CosError;

    if total_bytes == 0 {
        return Ok((Vec::new(), 0));
    }

    let mut size = part_size.unwrap_or(0);
    if size == 0 {
        size = DEFAULT_PART_SIZE;
        while total_bytes.div_ceil(size) > MAX_PARTS {
            size = size.saturating_mul(2);
            if size > MAX_PART_SIZE {
                return Err(CosError::InvalidParameter(
                    "object too large to split within 10000 parts of 5 GiB".into(),
                ));
            }
        }
    } else {
        let n_parts = total_bytes.div_ceil(size);
        if enforce_max_parts && n_parts > MAX_PARTS {
            return Err(CosError::InvalidParameter(
                "too many parts (>10000); increase part_size".into(),
            ));
        }
    }

    let mut chunks = Vec::new();
    let full = total_bytes / size;
    for i in 0..full {
        chunks.push(Chunk {
            number: (i + 1) as u32,
            offset: i * size,
            size,
            done: false,
        });
    }
    let rem = total_bytes % size;
    if rem > 0 {
        let n = chunks.len() as u32 + 1;
        chunks.push(Chunk {
            number: n,
            offset: chunks.len() as u64 * size,
            size: rem,
            done: false,
        });
    }
    Ok((chunks, size))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_split_empty() {
        let (chunks, _) = split_size_into_chunks(0, None, true).unwrap();
        assert!(chunks.is_empty());
    }

    #[test]
    fn test_split_single_part() {
        let (chunks, _) = split_size_into_chunks(100, Some(16 * MIB), true).unwrap();
        assert_eq!(chunks.len(), 1);
        assert_eq!(chunks[0].size, 100);
        assert_eq!(chunks[0].number, 1);
    }

    #[test]
    fn test_split_multiple() {
        let size = 5 * MIB;
        let part = 2 * MIB;
        let (chunks, _) = split_size_into_chunks(size, Some(part), true).unwrap();
        assert_eq!(chunks.len(), 3);
        assert_eq!(chunks[0].size, part);
        assert_eq!(chunks[2].size, size - 2 * part);
    }

    #[test]
    fn test_split_allows_exactly_10000_parts() {
        let part = MIB;
        let total = MAX_PARTS * part;
        let (chunks, _) = split_size_into_chunks(total, Some(part), true).unwrap();
        assert_eq!(chunks.len() as u64, MAX_PARTS);
    }

    #[test]
    fn test_split_rejects_over_10000_parts() {
        let part = MIB;
        let total = (MAX_PARTS + 1) * part;
        assert!(split_size_into_chunks(total, Some(part), true).is_err());
    }

    #[test]
    fn test_validate_part_size() {
        let bad = UploadOptions {
            part_size: Some(1024),
            ..Default::default()
        };
        assert!(bad.validate().is_err());
        let ok = UploadOptions {
            part_size: Some(MIB),
            ..Default::default()
        };
        assert!(ok.validate().is_ok());
    }

    #[test]
    fn test_auto_split_over_5gib() {
        let total = MAX_PART_SIZE + 1;
        let (chunks, part) = split_size_into_chunks(total, None, true).unwrap();
        assert!(chunks.len() > 1);
        assert!(part <= MAX_PART_SIZE);
        assert!(chunks.iter().all(|c| c.size <= MAX_PART_SIZE));
    }
}
