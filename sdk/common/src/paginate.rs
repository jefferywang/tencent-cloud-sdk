//! Offset / Limit 与 NextToken 分页封装。
//!
//! 产品接口仍按单页调用，请求和响应继续暴露原始分页字段。
//! 本模块在此之上提供自动翻页：从当前 `offset` 或 `next_token` 开始，
//! 逐页拉取直到结束。

use std::{collections::HashSet, fmt, future::Future, pin::Pin};

use crate::{SdkError, SdkResponse, SdkResult};

/// 防止异常响应导致无限翻页。
const MAX_PAGES: u32 = 10_000;

type FetchFuture<Resp> = Pin<Box<dyn Future<Output = SdkResult<SdkResponse<Resp>>> + Send>>;
type FetchFn<Req, Resp> = Box<dyn FnMut(Req) -> FetchFuture<Resp> + Send>;

/// 可按 `Offset` / `Limit` 翻页的请求。
pub trait OffsetLimitRequest: Clone + Send {
    /// 当前偏移量；未设置时视为 `0`。
    fn pagination_offset(&self) -> u64;

    /// 当前页大小；未设置时返回 `None`，由服务端默认值决定。
    fn pagination_limit(&self) -> Option<u64>;

    /// 写入下一页偏移量。
    fn set_pagination_offset(&mut self, offset: u64);

    /// 写入页大小。
    fn set_pagination_limit(&mut self, limit: u64);
}

/// 可统计本页条数的分页响应。
pub trait OffsetLimitPage: Send {
    /// 服务端返回的总数。未知时返回 `None`，翻页改看本页条数。
    fn page_total_count(&self) -> Option<u64>;

    /// 本页条目数，用于推进 `Offset`。
    fn page_item_count(&self) -> usize;
}

/// 按 `Offset` / `Limit` 自动翻页。
///
/// 原始单页接口保持不变。本类型从请求里已有的 `offset` 开始，
/// 按每页实际返回条数推进，直到空页、短页或达到总数。
pub struct OffsetLimitPaginator<Req, Resp> {
    request: Req,
    fetch: FetchFn<Req, Resp>,
    next_offset: u64,
    pages: u32,
    done: bool,
}

impl<Req, Resp> fmt::Debug for OffsetLimitPaginator<Req, Resp>
where
    Req: fmt::Debug,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OffsetLimitPaginator")
            .field("request", &self.request)
            .field("next_offset", &self.next_offset)
            .field("pages", &self.pages)
            .field("done", &self.done)
            .finish()
    }
}

impl<Req, Resp> OffsetLimitPaginator<Req, Resp>
where
    Req: OffsetLimitRequest,
    Resp: OffsetLimitPage,
{
    /// 用请求模板和单页拉取函数构造翻页器。
    pub fn new<F, Fut>(request: Req, mut fetch: F) -> Self
    where
        F: FnMut(Req) -> Fut + Send + 'static,
        Fut: Future<Output = SdkResult<SdkResponse<Resp>>> + Send + 'static,
    {
        let next_offset = request.pagination_offset();
        Self {
            request,
            fetch: Box::new(move |req| Box::pin(fetch(req))),
            next_offset,
            pages: 0,
            done: false,
        }
    }

    /// 拉取下一页。没有更多数据时返回 `Ok(None)`。
    ///
    /// 首页即使为空也会返回该页，便于读取 `total_count` 和 `RequestId`。
    pub async fn next_page(&mut self) -> SdkResult<Option<SdkResponse<Resp>>> {
        if self.done {
            return Ok(None);
        }
        if self.pages >= MAX_PAGES {
            self.done = true;
            return Err(SdkError::Unknown(format!(
                "pagination exceeded {MAX_PAGES} pages"
            )));
        }

        let mut request = self.request.clone();
        request.set_pagination_offset(self.next_offset);
        let page = (self.fetch)(request).await?;
        self.pages += 1;

        let count = page.page_item_count() as u64;
        if count == 0 {
            self.done = true;
            return if self.pages == 1 {
                Ok(Some(page))
            } else {
                Ok(None)
            };
        }

        self.next_offset = self.next_offset.saturating_add(count);
        let reached_total = page
            .page_total_count()
            .is_some_and(|total| total > 0 && self.next_offset >= total);
        let short_page = self
            .request
            .pagination_limit()
            .is_some_and(|limit| limit > 0 && count < limit);
        if reached_total || short_page {
            self.done = true;
        }

        Ok(Some(page))
    }

    /// 拉取剩余全部页。
    pub async fn collect_pages(mut self) -> SdkResult<Vec<SdkResponse<Resp>>> {
        let mut pages = Vec::new();
        while let Some(page) = self.next_page().await? {
            pages.push(page);
        }
        Ok(pages)
    }
}

/// 可按 `NextToken` 翻页的请求。
pub trait TokenRequest: Clone + Send {
    /// 当前翻页标记。
    fn pagination_token(&self) -> Option<&str>;

    /// 写入下一页标记；`None` 表示从头开始。
    fn set_pagination_token(&mut self, token: Option<String>);
}

/// 带下一页标记的响应。
pub trait TokenPage: Send {
    /// 下一页标记。`None` 或空字符串表示已经到最后一页。
    fn page_next_token(&self) -> Option<&str>;
}

/// 按 `NextToken` 自动翻页。
///
/// 原始单页接口保持不变。本类型把上一页返回的 token 写回下一次请求，
/// 直到服务端不再返回有效 token。若下一页 token 与本次请求相同，或回到已经用过的 token，
/// 立即返回错误，避免空转到页数上限。
pub struct TokenPaginator<Req, Resp> {
    request: Req,
    fetch: FetchFn<Req, Resp>,
    next_token: Option<String>,
    seen_tokens: HashSet<String>,
    pages: u32,
    done: bool,
}

impl<Req, Resp> fmt::Debug for TokenPaginator<Req, Resp>
where
    Req: fmt::Debug,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TokenPaginator")
            .field("request", &self.request)
            .field("next_token", &self.next_token)
            .field("seen_tokens", &self.seen_tokens.len())
            .field("pages", &self.pages)
            .field("done", &self.done)
            .finish()
    }
}

impl<Req, Resp> TokenPaginator<Req, Resp>
where
    Req: TokenRequest,
    Resp: TokenPage,
{
    /// 用请求模板和单页拉取函数构造翻页器。
    pub fn new<F, Fut>(request: Req, mut fetch: F) -> Self
    where
        F: FnMut(Req) -> Fut + Send + 'static,
        Fut: Future<Output = SdkResult<SdkResponse<Resp>>> + Send + 'static,
    {
        let next_token = request
            .pagination_token()
            .filter(|token| !token.is_empty())
            .map(ToOwned::to_owned);
        Self {
            request,
            fetch: Box::new(move |req| Box::pin(fetch(req))),
            next_token,
            seen_tokens: HashSet::new(),
            pages: 0,
            done: false,
        }
    }

    /// 拉取下一页。没有更多数据时返回 `Ok(None)`。
    ///
    /// 若服务端返回的下一页 token 与本次请求相同，或回到已经用过的 token，
    /// 返回 [`SdkError::Unknown`] 并停止翻页。
    pub async fn next_page(&mut self) -> SdkResult<Option<SdkResponse<Resp>>> {
        if self.done {
            return Ok(None);
        }
        if self.pages >= MAX_PAGES {
            self.done = true;
            return Err(SdkError::Unknown(format!(
                "pagination exceeded {MAX_PAGES} pages"
            )));
        }

        let used_token = self.next_token.clone();
        let mut request = self.request.clone();
        request.set_pagination_token(used_token.clone());
        let page = (self.fetch)(request).await?;
        self.pages += 1;

        let returned = page
            .page_next_token()
            .filter(|token| !token.is_empty())
            .map(ToOwned::to_owned);
        if let Some(token) = returned.as_deref()
            && (used_token.as_deref() == Some(token) || self.seen_tokens.contains(token))
        {
            self.done = true;
            return Err(SdkError::Unknown("pagination token did not advance".into()));
        }
        if let Some(token) = used_token {
            self.seen_tokens.insert(token);
        }

        self.next_token = returned;
        if self.next_token.is_none() {
            self.done = true;
        }

        Ok(Some(page))
    }

    /// 拉取剩余全部页。
    pub async fn collect_pages(mut self) -> SdkResult<Vec<SdkResponse<Resp>>> {
        let mut pages = Vec::new();
        while let Some(page) = self.next_page().await? {
            pages.push(page);
        }
        Ok(pages)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Clone)]
    struct ListReq {
        offset: Option<u64>,
        limit: Option<u64>,
    }

    impl OffsetLimitRequest for ListReq {
        fn pagination_offset(&self) -> u64 {
            self.offset.unwrap_or(0)
        }

        fn pagination_limit(&self) -> Option<u64> {
            self.limit
        }

        fn set_pagination_offset(&mut self, offset: u64) {
            self.offset = Some(offset);
        }

        fn set_pagination_limit(&mut self, limit: u64) {
            self.limit = Some(limit);
        }
    }

    #[derive(Debug)]
    struct ListResp {
        total_count: u64,
        items: Vec<u64>,
    }

    impl OffsetLimitPage for ListResp {
        fn page_total_count(&self) -> Option<u64> {
            Some(self.total_count)
        }

        fn page_item_count(&self) -> usize {
            self.items.len()
        }
    }

    #[tokio::test]
    async fn offset_limit_paginator_walks_all_pages() {
        let paginator = OffsetLimitPaginator::new(
            ListReq {
                offset: None,
                limit: Some(2),
            },
            |req| async move {
                let offset = req.offset.unwrap_or(0);
                let items: Vec<u64> = (offset..5).take(2).collect();
                Ok(SdkResponse::new(
                    ListResp {
                        total_count: 5,
                        items,
                    },
                    format!("req-{offset}"),
                ))
            },
        );

        let pages = paginator.collect_pages().await.unwrap();
        let items: Vec<u64> = pages
            .into_iter()
            .flat_map(|page| page.into_inner().items)
            .collect();
        assert_eq!(items, vec![0, 1, 2, 3, 4]);
    }

    #[tokio::test]
    async fn offset_limit_paginator_returns_empty_first_page() {
        let mut paginator = OffsetLimitPaginator::new(
            ListReq {
                offset: None,
                limit: Some(20),
            },
            |_req| async move {
                Ok(SdkResponse::new(
                    ListResp {
                        total_count: 0,
                        items: Vec::new(),
                    },
                    "empty".into(),
                ))
            },
        );

        let first = paginator.next_page().await.unwrap().unwrap();
        assert!(first.items.is_empty());
        assert!(paginator.next_page().await.unwrap().is_none());
    }

    #[derive(Debug, Clone)]
    struct TokenReq {
        next_token: Option<String>,
    }

    impl TokenRequest for TokenReq {
        fn pagination_token(&self) -> Option<&str> {
            self.next_token.as_deref()
        }

        fn set_pagination_token(&mut self, token: Option<String>) {
            self.next_token = token;
        }
    }

    #[derive(Debug)]
    struct TokenResp {
        next_token: Option<String>,
        items: Vec<&'static str>,
    }

    impl TokenPage for TokenResp {
        fn page_next_token(&self) -> Option<&str> {
            self.next_token.as_deref()
        }
    }

    #[tokio::test]
    async fn token_paginator_follows_next_token() {
        let paginator = TokenPaginator::new(TokenReq { next_token: None }, |req| async move {
            match req.next_token.as_deref() {
                None => Ok(SdkResponse::new(
                    TokenResp {
                        next_token: Some("t2".into()),
                        items: vec!["a"],
                    },
                    "p1".into(),
                )),
                Some("t2") => Ok(SdkResponse::new(
                    TokenResp {
                        next_token: Some(String::new()),
                        items: vec!["b"],
                    },
                    "p2".into(),
                )),
                other => panic!("unexpected token: {other:?}"),
            }
        });

        let pages = paginator.collect_pages().await.unwrap();
        let items: Vec<&str> = pages
            .into_iter()
            .flat_map(|page| page.into_inner().items)
            .collect();
        assert_eq!(items, vec!["a", "b"]);
    }

    #[tokio::test]
    async fn token_paginator_rejects_repeated_token() {
        let mut paginator = TokenPaginator::new(TokenReq { next_token: None }, |req| async move {
            match req.next_token.as_deref() {
                None => Ok(SdkResponse::new(
                    TokenResp {
                        next_token: Some("t2".into()),
                        items: vec!["a"],
                    },
                    "p1".into(),
                )),
                Some("t2") => Ok(SdkResponse::new(
                    TokenResp {
                        next_token: Some("t2".into()),
                        items: vec!["b"],
                    },
                    "p2".into(),
                )),
                other => panic!("unexpected token: {other:?}"),
            }
        });

        let first = paginator.next_page().await.unwrap().unwrap();
        assert_eq!(first.items, vec!["a"]);
        let err = paginator
            .next_page()
            .await
            .expect_err("repeated token should stop pagination");
        match err {
            SdkError::Unknown(message) => {
                assert!(
                    message.contains("pagination token did not advance"),
                    "{message}"
                );
            }
            other => panic!("expected Unknown, got {other:?}"),
        }
        assert!(paginator.next_page().await.unwrap().is_none());
    }

    #[tokio::test]
    async fn token_paginator_rejects_repeated_resume_token() {
        let mut paginator = TokenPaginator::new(
            TokenReq {
                next_token: Some("t1".into()),
            },
            |req| async move {
                assert_eq!(req.next_token.as_deref(), Some("t1"));
                Ok(SdkResponse::new(
                    TokenResp {
                        next_token: Some("t1".into()),
                        items: vec!["a"],
                    },
                    "p1".into(),
                ))
            },
        );

        let err = paginator
            .next_page()
            .await
            .expect_err("resume token that does not advance should fail");
        match err {
            SdkError::Unknown(message) => {
                assert!(
                    message.contains("pagination token did not advance"),
                    "{message}"
                );
            }
            other => panic!("expected Unknown, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn token_paginator_rejects_token_cycle() {
        let mut paginator = TokenPaginator::new(TokenReq { next_token: None }, |req| async move {
            match req.next_token.as_deref() {
                None => Ok(SdkResponse::new(
                    TokenResp {
                        next_token: Some("t2".into()),
                        items: vec!["a"],
                    },
                    "p1".into(),
                )),
                Some("t2") => Ok(SdkResponse::new(
                    TokenResp {
                        next_token: Some("t3".into()),
                        items: vec!["b"],
                    },
                    "p2".into(),
                )),
                Some("t3") => Ok(SdkResponse::new(
                    TokenResp {
                        next_token: Some("t2".into()),
                        items: vec!["c"],
                    },
                    "p3".into(),
                )),
                other => panic!("unexpected token: {other:?}"),
            }
        });

        assert_eq!(
            paginator.next_page().await.unwrap().unwrap().items,
            vec!["a"]
        );
        assert_eq!(
            paginator.next_page().await.unwrap().unwrap().items,
            vec!["b"]
        );
        let err = paginator
            .next_page()
            .await
            .expect_err("token cycle should stop pagination");
        match err {
            SdkError::Unknown(message) => {
                assert!(
                    message.contains("pagination token did not advance"),
                    "{message}"
                );
            }
            other => panic!("expected Unknown, got {other:?}"),
        }
    }
}
