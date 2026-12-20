use tencent_cloud_common::SdkError;

/// Captcha 业务错误码前缀。
///
/// 验证码业务层失败时，[`SdkError::ApiError`] 的 `code` 形如 `Captcha.7`。
/// 云 API 自身的错误仍使用 `AuthFailure.*` 这类官方字符串码。
pub const CAPTCHA_ERROR_CODE_PREFIX: &str = "Captcha.";

/// 把官方 `CaptchaCode` 编成与其他 JSON 产品一致的字符串错误码。
///
/// 同一数字在控制台接口和票据核查接口上的含义可能不同，因此保留原始数字，
/// 只加上 [`CAPTCHA_ERROR_CODE_PREFIX`]，避免调用方把 `"7"` 当成通用业务码。
pub fn captcha_error_code(captcha_code: i64) -> String {
    format!("{CAPTCHA_ERROR_CODE_PREFIX}{captcha_code}")
}

/// 从 [`SdkError::ApiError`] 的 `code` 还原官方 `CaptchaCode`。
///
/// 云 API 错误码（如 `AuthFailure.SignatureFailure`）会返回 `None`。
pub fn parse_captcha_error_code(code: &str) -> Option<i64> {
    code.strip_prefix(CAPTCHA_ERROR_CODE_PREFIX)?.parse().ok()
}

/// 若错误来自 Captcha 业务层，返回官方 `CaptchaCode`。
pub fn captcha_code_from_error(err: &SdkError) -> Option<i64> {
    match err {
        SdkError::ApiError { code, .. } => parse_captcha_error_code(code),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn captcha_error_code_uses_product_prefix() {
        assert_eq!(captcha_error_code(7), "Captcha.7");
        assert_eq!(captcha_error_code(11000), "Captcha.11000");
        assert_eq!(parse_captcha_error_code("Captcha.7"), Some(7));
        assert_eq!(parse_captcha_error_code("7"), None);
        assert_eq!(
            parse_captcha_error_code("AuthFailure.SignatureFailure"),
            None
        );
    }

    #[test]
    fn captcha_code_from_error_ignores_cloud_api_codes() {
        let captcha = SdkError::ApiError {
            code: captcha_error_code(8),
            message: "ticket expired".into(),
            request_id: "rid-captcha".into(),
        };
        assert_eq!(captcha_code_from_error(&captcha), Some(8));

        let cloud = SdkError::ApiError {
            code: "AuthFailure.SignatureFailure".into(),
            message: "bad sign".into(),
            request_id: "rid-auth".into(),
        };
        assert_eq!(captcha_code_from_error(&cloud), None);
        assert_eq!(
            captcha_code_from_error(&SdkError::Unknown("x".into())),
            None
        );
    }
}
