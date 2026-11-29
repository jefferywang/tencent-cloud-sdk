//! `imageMogr2` 处理参数构造器
//!
//! 覆盖官方文档：缩放 / 裁剪 / 旋转 / 格式 / 质量 / DPI / 渐进 / 动图 / 模糊 / 亮度 /
//! 对比度 / 锐化 / 灰度 / 去元信息 / 限制大小等。
//!
//! 官方文档索引（COS / CI）：
//! - 基础处理总览：COS <https://cloud.tencent.com/document/product/436/113295> · <https://cloud.tencent.com/document/product/436/113313>
//! - 缩放：CI <https://cloud.tencent.com/document/product/460/36540>
//! - 裁剪：CI <https://cloud.tencent.com/document/product/460/36541>
//! - 索引切割：CI <https://cloud.tencent.com/document/product/460/104326>
//! - 旋转：CI <https://cloud.tencent.com/document/product/460/36542>
//! - 格式转换：CI <https://cloud.tencent.com/document/product/460/36543>
//! - 质量变换：CI <https://cloud.tencent.com/document/product/460/36544>
//! - 图片 DPI：CI <https://cloud.tencent.com/document/product/460/129119>
//! - 渐进显示：CI <https://cloud.tencent.com/document/product/460/86580>
//! - 动图截帧：CI <https://cloud.tencent.com/document/product/460/86526>
//! - 高斯模糊：CI <https://cloud.tencent.com/document/product/460/36545>
//! - 亮度：CI <https://cloud.tencent.com/document/product/460/51808>
//! - 对比度：CI <https://cloud.tencent.com/document/product/460/51809>
//! - 锐化：CI <https://cloud.tencent.com/document/product/460/36546>
//! - 灰度图：CI <https://cloud.tencent.com/document/product/460/66519>
//! - 去除元信息：CI <https://cloud.tencent.com/document/product/460/36547>
//! - 限制图片大小：CI <https://cloud.tencent.com/document/product/460/56732>
//! - 合成动图：COS <https://cloud.tencent.com/document/product/436/121168> · CI <https://cloud.tencent.com/document/product/460/94310>
//! - AIGC 打标：COS <https://cloud.tencent.com/document/product/436/124900> · CI <https://cloud.tencent.com/document/product/460/122024>
//! - WebP 压缩：CI <https://cloud.tencent.com/document/product/460/60524>
//! - HEIF 压缩：CI <https://cloud.tencent.com/document/product/460/60525>
//! - TPG 压缩：CI <https://cloud.tencent.com/document/product/460/60526>
//! - AVIF 压缩：CI <https://cloud.tencent.com/document/product/460/60527>
//! - SVG 压缩：CI <https://cloud.tencent.com/document/product/460/78141>
//! - HDR：CI <https://cloud.tencent.com/document/product/460/118210>
//! - 管道操作符：CI <https://cloud.tencent.com/document/product/460/15293>

use std::fmt;

/// `imageMogr2` 处理规则（可管道拼接）
///
/// ```
/// use tencent_cloud_cos::ci::ImageMogr2;
///
/// let rule = ImageMogr2::new()
///     .thumbnail("!50p")
///     .format("jpg")
///     .quality(80)
///     .strip()
///     .build();
/// assert_eq!(rule, "imageMogr2/thumbnail/!50p/format/jpg/quality/80/strip");
/// ```
#[derive(Debug, Clone, Default)]
pub struct ImageMogr2 {
    ops: Vec<String>,
}

impl ImageMogr2 {
    /// 空规则
    pub fn new() -> Self {
        Self::default()
    }

    /// 追加原始操作片段（不含前缀 `/`），如 `thumbnail/!50p`
    pub fn op(mut self, segment: impl Into<String>) -> Self {
        self.ops.push(segment.into());
        self
    }

    /// 缩放：`/thumbnail/{spec}`，如 `!50p`、`100x`、`x100`、`100x100!`
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/113295>
    /// - CI：<https://cloud.tencent.com/document/product/460/36540>
    pub fn thumbnail(self, spec: impl Into<String>) -> Self {
        self.op(format!("thumbnail/{}", spec.into()))
    }

    /// Pad 模式：`/pad/{0|1}`
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/113295>
    /// - CI：<https://cloud.tencent.com/document/product/460/36540>
    pub fn pad(self, enable: bool) -> Self {
        self.op(format!("pad/{}", if enable { 1 } else { 0 }))
    }

    /// 填充色（URL 安全 Base64）：`/color/{encoded}`
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/113295>
    /// - CI：<https://cloud.tencent.com/document/product/460/36540>
    pub fn color(self, encoded: impl Into<String>) -> Self {
        self.op(format!("color/{}", encoded.into()))
    }

    /// 自定义裁剪：`/cut/{wxhxdx-dy}` 或附加 gravity
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/113295>
    /// - CI：<https://cloud.tencent.com/document/product/460/36541>
    pub fn cut(self, spec: impl Into<String>) -> Self {
        self.op(format!("cut/{}", spec.into()))
    }

    /// 缩放裁剪：`/crop/{wxh}`
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/113295>
    /// - CI：<https://cloud.tencent.com/document/product/460/36541>
    pub fn crop(self, spec: impl Into<String>) -> Self {
        self.op(format!("crop/{}", spec.into()))
    }

    /// 内切圆：`/iradius/{r}`
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/113295>
    /// - CI：<https://cloud.tencent.com/document/product/460/36541>
    pub fn iradius(self, radius: u32) -> Self {
        self.op(format!("iradius/{radius}"))
    }

    /// 圆角：`/rradius/{r}`
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/113295>
    /// - CI：<https://cloud.tencent.com/document/product/460/36541>
    pub fn rradius(self, radius: u32) -> Self {
        self.op(format!("rradius/{radius}"))
    }

    /// 人脸智能裁剪：`/scrop/{wxh}`
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/113295>
    /// - CI：<https://cloud.tencent.com/document/product/460/36541>
    pub fn scrop(self, spec: impl Into<String>) -> Self {
        self.op(format!("scrop/{}", spec.into()))
    }

    /// 自适应裁剪：`/rcrop/{minx\max}`
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/113295>
    /// - CI：<https://cloud.tencent.com/document/product/460/36541>
    pub fn rcrop(self, spec: impl Into<String>) -> Self {
        self.op(format!("rcrop/{}", spec.into()))
    }

    /// 索引切割宽度：`/indexcrop/width/{w}`
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/113313>
    /// - CI：<https://cloud.tencent.com/document/product/460/104326>
    pub fn indexcrop_width(self, width: u32) -> Self {
        self.op(format!("indexcrop/width/{width}"))
    }

    /// 索引切割高度：`/indexcrop/height/{h}`
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/113313>
    /// - CI：<https://cloud.tencent.com/document/product/460/104326>
    pub fn indexcrop_height(self, height: u32) -> Self {
        self.op(format!("indexcrop/height/{height}"))
    }

    /// 索引切割块索引：`/indexcrop/index/{i}`
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/113313>
    /// - CI：<https://cloud.tencent.com/document/product/460/104326>
    pub fn indexcrop_index(self, index: u32) -> Self {
        self.op(format!("indexcrop/index/{index}"))
    }

    /// 顺时针旋转：`/rotate/{deg}`
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/113295>
    /// - CI：<https://cloud.tencent.com/document/product/460/36542>
    pub fn rotate(self, degree: u32) -> Self {
        self.op(format!("rotate/{degree}"))
    }

    /// 自适应旋转：`/auto-orient`
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/113295>
    /// - CI：<https://cloud.tencent.com/document/product/460/36542>
    pub fn auto_orient(self) -> Self {
        self.op("auto-orient")
    }

    /// 镜像：`/flip/{vertical|horizontal}`
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/113295>
    /// - CI：<https://cloud.tencent.com/document/product/460/36542>
    pub fn flip(self, mode: impl Into<String>) -> Self {
        self.op(format!("flip/{}", mode.into()))
    }

    /// 格式转换：`/format/{fmt}`
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/113295>
    /// - CI：<https://cloud.tencent.com/document/product/460/36543>
    pub fn format(self, fmt: impl Into<String>) -> Self {
        self.op(format!("format/{}", fmt.into()))
    }

    /// 备份转码格式：`/backup-format/{fmt}`
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/113295>
    /// - CI：<https://cloud.tencent.com/document/product/460/36543>
    pub fn backup_format(self, fmt: impl Into<String>) -> Self {
        self.op(format!("backup-format/{}", fmt.into()))
    }

    /// 动图单独转码：`/anima-format/{fmt}`
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/113295>
    /// - CI：<https://cloud.tencent.com/document/product/460/36543>
    pub fn anima_format(self, fmt: impl Into<String>) -> Self {
        self.op(format!("anima-format/{}", fmt.into()))
    }

    /// 绝对质量：`/quality/{q}`（可带 `!` 强制，传入 `"90!"`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/113295>
    /// - CI：<https://cloud.tencent.com/document/product/460/36544>
    pub fn quality(self, quality: impl fmt::Display) -> Self {
        self.op(format!("quality/{quality}"))
    }

    /// 相对质量：`/rquality/{q}`
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/113295>
    /// - CI：<https://cloud.tencent.com/document/product/460/36544>
    pub fn rquality(self, quality: u32) -> Self {
        self.op(format!("rquality/{quality}"))
    }

    /// 最低质量：`/lquality/{q}`
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/113295>
    /// - CI：<https://cloud.tencent.com/document/product/460/36544>
    pub fn lquality(self, quality: u32) -> Self {
        self.op(format!("lquality/{quality}"))
    }

    /// 图片 DPI：`/density/{dpi}`，取值 1–1200（GIF 不支持）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/113295>
    /// - CI：<https://cloud.tencent.com/document/product/460/129119>
    pub fn density(self, dpi: u32) -> Self {
        self.op(format!("density/{dpi}"))
    }

    /// 渐进显示：`/interlace/{0|1}`
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/113295>
    /// - CI：<https://cloud.tencent.com/document/product/460/86580>
    pub fn interlace(self, mode: u8) -> Self {
        self.op(format!("interlace/{mode}"))
    }

    /// 动图截单帧：`/frame/{n}`
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/113295>
    /// - CI：<https://cloud.tencent.com/document/product/460/86526>
    pub fn frame(self, n: u32) -> Self {
        self.op(format!("frame/{n}"))
    }

    /// 动图优化（截取型）：`/cgif/{n}`
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/113295>
    /// - CI：<https://cloud.tencent.com/document/product/460/86526>
    pub fn cgif(self, frame_number: u32) -> Self {
        self.op(format!("cgif/{frame_number}"))
    }

    /// 动图优化（抽帧型）：`/egif/{interval}`
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/113295>
    /// - CI：<https://cloud.tencent.com/document/product/460/86526>
    pub fn egif(self, frame_interval: u32) -> Self {
        self.op(format!("egif/{frame_interval}"))
    }

    /// 高斯模糊：`/blur/{radius}x{sigma}`
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/113295>
    /// - CI：<https://cloud.tencent.com/document/product/460/36545>
    pub fn blur(self, radius: u32, sigma: u32) -> Self {
        self.op(format!("blur/{radius}x{sigma}"))
    }

    /// 亮度：`/bright/{v}`，[-100, 100]
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/113295>
    /// - CI：<https://cloud.tencent.com/document/product/460/51808>
    pub fn bright(self, value: i32) -> Self {
        self.op(format!("bright/{value}"))
    }

    /// 对比度：`/contrast/{v}`，[-100, 100]
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/113295>
    /// - CI：<https://cloud.tencent.com/document/product/460/51809>
    pub fn contrast(self, value: i32) -> Self {
        self.op(format!("contrast/{value}"))
    }

    /// 锐化：`/sharpen/{v}`，[10, 300]
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/113295>
    /// - CI：<https://cloud.tencent.com/document/product/460/36546>
    pub fn sharpen(self, value: u32) -> Self {
        self.op(format!("sharpen/{value}"))
    }

    /// 灰度：`/grayscale/{0|1}`
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/113295>
    /// - CI：<https://cloud.tencent.com/document/product/460/66519>
    pub fn grayscale(self, enable: bool) -> Self {
        self.op(format!("grayscale/{}", if enable { 1 } else { 0 }))
    }

    /// 去除元信息：`/strip`
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/113295>
    /// - CI：<https://cloud.tencent.com/document/product/460/36547>
    pub fn strip(self) -> Self {
        self.op("strip")
    }

    /// 限制处理后大小：`/size-limit/{limit}`，如 `15k!`
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/113313>
    /// - CI：<https://cloud.tencent.com/document/product/460/56732>
    pub fn size_limit(self, limit: impl Into<String>) -> Self {
        self.op(format!("size-limit/{}", limit.into()))
    }

    /// 体积大于原图则返回原图：`/minsize/1`
    pub fn minsize(self) -> Self {
        self.op("minsize/1")
    }

    /// 处理失败时返回原图：`/ignore-error/1`
    pub fn ignore_error(self) -> Self {
        self.op("ignore-error/1")
    }

    /// 合成动图：`/animate/duration/{ms}/images/{b64}/...`
    ///
    /// `images` 为 URL 安全 Base64 编码后的图片链接列表（最多 19 个）。
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/121168>
    /// - CI：<https://cloud.tencent.com/document/product/460/94310>
    pub fn animate(self, duration_ms: u32, images_b64: &[impl AsRef<str>]) -> Self {
        let mut seg = format!("animate/duration/{duration_ms}/images");
        for img in images_b64 {
            seg.push('/');
            seg.push_str(img.as_ref());
        }
        self.op(seg)
    }

    /// AIGC 元数据打标：`/AIGCMetadata/...`
    ///
    /// 各字段值需为 URL 安全 Base64。
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/124900>
    /// - CI：<https://cloud.tencent.com/document/product/460/122024>
    pub fn aigc_metadata(
        self,
        label_b64: impl AsRef<str>,
        content_producer_b64: impl AsRef<str>,
        produce_id_b64: impl AsRef<str>,
    ) -> Self {
        self.op(format!(
            "AIGCMetadata/Label/{}/ContentProducer/{}/ProduceID/{}",
            label_b64.as_ref(),
            content_producer_b64.as_ref(),
            produce_id_b64.as_ref()
        ))
    }

    /// 追加 AIGC 可选字段（`ReservedCode1` 等）
    pub fn aigc_field(self, name: impl AsRef<str>, value_b64: impl AsRef<str>) -> Self {
        self.op(format!("{}/{}", name.as_ref(), value_b64.as_ref()))
    }

    /// 便捷：压缩为 WebP（基础压缩）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/113295>
    /// - CI：<https://cloud.tencent.com/document/product/460/60524>
    pub fn format_webp(self) -> Self {
        self.format("webp")
    }

    /// 便捷：HEIF 压缩（需开通图片高级压缩）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/113295>
    /// - CI：<https://cloud.tencent.com/document/product/460/60525>
    pub fn format_heif(self) -> Self {
        self.format("heif")
    }

    /// 便捷：TPG 压缩（需开通图片高级压缩）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/113295>
    /// - CI：<https://cloud.tencent.com/document/product/460/60526>
    pub fn format_tpg(self) -> Self {
        self.format("tpg")
    }

    /// 便捷：AVIF 压缩（需开通图片高级压缩）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/113295>
    /// - CI：<https://cloud.tencent.com/document/product/460/60527>
    pub fn format_avif(self) -> Self {
        self.format("avif")
    }

    /// 便捷：SVG 压缩 `format/svgc`（输入须为 SVG，需开通图片高级压缩）
    ///
    /// 官方文档（CI）：<https://cloud.tencent.com/document/product/460/78141>
    pub fn format_svgc(self) -> Self {
        self.format("svgc")
    }

    /// 保留或丢弃 HDR：`/hdr/{0|1}`，需与其它 `imageMogr2` 处理搭配
    ///
    /// 官方文档（CI）：<https://cloud.tencent.com/document/product/460/118210>
    pub fn hdr(self, keep: bool) -> Self {
        self.op(format!("hdr/{}", if keep { 1 } else { 0 }))
    }

    /// 生成 `imageMogr2/...` 规则字符串
    pub fn build(&self) -> String {
        if self.ops.is_empty() {
            "imageMogr2".into()
        } else {
            format!("imageMogr2/{}", self.ops.join("/"))
        }
    }

    /// 与另一条规则管道拼接（`|`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/119428>
    /// - CI：<https://cloud.tencent.com/document/product/460/15293>
    pub fn pipe(&self, other: impl AsRef<str>) -> String {
        format!("{}|{}", self.build(), other.as_ref())
    }

    /// 样式引用：`style/{name}`
    pub fn style(name: impl AsRef<str>) -> String {
        format!("style/{}", name.as_ref())
    }
}

impl fmt::Display for ImageMogr2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.build())
    }
}
