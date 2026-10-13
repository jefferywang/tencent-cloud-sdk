use anyhow::Result;
use tencent_cloud_cos::{is_not_found_error, object::ObjectGetOptions};

mod common;

/// 下载不存在的对象
#[tokio::test]
async fn download_not_exist_object() -> Result<()> {
    common::init_tracing();
    let client = common::get_client()?;

    // 下载不存在的文件
    let ret = client.object().get("/example/a.jpg", None).await;
    assert!(ret.is_err());
    assert!(is_not_found_error(&ret.unwrap_err()));

    Ok(())
}

/// 下载存在的对象
#[tokio::test]
async fn download_exist_object() -> Result<()> {
    common::init_tracing();
    let client = common::get_client()?;

    let ret = client.object().get("/example/ferris.png", None).await?;
    assert_eq!(ret.status().as_u16(), 200);
    assert_eq!(ret.headers().get("Content-Type").unwrap(), "image/png");
    assert_eq!(
        ret.headers().get("etag").unwrap(),
        "\"27c78f2138ba81a4f359eeb2e2387bee\""
    );

    Ok(())
}

/// 测试 Range 下载
#[tokio::test]
async fn download_range_object() -> Result<()> {
    common::init_tracing();
    let client = common::get_client()?;

    let opt = ObjectGetOptions::builder().range("bytes=11-21").build();
    let ret = client
        .object()
        .get("/example/range_test.txt", Some(opt))
        .await?;
    assert_eq!(ret.status().as_u16(), 206);
    assert_eq!(ret.text().await?, "0123456789\n");

    Ok(())
}

/// 测试结束后自动删除临时文件的清理守卫。
///
/// 用 `Drop` 而非在断言后手动删除：即便断言 panic，文件也会被清理，不留残余。
struct TmpFile(std::path::PathBuf);

impl Drop for TmpFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// 测试下载到文件
#[tokio::test]
async fn download_to_file() -> Result<()> {
    common::init_tracing();
    let client = common::get_client()?;

    // 下载到系统临时目录，文件名带进程号避免并行冲突；guard 在作用域结束时删除文件。
    let path = std::env::temp_dir().join(format!("cos_download_{}.png", std::process::id()));
    let _guard = TmpFile(path.clone());
    let path_str = path.to_str().expect("临时路径应为合法 UTF-8");

    let ret = client
        .object()
        .get_to_file("/example/ferris.png", path_str, None)
        .await?;
    assert_eq!(ret.status_code, 200);
    assert_eq!(ret.etag.unwrap(), "27c78f2138ba81a4f359eeb2e2387bee");

    // 验证文件确实写入磁盘且非空
    let meta = std::fs::metadata(&path)?;
    assert!(meta.len() > 0, "下载的文件不应为空");

    Ok(())
}
