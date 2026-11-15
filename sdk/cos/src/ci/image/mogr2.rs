//! `imageMogr2` 处理参数构造器
//!
//! 覆盖官方文档：缩放 / 裁剪 / 旋转 / 格式 / 质量 / 渐进 / 动图 / 模糊 / 亮度 /
//! 对比度 / 锐化 / 灰度 / 去元信息 / 限制大小等。
//!
//! 官方文档索引：
//! - <https://cloud.tencent.com/document/product/436/113295>
//! - <https://cloud.tencent.com/document/product/436/113313>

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
    pub fn thumbnail(self, spec: impl Into<String>) -> Self {
        self.op(format!("thumbnail/{}", spec.into()))
    }

    /// Pad 模式：`/pad/{0|1}`
    pub fn pad(self, enable: bool) -> Self {
        self.op(format!("pad/{}", if enable { 1 } else { 0 }))
    }

    /// 填充色（URL 安全 Base64）：`/color/{encoded}`
    pub fn color(self, encoded: impl Into<String>) -> Self {
        self.op(format!("color/{}", encoded.into()))
    }

    /// 自定义裁剪：`/cut/{wxhxdx-dy}` 或附加 gravity
    pub fn cut(self, spec: impl Into<String>) -> Self {
        self.op(format!("cut/{}", spec.into()))
    }

    /// 缩放裁剪：`/crop/{wxh}`
    pub fn crop(self, spec: impl Into<String>) -> Self {
        self.op(format!("crop/{}", spec.into()))
    }

    /// 内切圆：`/iradius/{r}`
    pub fn iradius(self, radius: u32) -> Self {
        self.op(format!("iradius/{radius}"))
    }

    /// 圆角：`/rradius/{r}`
    pub fn rradius(self, radius: u32) -> Self {
        self.op(format!("rradius/{radius}"))
    }

    /// 人脸智能裁剪：`/scrop/{wxh}`
    pub fn scrop(self, spec: impl Into<String>) -> Self {
        self.op(format!("scrop/{}", spec.into()))
    }

    /// 自适应裁剪：`/rcrop/{minx\max}`
    pub fn rcrop(self, spec: impl Into<String>) -> Self {
        self.op(format!("rcrop/{}", spec.into()))
    }

    /// 索引切割宽度：`/indexcrop/width/{w}`
    pub fn indexcrop_width(self, width: u32) -> Self {
        self.op(format!("indexcrop/width/{width}"))
    }

    /// 索引切割高度：`/indexcrop/height/{h}`
    pub fn indexcrop_height(self, height: u32) -> Self {
        self.op(format!("indexcrop/height/{height}"))
    }

    /// 索引切割块索引：`/indexcrop/index/{i}`
    pub fn indexcrop_index(self, index: u32) -> Self {
        self.op(format!("indexcrop/index/{index}"))
    }

    /// 顺时针旋转：`/rotate/{deg}`
    pub fn rotate(self, degree: u32) -> Self {
        self.op(format!("rotate/{degree}"))
    }

    /// 自适应旋转：`/auto-orient`
    pub fn auto_orient(self) -> Self {
        self.op("auto-orient")
    }

    /// 镜像：`/flip/{vertical|horizontal}`
    pub fn flip(self, mode: impl Into<String>) -> Self {
        self.op(format!("flip/{}", mode.into()))
    }

    /// 格式转换：`/format/{fmt}`
    pub fn format(self, fmt: impl Into<String>) -> Self {
        self.op(format!("format/{}", fmt.into()))
    }

    /// 备份转码格式：`/backup-format/{fmt}`
    pub fn backup_format(self, fmt: impl Into<String>) -> Self {
        self.op(format!("backup-format/{}", fmt.into()))
    }

    /// 动图单独转码：`/anima-format/{fmt}`
    pub fn anima_format(self, fmt: impl Into<String>) -> Self {
        self.op(format!("anima-format/{}", fmt.into()))
    }

    /// 绝对质量：`/quality/{q}`（可带 `!` 强制，传入 `"90!"`）
    pub fn quality(self, quality: impl fmt::Display) -> Self {
        self.op(format!("quality/{quality}"))
    }

    /// 相对质量：`/rquality/{q}`
    pub fn rquality(self, quality: u32) -> Self {
        self.op(format!("rquality/{quality}"))
    }

    /// 最低质量：`/lquality/{q}`
    pub fn lquality(self, quality: u32) -> Self {
        self.op(format!("lquality/{quality}"))
    }

    /// 渐进显示：`/interlace/{0|1}`
    pub fn interlace(self, mode: u8) -> Self {
        self.op(format!("interlace/{mode}"))
    }

    /// 动图截单帧：`/frame/{n}`
    pub fn frame(self, n: u32) -> Self {
        self.op(format!("frame/{n}"))
    }

    /// 动图优化（截取型）：`/cgif/{n}`
    pub fn cgif(self, frame_number: u32) -> Self {
        self.op(format!("cgif/{frame_number}"))
    }

    /// 动图优化（抽帧型）：`/egif/{interval}`
    pub fn egif(self, frame_interval: u32) -> Self {
        self.op(format!("egif/{frame_interval}"))
    }

    /// 高斯模糊：`/blur/{radius}x{sigma}`
    pub fn blur(self, radius: u32, sigma: u32) -> Self {
        self.op(format!("blur/{radius}x{sigma}"))
    }

    /// 亮度：`/bright/{v}`，[-100, 100]
    pub fn bright(self, value: i32) -> Self {
        self.op(format!("bright/{value}"))
    }

    /// 对比度：`/contrast/{v}`，[-100, 100]
    pub fn contrast(self, value: i32) -> Self {
        self.op(format!("contrast/{value}"))
    }

    /// 锐化：`/sharpen/{v}`，[10, 300]
    pub fn sharpen(self, value: u32) -> Self {
        self.op(format!("sharpen/{value}"))
    }

    /// 灰度：`/grayscale/{0|1}`
    pub fn grayscale(self, enable: bool) -> Self {
        self.op(format!("grayscale/{}", if enable { 1 } else { 0 }))
    }

    /// 去除元信息：`/strip`
    pub fn strip(self) -> Self {
        self.op("strip")
    }

    /// 限制处理后大小：`/size-limit/{limit}`，如 `15k!`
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
    /// 官方文档：<https://cloud.tencent.com/document/product/436/121168>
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
    /// 各字段值需为 URL 安全 Base64。官方文档：
    /// <https://cloud.tencent.com/document/product/436/124900>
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

    /// 便捷：压缩为 WebP / HEIF / TPG / AVIF / ASTC（高级压缩需开通）
    pub fn format_webp(self) -> Self {
        self.format("webp")
    }

    /// 便捷：HEIF 压缩
    pub fn format_heif(self) -> Self {
        self.format("heif")
    }

    /// 便捷：TPG 压缩
    pub fn format_tpg(self) -> Self {
        self.format("tpg")
    }

    /// 便捷：AVIF 压缩
    pub fn format_avif(self) -> Self {
        self.format("avif")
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
