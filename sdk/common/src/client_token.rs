/// 读取请求 payload 中的 `ClientToken`。
///
/// 带有 `client_token` 字段的请求类型可通过 [`#[derive(GetClientToken)]`](derive@crate::GetClientToken)
/// 自动实现本 trait。是否允许网络失败与 5xx 自动重试，由
/// [`has_nonempty_client_token`](Self::has_nonempty_client_token) 根据当前值判断。
pub trait GetClientToken {
    /// 返回当前请求中的 `ClientToken`。未填写时返回 `None`。
    fn get_client_token(&self) -> Option<&str>;

    /// 当前 `ClientToken` 是否为非空字符串。
    ///
    /// 空串和只含空白的值视为未填写。
    fn has_nonempty_client_token(&self) -> bool {
        self.get_client_token()
            .is_some_and(|token| !token.trim().is_empty())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(crate::GetClientToken)]
    struct OptionalToken {
        client_token: Option<String>,
    }

    #[derive(crate::GetClientToken)]
    struct RequiredToken {
        client_token: String,
    }

    #[test]
    fn optional_token_reads_current_value() {
        let empty = OptionalToken { client_token: None };
        assert_eq!(empty.get_client_token(), None);
        assert!(!empty.has_nonempty_client_token());

        let blank = OptionalToken {
            client_token: Some("  ".into()),
        };
        assert_eq!(blank.get_client_token(), Some("  "));
        assert!(!blank.has_nonempty_client_token());

        let filled = OptionalToken {
            client_token: Some("tok".into()),
        };
        assert_eq!(filled.get_client_token(), Some("tok"));
        assert!(filled.has_nonempty_client_token());
    }

    #[test]
    fn required_token_reads_current_value() {
        let blank = RequiredToken {
            client_token: String::new(),
        };
        assert!(!blank.has_nonempty_client_token());

        let filled = RequiredToken {
            client_token: "tok".into(),
        };
        assert_eq!(filled.get_client_token(), Some("tok"));
        assert!(filled.has_nonempty_client_token());
    }
}
