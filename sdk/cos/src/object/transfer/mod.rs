//! 高层传输封装：自动分片上传 / 并行下载 / 分片拷贝 / URL 上传
//!
//! - [`ObjectService::upload`](crate::object::ObjectService::upload)
//! - [`ObjectService::download`](crate::object::ObjectService::download)
//! - [`ObjectService::multi_copy`](crate::object::ObjectService::multi_copy)
//! - [`ObjectService::put_from_url`](crate::object::ObjectService::put_from_url)

mod download;
mod multi_copy;
mod put_from_url;
mod types;
mod upload;

pub use types::{
    DownloadObjectOptions, DownloadOptions, DownloadResult, MultiCopyOptions, MultiCopyOutcome,
    PutFromUrlOptions, UploadOptions, UploadOutcome,
};

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use tokio::io::AsyncWriteExt;

use crate::{CosError, CosResult};

static TMP_FILE_SEQ: AtomicU64 = AtomicU64::new(0);

/// 原子写文件：先写入同目录唯一临时文件并落盘，再 `rename` 替换目标路径。
///
/// 用于上传/下载 checkpoint 持久化，防止进程崩溃或断电导致目标文件被截断损坏。
pub(crate) async fn atomic_write_file(path: &Path, data: &[u8]) -> CosResult<()> {
    let seq = TMP_FILE_SEQ.fetch_add(1, Ordering::Relaxed);
    let pid = std::process::id();
    let mut tmp_os = path.as_os_str().to_os_string();
    tmp_os.push(format!(".tmp.{pid}.{seq}"));
    let tmp_path = PathBuf::from(tmp_os);

    let write_res: std::io::Result<()> = async {
        let mut file = tokio::fs::File::create(&tmp_path).await?;
        file.write_all(data).await?;
        file.flush().await?;
        file.sync_all().await?;
        Ok(())
    }
    .await;

    if let Err(e) = write_res {
        let _ = tokio::fs::remove_file(&tmp_path).await;
        return Err(CosError::Io(e));
    }

    if let Err(e) = tokio::fs::rename(&tmp_path, path).await {
        let _ = tokio::fs::remove_file(&tmp_path).await;
        return Err(CosError::Io(e));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_atomic_write_file_replaces_without_leftover_tmp() {
        let dir = std::env::temp_dir().join(format!(
            "cos-atomic-cp-test-{}-{}",
            std::process::id(),
            TMP_FILE_SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        tokio::fs::create_dir_all(&dir).await.unwrap();
        let target = dir.join("state.cosupload");

        atomic_write_file(&target, b"first").await.unwrap();
        assert_eq!(tokio::fs::read(&target).await.unwrap(), b"first");

        atomic_write_file(&target, b"second-payload").await.unwrap();
        assert_eq!(tokio::fs::read(&target).await.unwrap(), b"second-payload");

        let mut entries = tokio::fs::read_dir(&dir).await.unwrap();
        let mut names = Vec::new();
        while let Some(entry) = entries.next_entry().await.unwrap() {
            names.push(entry.file_name().to_string_lossy().into_owned());
        }
        assert_eq!(names, vec!["state.cosupload"]);

        let _ = tokio::fs::remove_dir_all(&dir).await;
    }
}
