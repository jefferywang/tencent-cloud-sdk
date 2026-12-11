use std::{fmt::Display, str::FromStr};

use crate::SdkError;

/// 请求方式(Request Method)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ReqMethod {
    /// get
    // Get,

    /// post (default)
    #[default]
    Post,
}

impl ReqMethod {
    pub fn as_str(&self) -> &'static str {
        match self {
            // ReqMethod::Get => "GET",
            ReqMethod::Post => "POST",
        }
    }
}

impl Display for ReqMethod {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl AsRef<str> for ReqMethod {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl FromStr for ReqMethod {
    type Err = SdkError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let normalized = s.trim().to_ascii_lowercase();
        let method = match normalized.as_str() {
            // "get" => ReqMethod::Get,
            "post" => ReqMethod::Post,
            _ => {
                return Err(SdkError::ParseReqMethodError(s.to_owned()));
            }
        };
        Ok(method)
    }
}

impl TryFrom<&str> for ReqMethod {
    type Error = SdkError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl TryFrom<String> for ReqMethod {
    type Error = SdkError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl TryFrom<&String> for ReqMethod {
    type Error = SdkError;

    fn try_from(value: &String) -> Result<Self, Self::Error> {
        value.as_str().parse()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_req_method() {
        // let method = ReqMethod::Get;
        // assert_eq!(format!("{}", method), "GET");
        // assert_eq!(method.as_str(), "GET");
        // assert_eq!(method.to_string(), "GET");
        // assert_eq!(method.as_ref(), "GET");

        let method = ReqMethod::Post;
        assert_eq!(format!("{}", method), "POST");
        assert_eq!(method.as_str(), "POST");
        assert_eq!(method.to_string(), "POST");
        assert_eq!(method.as_ref(), "POST");
    }

    #[test]
    fn test_req_method_from_str() {
        // from_str
        // assert_eq!("GET".parse::<ReqMethod>().unwrap(), ReqMethod::Get);
        assert_eq!("POST".parse::<ReqMethod>().unwrap(), ReqMethod::Post);
        // assert_eq!("get".parse::<ReqMethod>().unwrap(), ReqMethod::Get);
        assert_eq!("post".parse::<ReqMethod>().unwrap(), ReqMethod::Post);
        assert!(matches!(
            "invalid".parse::<ReqMethod>(),
            Err(SdkError::ParseReqMethodError(_))
        ));

        // from String
        // assert_eq!(
        //     "GET".to_string().parse::<ReqMethod>().unwrap(),
        //     ReqMethod::Get
        // );
        assert_eq!(
            "POST".to_string().parse::<ReqMethod>().unwrap(),
            ReqMethod::Post
        );
        assert!("invalid".to_string().parse::<ReqMethod>().is_err());

        // try from &str
        // assert_eq!(ReqMethod::try_from("GET").unwrap(), ReqMethod::Get);
        assert_eq!(ReqMethod::try_from("POST").unwrap(), ReqMethod::Post);
        assert!(ReqMethod::try_from("invalid").is_err());

        // try from String
        // assert_eq!(
        //     ReqMethod::try_from("GET".to_string()).unwrap(),
        //     ReqMethod::Get
        // );
        assert_eq!(
            ReqMethod::try_from("POST".to_string()).unwrap(),
            ReqMethod::Post
        );
        assert!(ReqMethod::try_from("invalid".to_string()).is_err());

        // try
        // assert_eq!(
        //     ReqMethod::try_from(&"GET".to_string()).unwrap(),
        //     ReqMethod::Get
        // );
        assert_eq!(
            ReqMethod::try_from(&"POST".to_string()).unwrap(),
            ReqMethod::Post
        );
        assert!(ReqMethod::try_from(&"invalid".to_string()).is_err());
    }
}
