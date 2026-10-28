use tokio::io::AsyncReadExt;

/// 计算 IEEE CRC32（COS Select 事件流使用）
pub(crate) fn cal_crc32(data: &[u8]) -> u32 {
    const CRC32_IEEE: crc::Crc<u32> = crc::Crc::<u32>::new(&crc::CRC_32_ISO_HDLC);
    CRC32_IEEE.checksum(data)
}

/// 计算数据的 CRC64-ECMA 校验值
pub fn cal_crc64(data: &[u8]) -> u64 {
    const CRC64_ECMA: crc::Crc<u64> = crc::Crc::<u64>::new(&crc::CRC_64_XZ);
    CRC64_ECMA.checksum(data)
}

/// 计算文件的 CRC64-ECMA 校验值（异步，流式读取）
pub async fn cal_crc64_file(path: &str) -> std::io::Result<u64> {
    const CRC64_ECMA: crc::Crc<u64> = crc::Crc::<u64>::new(&crc::CRC_64_XZ);
    let mut digest = CRC64_ECMA.digest();
    let mut file = tokio::fs::File::open(path).await?;
    let mut buf = vec![0u8; 8 * 1024 * 1024]; // 8MB buffer
    loop {
        let n = file.read(&mut buf).await?;
        if n == 0 {
            break;
        }
        digest.update(&buf[..n]);
    }
    Ok(digest.finalize())
}

/// 合并两个 CRC64 值（适用于 CRC64-ECMA 反射算法）
///
/// crc1 是前一段数据的 CRC64，crc2 是后一段数据的 CRC64，len2 是后一段数据的长度
pub fn crc64_combine(crc1: u64, crc2: u64, len2: u64) -> u64 {
    if len2 == 0 {
        return crc1;
    }

    // CRC64-ECMA reflected polynomial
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

    #[tokio::test]
    async fn test_crc64_file() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures/ferris.png");
        let crc = cal_crc64_file(path).await.unwrap();
        assert_eq!(crc, 11759958861311569799);
    }
}
