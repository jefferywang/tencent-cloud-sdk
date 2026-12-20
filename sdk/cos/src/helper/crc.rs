//! COS CRC 校验。
//!
//! 响应头名为 `x-cos-hash-crc64ecma`。本地计算使用 CRC-64/XZ
//!（[`crc::CRC_64_XZ`]：多项式 `0x42F0E1EBA9EA3693`，init 与 xorout 为全 1，输入输出反射）。

use tokio::io::AsyncReadExt;

use crate::{CosError, CosResult};

static CRC64_XZ: crc::Crc<u64> = crc::Crc::<u64>::new(&crc::CRC_64_XZ);

/// 计算 IEEE CRC32（COS Select 事件流使用）
pub(crate) fn cal_crc32(data: &[u8]) -> u32 {
    const CRC32_IEEE: crc::Crc<u32> = crc::Crc::<u32>::new(&crc::CRC_32_ISO_HDLC);
    CRC32_IEEE.checksum(data)
}

/// 计算数据的 CRC-64/XZ 校验值，对应 COS 响应头 `x-cos-hash-crc64ecma`
pub fn cal_crc64(data: &[u8]) -> u64 {
    CRC64_XZ.checksum(data)
}

/// 流式 CRC-64/XZ 计算器（用于边读边校验下载内容）
pub(crate) struct Crc64Hasher {
    digest: crc::Digest<'static, u64>,
}

impl Crc64Hasher {
    /// 创建新的流式计算器
    pub(crate) fn new() -> Self {
        Self {
            digest: CRC64_XZ.digest(),
        }
    }

    /// 写入一段数据
    pub(crate) fn update(&mut self, data: &[u8]) {
        self.digest.update(data);
    }

    /// 结束计算并返回 CRC64
    pub(crate) fn finalize(self) -> u64 {
        self.digest.finalize()
    }
}

/// 在 [`CosConfig::enable_crc`](crate::CosConfig::enable_crc) 开启时，将本地 CRC64
/// 与服务端 `x-cos-hash-crc64ecma` 比对。
///
/// - `enable == false`：跳过
/// - 服务端未返回 CRC（旧对象等）：跳过，与官方 SDK 行为一致
/// - 不一致：返回 [`CosError::CrcMismatch`]（`expected` 为服务端值，`actual` 为本地值）
pub(crate) fn verify_crc64(enable: bool, server_crc: Option<u64>, local_crc: u64) -> CosResult<()> {
    if !enable {
        return Ok(());
    }
    let Some(expected) = server_crc else {
        return Ok(());
    };
    if expected != local_crc {
        return Err(CosError::CrcMismatch {
            expected,
            actual: local_crc,
        });
    }
    Ok(())
}

const CRC_FILE_BUF_SIZE: usize = 256 * 1024; // 256KB

/// 计算文件的 CRC-64/XZ 校验值（异步，流式读取）
pub async fn cal_crc64_file(path: impl AsRef<std::path::Path>) -> std::io::Result<u64> {
    let mut hasher = Crc64Hasher::new();
    let mut file = tokio::fs::File::open(path).await?;
    let mut buf = vec![0u8; CRC_FILE_BUF_SIZE];
    loop {
        let n = file.read(&mut buf).await?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hasher.finalize())
}

/// 计算文件某一字节区间的 CRC-64/XZ（异步，流式读取）
pub(crate) async fn cal_crc64_file_range(
    path: impl AsRef<std::path::Path>,
    offset: u64,
    size: u64,
) -> std::io::Result<u64> {
    use tokio::io::{AsyncReadExt, AsyncSeekExt};

    let mut hasher = Crc64Hasher::new();
    let mut file = tokio::fs::File::open(path).await?;
    file.seek(std::io::SeekFrom::Start(offset)).await?;
    let mut remaining = size;
    let mut buf = vec![0u8; CRC_FILE_BUF_SIZE.min(size.max(1) as usize)];
    while remaining > 0 {
        let to_read = (buf.len() as u64).min(remaining) as usize;
        file.read_exact(&mut buf[..to_read]).await?;
        hasher.update(&buf[..to_read]);
        remaining -= to_read as u64;
    }
    Ok(hasher.finalize())
}

/// 合并两个 CRC-64/XZ 值
///
/// crc1 是前一段数据的 CRC64，crc2 是后一段数据的 CRC64，len2 是后一段数据的长度。
/// 用于 [`ObjectService::complete_multipart_upload`](crate::ObjectService::complete_multipart_upload)
/// 合并各分块 CRC 后与整对象响应头比对。
pub fn crc64_combine(crc1: u64, crc2: u64, len2: u64) -> u64 {
    if len2 == 0 {
        return crc1;
    }

    // CRC-64/XZ reflected polynomial
    const POLY: u64 = 0xC96C5795D7870F42;

    let mut even = [0u64; 64];
    let mut odd = [0u64; 64];

    // put operator for one zero bit in odd
    odd[0] = POLY;
    for (n, item) in odd.iter_mut().enumerate().skip(1) {
        *item = 1u64 << (n - 1);
    }

    // put operator for two zero bits in even
    gf2_matrix_square(&mut even, &odd);
    // put operator for four zero bits in odd
    gf2_matrix_square(&mut odd, &even);

    let mut crc1 = crc1;
    let mut len2 = len2;

    loop {
        gf2_matrix_square(&mut even, &odd);
        if len2 & 1 != 0 {
            crc1 = gf2_matrix_times(&even, crc1);
        }
        len2 >>= 1;

        if len2 == 0 {
            break;
        }

        gf2_matrix_square(&mut odd, &even);
        if len2 & 1 != 0 {
            crc1 = gf2_matrix_times(&odd, crc1);
        }
        len2 >>= 1;

        if len2 == 0 {
            break;
        }
    }

    crc1 ^ crc2
}

fn gf2_matrix_times(mat: &[u64; 64], mut vec: u64) -> u64 {
    let mut sum = 0u64;
    let mut i = 0;
    while vec != 0 {
        if vec & 1 != 0 {
            sum ^= mat[i];
        }
        vec >>= 1;
        i += 1;
    }
    sum
}

fn gf2_matrix_square(square: &mut [u64; 64], mat: &[u64; 64]) {
    for n in 0..64 {
        square[n] = gf2_matrix_times(mat, mat[n]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cal_crc32() {
        // CRC32("123456789") = 0xCBF43926
        assert_eq!(cal_crc32(b"123456789"), 0xCBF4_3926);
    }

    #[test]
    fn test_cal_crc64() {
        // CRC-64/XZ("123456789") = 0x995DC9BBDF1939FA
        assert_eq!(cal_crc64(b"123456789"), 0x995D_C9BB_DF19_39FA);
        let crc = cal_crc64(b"hello");
        assert_ne!(crc, 0);
        // 空数据
        let crc_empty = cal_crc64(b"");
        assert_eq!(crc_empty, 0);
    }

    #[test]
    fn test_crc64_combine() {
        let data1 = b"hello";
        let data2 = b" world";
        let combined_data = b"hello world";

        let crc1 = cal_crc64(data1);
        let crc2 = cal_crc64(data2);
        let crc_full = cal_crc64(combined_data);

        let crc_combined = crc64_combine(crc1, crc2, data2.len() as u64);
        assert_eq!(crc_combined, crc_full);
    }

    #[test]
    fn test_crc64_combine_empty() {
        let crc1 = cal_crc64(b"test");
        let result = crc64_combine(crc1, 0, 0);
        assert_eq!(result, crc1);
    }

    #[test]
    fn test_crc64_hasher_matches_cal_crc64() {
        let data = b"hello world";
        let mut hasher = Crc64Hasher::new();
        hasher.update(b"hello ");
        hasher.update(b"world");
        assert_eq!(hasher.finalize(), cal_crc64(data));
    }

    #[test]
    fn test_verify_crc64() {
        assert!(verify_crc64(false, Some(1), 2).is_ok());
        assert!(verify_crc64(true, None, 123).is_ok());
        assert!(verify_crc64(true, Some(42), 42).is_ok());
        match verify_crc64(true, Some(1), 2) {
            Err(CosError::CrcMismatch { expected, actual }) => {
                assert_eq!(expected, 1);
                assert_eq!(actual, 2);
            }
            other => panic!("expected CrcMismatch, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn test_crc64_file() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures/ferris.png");
        let crc = cal_crc64_file(path).await.unwrap();
        assert_eq!(crc, 11759958861311569799);
    }
}
