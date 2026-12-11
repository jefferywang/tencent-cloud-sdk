//! 集成测试共享工具。
//!
//! 放在 `tests/common/mod.rs`（而非 `tests/common.rs`），因此不会被当作独立的
//! 测试目标编译。各测试文件通过 `mod common;` 引入。
//!
//! 并非每个测试文件都会用到全部 helper，故统一豁免 `dead_code`。
#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use anyhow::Result;
use tencent_cloud_common::Credential;
use tencent_cloud_cos::{BaseUrl, CosClient, Region};
use tokio::sync::{Mutex, MutexGuard};

/// 桶级配置集成测试互斥锁。
///
/// COS 对同一桶路径 `/` 上的配置接口（lifecycle / cors / website 等）在并发
/// PUT/DELETE 时会返回 `409 PathConflict`；`cargo test` 默认并行跑用例，必须串行化。
static BUCKET_CONFIG_LOCK: LazyLock<Mutex<()>> = LazyLock::new(|| Mutex::new(()));

/// 获取桶级配置 IT 锁；持有期间其它配置测试会等待。
pub async fn lock_bucket_config() -> MutexGuard<'static, ()> {
    BUCKET_CONFIG_LOCK.lock().await
}

/// 返回 `sdk/cos/fixtures/<name>` 的绝对路径。
pub fn fixture(name: impl AsRef<Path>) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join(name)
}

/// 初始化 tracing subscriber，读取 `RUST_LOG` 控制级别。
///
/// 使用 `try_init` 且忽略错误，因此可被多个测试安全重复调用（subscriber 只会装一次）。
pub fn init_tracing() {
    let _ = tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .try_init();
}

/// 从环境变量构建指向测试存储桶的 [`CosClient`]。
///
/// 需要设置 `TENCENT_SECRET_ID`、`TENCENT_SECRET_KEY`、`TENCENT_COS_BUCKET`。
pub fn get_client() -> Result<CosClient> {
    let secret_id = std::env::var("TENCENT_SECRET_ID").expect("TENCENT_SECRET_ID not set");
    let secret_key = std::env::var("TENCENT_SECRET_KEY").expect("TENCENT_SECRET_KEY not set");
    let bucket_name = std::env::var("TENCENT_COS_BUCKET").expect("TENCENT_COS_BUCKET not set");

    let credential = Credential::builder()
        .secret_id(secret_id)
        .secret_key(secret_key)
        .build();
    let base_url = BaseUrl::from_bucket_info(bucket_name, Region::Shanghai, true)?;
    let client = CosClient::builder()
        .credential(credential)
        .base_url(base_url)
        .build()?;

    Ok(client)
}
