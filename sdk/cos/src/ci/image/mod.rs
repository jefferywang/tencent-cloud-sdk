//! 图片处理（基础处理 / 持久化 / 样式 / 水印 / 压缩 / 异步任务）
//!
//! 官方文档索引：
//! - 机制：COS <https://cloud.tencent.com/document/product/436/115609>
//! - 样式：COS <https://cloud.tencent.com/document/product/436/119416> · CI <https://cloud.tencent.com/document/product/460/30118>
//! - 基础处理：COS <https://cloud.tencent.com/document/product/436/113295> · CI <https://cloud.tencent.com/document/product/460/36540>
//! - 快速缩略：COS <https://cloud.tencent.com/document/product/436/113312> · CI <https://cloud.tencent.com/document/product/460/6929>
//! - 图片信息：COS <https://cloud.tencent.com/document/product/436/113308> · CI <https://cloud.tencent.com/document/product/460/6927>
//! - 原图保护：CI <https://cloud.tencent.com/document/product/460/30121>
//! - 获取原图：COS <https://cloud.tencent.com/document/product/436/119346> · CI <https://cloud.tencent.com/document/product/460/90744>
//! - 合成动图：COS <https://cloud.tencent.com/document/product/436/121168> · CI <https://cloud.tencent.com/document/product/460/94310>
//! - AIGC 打标 / 查询：COS <https://cloud.tencent.com/document/product/436/124900> · CI <https://cloud.tencent.com/document/product/460/122024> / <https://cloud.tencent.com/document/product/460/122025>
//! - WebP / HEIF / TPG / AVIF / SVG 压缩：CI <https://cloud.tencent.com/document/product/460/60524> / <https://cloud.tencent.com/document/product/460/60525> / <https://cloud.tencent.com/document/product/460/60526> / <https://cloud.tencent.com/document/product/460/60527> / <https://cloud.tencent.com/document/product/460/78141>
//! - HDR：CI <https://cloud.tencent.com/document/product/460/118210>
//! - 水印：COS <https://cloud.tencent.com/document/product/436/119424> · CI <https://cloud.tencent.com/document/product/460/6930>
//! - 极智压缩：COS <https://cloud.tencent.com/document/product/436/113320> · CI <https://cloud.tencent.com/document/product/460/95042>
//! - 管道：CI <https://cloud.tencent.com/document/product/460/15293>
//! - 异步处理：COS <https://cloud.tencent.com/document/product/436/115291> · CI <https://cloud.tencent.com/document/product/460/95749>
//! - 异常图片检测：COS <https://cloud.tencent.com/document/product/436/115602> · CI <https://cloud.tencent.com/document/product/460/75997>

mod api;
mod hotlink;
mod inspect;
mod mogr2;
mod origin_protect;
mod pic_ops;
mod pic_process;
mod slim;
mod style;
mod view2;
mod watermark;

pub use hotlink::*;
pub use inspect::*;
pub use mogr2::*;
pub use origin_protect::*;
pub use pic_ops::*;
pub use pic_process::*;
pub use slim::*;
pub use style::*;
pub use view2::*;
pub use watermark::*;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::url_safe_base64;
    use anyhow::Result;

    #[test]
    fn test_image_mogr2_build() {
        let rule = ImageMogr2::new()
            .thumbnail("!50p")
            .format("jpg")
            .quality(80)
            .strip()
            .build();
        assert_eq!(
            rule,
            "imageMogr2/thumbnail/!50p/format/jpg/quality/80/strip"
        );

        let piped = ImageMogr2::new()
            .thumbnail("100x")
            .pipe(ImageMogr2::new().rotate(90).build());
        assert_eq!(piped, "imageMogr2/thumbnail/100x|imageMogr2/rotate/90");
        assert_eq!(ImageMogr2::style("thumb"), "style/thumb");
        assert_eq!(
            ImageMogr2::new().density(300).build(),
            "imageMogr2/density/300"
        );
        assert_eq!(
            ImageMogr2::new().format_svgc().build(),
            "imageMogr2/format/svgc"
        );
        assert_eq!(
            ImageMogr2::new().thumbnail("!50p").hdr(true).build(),
            "imageMogr2/thumbnail/!50p/hdr/1"
        );
    }

    #[test]
    fn test_image_mogr2_animate_aigc_format() {
        let rule = ImageMogr2::new()
            .animate(500, &["a", "b"])
            .format_webp()
            .build();
        assert_eq!(
            rule,
            "imageMogr2/animate/duration/500/images/a/b/format/webp"
        );

        let aigc = ImageMogr2::new()
            .aigc_metadata(
                url_safe_base64("1"),
                url_safe_base64("prod"),
                url_safe_base64("id"),
            )
            .build();
        assert!(aigc.starts_with("imageMogr2/AIGCMetadata/Label/"));
    }

    #[test]
    fn test_image_aigc_metadata_json() -> Result<()> {
        let json = r#"{"AIGC":{"Label":"1","ContentProducer":"000123","ProduceID":"id1"}}"#;
        let r: DescribeImageAigcMetadataResult = serde_json::from_str(json)?;
        assert_eq!(r.aigc.as_ref().unwrap().label, "1");
        let empty: DescribeImageAigcMetadataResult = serde_json::from_str("{}")?;
        assert!(empty.aigc.is_none());
        Ok(())
    }

    #[test]
    fn test_image_view2_build() {
        let rule = ImageView2::mode(1)
            .width(400)
            .height(600)
            .quality(85)
            .build();
        assert_eq!(rule, "imageView2/1/w/400/h/600/q/85");
    }

    #[test]
    fn test_watermark_builders() {
        let img = ImageWatermark::from_image_url("https://example.com/wm.png")
            .gravity("southeast")
            .dx(10)
            .dy(10)
            .dissolve(50)
            .build();
        assert!(img.starts_with("watermark/1/image/"));
        assert!(img.contains("/gravity/southeast/dx/10/dy/10/dissolve/50"));

        let text = TextWatermark::new("hello")
            .fontsize(20)
            .fill("#FF0000")
            .build();
        assert!(text.starts_with("watermark/2/text/"));
        assert!(text.contains("/fontsize/20/fill/"));

        let blind = BlindWatermark::add(3).text("secret").version("3.0").build();
        assert!(blind.starts_with("watermark/3/type/3/text/"));

        let extract = ExtractBlindWatermark::new(3).version("3.0").build();
        assert_eq!(extract, "watermark/4/type/3/version/3.0");

        assert_eq!(
            pipe_rules([
                ImageMogr2::new().rotate(90).build(),
                image_slim_rule().to_string(),
            ]),
            "imageMogr2/rotate/90|imageSlim"
        );
    }

    #[test]
    fn test_pic_operations_json() -> Result<()> {
        let ops = PicOperations::builder()
            .is_pic_info(1)
            .rules(vec![
                PicOperationRule::builder()
                    .bucket("examplebucket-1250000000")
                    .fileid("test.png")
                    .rule(ImageMogr2::new().format("png").build())
                    .build(),
            ])
            .build();
        let json = ops.to_json()?;
        assert!(json.contains("\"is_pic_info\":1"));
        assert!(json.contains("imageMogr2/format/png"));
        assert!(json.contains("test.png"));
        Ok(())
    }

    #[test]
    fn test_image_process_result_xml() -> Result<()> {
        let xml = r#"
        <UploadResult>
          <OriginalInfo>
            <Key>filename.jpg</Key>
            <Location>bucket.cos.ap-chengdu.myqcloud.com/filename.jpg</Location>
            <ETag>"abc"</ETag>
            <ImageInfo>
              <Format>JPEG</Format>
              <Width>640</Width>
              <Height>427</Height>
            </ImageInfo>
          </OriginalInfo>
          <ProcessResults>
            <Object>
              <Key>test.png</Key>
              <Format>png</Format>
              <Width>640</Width>
              <Height>427</Height>
              <Size>463092</Size>
            </Object>
          </ProcessResults>
        </UploadResult>
        "#;
        let resp: ImageProcessUploadResult = quick_xml::de::from_str(xml)?;
        assert_eq!(
            resp.original_info.as_ref().unwrap().key.as_deref(),
            Some("filename.jpg")
        );
        assert_eq!(
            resp.process_results.as_ref().unwrap().objects[0]
                .key
                .as_deref(),
            Some("test.png")
        );
        Ok(())
    }

    #[test]
    fn test_image_info_json() -> Result<()> {
        let json = r#"{"format":"jpeg","width":"960","height":"540","size":"158421"}"#;
        let info: ImageInfoResult = serde_json::from_str(json)?;
        assert_eq!(info.format.as_deref(), Some("jpeg"));
        assert_eq!(info.width.as_deref(), Some("960"));
        Ok(())
    }

    #[test]
    fn test_style_request_xml() -> Result<()> {
        let req = AddImageStyleRequest::builder()
            .style_name("style_name")
            .style_body("imageMogr2/thumbnail/!50p")
            .build();
        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.contains("<StyleName>style_name</StyleName>"));
        assert!(xml.contains("<StyleBody>imageMogr2/thumbnail/!50p</StyleBody>"));
        Ok(())
    }

    #[test]
    fn test_image_slim_request_xml() -> Result<()> {
        let req = PutImageSlimRequest::builder()
            .slim_mode("Auto,API")
            .suffixs(ImageSlimSuffixs::from_suffixes(["jpg", "png"]))
            .build();
        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.contains("<SlimMode>Auto,API</SlimMode>"));
        assert!(xml.contains("<Suffix>jpg</Suffix>"));
        Ok(())
    }

    #[test]
    fn test_guetzli_status_parse() -> Result<()> {
        use crate::FromHttpResponse;
        let resp = DescribeGuetzliResult::from_http(
            200,
            &http::HeaderMap::new(),
            bytes::Bytes::from_static(b"<GuetzliStatus>on</GuetzliStatus>"),
        )?;
        assert_eq!(resp.status, "on");
        Ok(())
    }

    #[test]
    fn test_image_inspect_sync_json() -> Result<()> {
        let json = r#"{"picSize":158421,"picType":"jpeg","suspicious":false}"#;
        let r: ImageInspectResult = serde_json::from_str(json)?;
        assert_eq!(r.pic_type.as_deref(), Some("jpeg"));
        Ok(())
    }

    #[test]
    fn test_pic_process_template_xml() -> Result<()> {
        let req = CreatePicProcessTemplateRequest::new("tpl", "imageMogr2/rotate/90");
        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.contains("<Tag>PicProcess</Tag>"));
        assert!(xml.contains("<Name>tpl</Name>"));
        assert!(xml.contains("<ProcessRule>imageMogr2/rotate/90</ProcessRule>"));
        Ok(())
    }

    #[test]
    fn test_pic_process_job_xml() -> Result<()> {
        use crate::ci::CiMediaOutput;
        let req = CreatePicProcessJobRequest {
            tag: "PicProcess".into(),
            input: PicProcessJobInput {
                object: "input/deer.jpg".into(),
            },
            operation: PicProcessJobOperation::builder()
                .pic_process(PicProcessParams {
                    is_pic_info: Some("true".into()),
                    process_rule: "imageMogr2/rotate/90".into(),
                })
                .output(
                    CiMediaOutput::builder()
                        .region("ap-chongqing")
                        .bucket("test-123456789")
                        .object("output/out.jpg")
                        .build(),
                )
                .build(),
            ..Default::default()
        };
        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.contains("<Tag>PicProcess</Tag>"));
        assert!(xml.contains("<Object>input/deer.jpg</Object>"));
        assert!(xml.contains("<ProcessRule>imageMogr2/rotate/90</ProcessRule>"));
        Ok(())
    }

    #[test]
    fn test_image_inspect_job_xml() -> Result<()> {
        let req = CreateImageInspectJobRequest::for_object("input/test.png");
        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.contains("<Tag>ImageInspect</Tag>"));
        assert!(xml.contains("<Object>input/test.png</Object>"));
        Ok(())
    }

    #[test]
    fn test_url_safe_base64() {
        assert_eq!(url_safe_base64("hello"), "aGVsbG8");
    }
}
