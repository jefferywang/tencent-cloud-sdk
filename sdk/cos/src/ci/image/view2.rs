//! `imageView2` 快速缩略模板
//!
//! 官方文档：
//! - COS：<https://cloud.tencent.com/document/product/436/113312>
//! - CI：<https://cloud.tencent.com/document/product/460/6929>

use std::fmt;

/// `imageView2` 缩略模板构造器
///
/// 官方文档：
/// - COS：<https://cloud.tencent.com/document/product/436/113312>
/// - CI：<https://cloud.tencent.com/document/product/460/6929>
#[derive(Debug, Clone)]
pub struct ImageView2 {
    mode: u8,
    width: Option<u32>,
    height: Option<u32>,
    format: Option<String>,
    quality: Option<String>,
    rquality: Option<u32>,
    lquality: Option<u32>,
    ignore_error: bool,
}

impl ImageView2 {
    /// 创建指定模式（0–5）的模板
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/113312>
    /// - CI：<https://cloud.tencent.com/document/product/460/6929>
    pub fn mode(mode: u8) -> Self {
        Self {
            mode,
            width: None,
            height: None,
            format: None,
            quality: None,
            rquality: None,
            lquality: None,
            ignore_error: false,
        }
    }

    /// `/w/{width}`
    pub fn width(mut self, w: u32) -> Self {
        self.width = Some(w);
        self
    }

    /// `/h/{height}`
    pub fn height(mut self, h: u32) -> Self {
        self.height = Some(h);
        self
    }

    /// `/format/{fmt}`
    pub fn format(mut self, fmt: impl Into<String>) -> Self {
        self.format = Some(fmt.into());
        self
    }

    /// `/q/{quality}`（可传 `"85!"` 强制）
    pub fn quality(mut self, q: impl fmt::Display) -> Self {
        self.quality = Some(q.to_string());
        self
    }

    /// `/rq/{rquality}`
    pub fn rquality(mut self, q: u32) -> Self {
        self.rquality = Some(q);
        self
    }

    /// `/lq/{lquality}`
    pub fn lquality(mut self, q: u32) -> Self {
        self.lquality = Some(q);
        self
    }

    /// `/ignore-error/1`
    pub fn ignore_error(mut self) -> Self {
        self.ignore_error = true;
        self
    }

    /// 生成 `imageView2/...` 规则字符串
    pub fn build(&self) -> String {
        let mut s = format!("imageView2/{}", self.mode);
        if let Some(w) = self.width {
            s.push_str(&format!("/w/{w}"));
        }
        if let Some(h) = self.height {
            s.push_str(&format!("/h/{h}"));
        }
        if let Some(fmt) = &self.format {
            s.push_str(&format!("/format/{fmt}"));
        }
        if let Some(q) = &self.quality {
            s.push_str(&format!("/q/{q}"));
        }
        if let Some(q) = self.rquality {
            s.push_str(&format!("/rq/{q}"));
        }
        if let Some(q) = self.lquality {
            s.push_str(&format!("/lq/{q}"));
        }
        if self.ignore_error {
            s.push_str("/ignore-error/1");
        }
        s
    }
}

impl fmt::Display for ImageView2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.build())
    }
}
