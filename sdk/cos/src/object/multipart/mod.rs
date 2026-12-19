//! 分块上传相关请求 / 响应类型
//!
//! 官方文档：
//! - [Initiate Multipart Upload](https://cloud.tencent.com/document/product/436/7746)
//! - [Upload Part](https://cloud.tencent.com/document/product/436/7750)
//! - [Upload Part - Copy](https://cloud.tencent.com/document/product/436/8287)
//! - [Complete Multipart Upload](https://cloud.tencent.com/document/product/436/7742)
//! - [Abort Multipart Upload](https://cloud.tencent.com/document/product/436/7740)
//! - [List Multipart Uploads](https://cloud.tencent.com/document/product/436/7736)
//! - [List Parts](https://cloud.tencent.com/document/product/436/7747)

mod api;
mod types;

pub(crate) use types::combine_completed_part_crcs;
pub use types::*;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AclHeaderOptions, CosResult, RequestParts, helper::cal_crc64};

    #[test]
    fn test_initiate_options_headers() -> CosResult<()> {
        let opt = InitiateMultipartUploadOptions::builder()
            .content_type("video/mp4")
            .cache_control("max-age=86400")
            .storage_class("STANDARD_IA")
            .forbid_overwrite(true)
            .acl(AclHeaderOptions::builder().x_cos_acl("public-read").build())
            .build();
        let parts = RequestParts::from_options(Some(&opt))?;
        assert_eq!(parts.headers.get("content-type").unwrap(), "video/mp4");
        assert_eq!(parts.headers.get("cache-control").unwrap(), "max-age=86400");
        assert_eq!(
            parts.headers.get("x-cos-storage-class").unwrap(),
            "STANDARD_IA"
        );
        assert_eq!(parts.headers.get("x-cos-forbid-overwrite").unwrap(), "true");
        assert_eq!(parts.headers.get("x-cos-acl").unwrap(), "public-read");
        Ok(())
    }

    #[test]
    fn test_initiate_defaults_required_content_type() -> CosResult<()> {
        let opt = InitiateMultipartUploadOptions::default().with_required_content_type();
        let parts = RequestParts::from_options(Some(&opt))?;
        assert_eq!(
            parts.headers.get("content-type").unwrap(),
            "application/octet-stream"
        );

        let opt = InitiateMultipartUploadOptions::builder()
            .content_type("")
            .build()
            .with_required_content_type();
        let parts = RequestParts::from_options(Some(&opt))?;
        assert_eq!(
            parts.headers.get("content-type").unwrap(),
            "application/octet-stream"
        );

        let opt = InitiateMultipartUploadOptions::builder()
            .content_type("video/mp4")
            .build()
            .with_required_content_type();
        let parts = RequestParts::from_options(Some(&opt))?;
        assert_eq!(parts.headers.get("content-type").unwrap(), "video/mp4");
        Ok(())
    }

    #[test]
    fn test_initiate_result_xml() -> CosResult<()> {
        let xml = r#"<InitiateMultipartUploadResult>
            <Bucket>examplebucket-1250000000</Bucket>
            <Key>exampleobject</Key>
            <UploadId>1585130821cbb7df1d11846c073ad648e8f33b087cec2381df437acdc833cf654b9ecc6361</UploadId>
        </InitiateMultipartUploadResult>"#;
        let result: InitiateMultipartUploadResult = quick_xml::de::from_str(xml)?;
        assert_eq!(result.bucket, "examplebucket-1250000000");
        assert_eq!(result.key, "exampleobject");
        assert_eq!(
            result.upload_id,
            "1585130821cbb7df1d11846c073ad648e8f33b087cec2381df437acdc833cf654b9ecc6361"
        );
        assert!(result.sse.is_none());
        Ok(())
    }

    #[test]
    fn test_combine_completed_part_crcs() {
        let data1 = b"hello";
        let data2 = b" world";
        let full = b"hello world";
        let parts = vec![
            CompletedPart::new(1, "\"a\"").with_integrity(cal_crc64(data1), data1.len() as u64),
            CompletedPart::new(2, "\"b\"").with_integrity(cal_crc64(data2), data2.len() as u64),
        ];
        assert_eq!(combine_completed_part_crcs(&parts), Some(cal_crc64(full)));
        // 缺 CRC 时跳过
        assert_eq!(
            combine_completed_part_crcs(&[CompletedPart::new(1, "\"a\"")]),
            None
        );
    }

    #[test]
    fn test_complete_request_xml() -> CosResult<()> {
        let req = CompleteMultipartUploadRequest::builder()
            .parts(vec![
                CompletedPart::new(1, "\"etag1\""),
                CompletedPart::new(2, "\"etag2\""),
            ])
            .build();
        let xml = quick_xml::se::to_string(&req)?;
        assert_eq!(
            xml,
            concat!(
                "<CompleteMultipartUpload>",
                "<Part><PartNumber>1</PartNumber><ETag>\"etag1\"</ETag></Part>",
                "<Part><PartNumber>2</PartNumber><ETag>\"etag2\"</ETag></Part>",
                "</CompleteMultipartUpload>",
            )
        );
        Ok(())
    }

    #[test]
    fn test_complete_result_xml() -> CosResult<()> {
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
        <CompleteMultipartUploadResult>
            <Location>http://examplebucket-1250000000.cos.ap-beijing.myqcloud.com/exampleobject</Location>
            <Bucket>examplebucket-1250000000</Bucket>
            <Key>exampleobject</Key>
            <ETag>&quot;aa259a62513358f69e98e72e59856d88-3&quot;</ETag>
        </CompleteMultipartUploadResult>"#;
        let result: CompleteMultipartUploadResult = quick_xml::de::from_str(xml)?;
        assert_eq!(
            result.location,
            "http://examplebucket-1250000000.cos.ap-beijing.myqcloud.com/exampleobject"
        );
        assert_eq!(result.bucket, "examplebucket-1250000000");
        assert_eq!(result.key, "exampleobject");
        assert_eq!(result.etag, "\"aa259a62513358f69e98e72e59856d88-3\"");
        Ok(())
    }

    #[test]
    fn test_copy_part_result_xml() -> CosResult<()> {
        let xml = r#"<CopyPartResult>
            <ETag>"ba82b57cfdfda8bd17ad4e5879ebb4fe"</ETag>
            <LastModified>2017-09-04T04:45:45</LastModified>
        </CopyPartResult>"#;
        let result: CopyPartResult = quick_xml::de::from_str(xml)?;
        assert_eq!(result.etag, "\"ba82b57cfdfda8bd17ad4e5879ebb4fe\"");
        assert_eq!(result.last_modified, "2017-09-04T04:45:45");
        Ok(())
    }

    #[test]
    fn test_list_multipart_uploads_result_xml() -> CosResult<()> {
        let xml = r#"<ListMultipartUploadsResult>
            <Bucket>examplebucket-1250000000</Bucket>
            <KeyMarker/>
            <UploadIdMarker/>
            <MaxUploads>1000</MaxUploads>
            <Prefix/>
            <Delimiter>/</Delimiter>
            <IsTruncated>false</IsTruncated>
            <Upload>
                <Key>exampleobject</Key>
                <UploadId>upload-id-1</UploadId>
                <Initiator>
                   <ID>qcs::cam::uin/100000000001:uin/100000000001</ID>
                   <DisplayName>100000000001</DisplayName>
                </Initiator>
                <Owner>
                   <ID>qcs::cam::uin/100000000001:uin/100000000001</ID>
                   <DisplayName>100000000001</DisplayName>
                </Owner>
                <StorageClass>STANDARD</StorageClass>
                <Initiated>2023-10-13T04:25:26.000Z</Initiated>
            </Upload>
        </ListMultipartUploadsResult>"#;
        let result: ListMultipartUploadsResult = quick_xml::de::from_str(xml)?;
        assert_eq!(result.bucket, "examplebucket-1250000000");
        assert!(!result.is_truncated);
        assert_eq!(result.max_uploads, 1000);
        assert_eq!(result.uploads.len(), 1);
        assert_eq!(result.uploads[0].key, "exampleobject");
        assert_eq!(result.uploads[0].upload_id, "upload-id-1");
        assert_eq!(result.uploads[0].storage_class, "STANDARD");
        assert_eq!(result.delimiter.as_deref(), Some("/"));
        Ok(())
    }

    #[test]
    fn test_list_multipart_uploads_decodes_url_encoding() -> CosResult<()> {
        let xml = r#"<ListMultipartUploadsResult>
            <Bucket>examplebucket-1250000000</Bucket>
            <EncodingType>url</EncodingType>
            <KeyMarker>k%201</KeyMarker>
            <UploadIdMarker>uid</UploadIdMarker>
            <NextKeyMarker>%E8%85%BE%E8%AE%AF%E4%BA%91.jpg</NextKeyMarker>
            <MaxUploads>1000</MaxUploads>
            <Prefix>dir%2F</Prefix>
            <Delimiter>%2F</Delimiter>
            <IsTruncated>true</IsTruncated>
            <Upload>
                <Key>dir%2Ffile.txt</Key>
                <UploadId>upload-id-1</UploadId>
                <StorageClass>STANDARD</StorageClass>
                <Initiated>2023-10-13T04:25:26.000Z</Initiated>
            </Upload>
            <CommonPrefixes><Prefix>dir%2Fsub%2F</Prefix></CommonPrefixes>
        </ListMultipartUploadsResult>"#;
        let mut result: ListMultipartUploadsResult = quick_xml::de::from_str(xml)?;
        result.decode_url_encoding()?;
        assert_eq!(result.key_marker, "k 1");
        assert_eq!(result.upload_id_marker, "uid");
        assert_eq!(result.next_key_marker.as_deref(), Some("腾讯云.jpg"));
        assert_eq!(result.prefix, "dir/");
        assert_eq!(result.delimiter.as_deref(), Some("/"));
        assert_eq!(result.uploads[0].key, "dir/file.txt");
        assert_eq!(result.common_prefixes[0].prefix, "dir/sub/");
        Ok(())
    }

    #[test]
    fn test_list_parts_result_xml() -> CosResult<()> {
        let xml = r#"<ListPartsResult>
            <Bucket>examplebucket-1250000000</Bucket>
            <Key>exampleobject</Key>
            <UploadId>upload-id-1</UploadId>
            <Owner>
                <ID>1250000000</ID>
                <DisplayName>1250000000</DisplayName>
            </Owner>
            <PartNumberMarker>0</PartNumberMarker>
            <Initiator>
                <ID>qcs::cam::uin/100000000001:uin/100000000011</ID>
                <DisplayName>100000000011</DisplayName>
            </Initiator>
            <Part>
                <PartNumber>1</PartNumber>
                <LastModified>2020-03-25T10:07:14.000Z</LastModified>
                <ETag>"39270a968a357d24207e9911162507eb"</ETag>
                <Size>1048576</Size>
            </Part>
            <Part>
                <PartNumber>2</PartNumber>
                <LastModified>2020-03-25T10:07:13.000Z</LastModified>
                <ETag>"d899fbd1e06109ea2e4550f5751c88d6"</ETag>
                <Size>1048576</Size>
            </Part>
            <StorageClass>Standard</StorageClass>
            <MaxParts>1000</MaxParts>
            <IsTruncated>false</IsTruncated>
        </ListPartsResult>"#;
        let result: ListPartsResult = quick_xml::de::from_str(xml)?;
        assert_eq!(result.key, "exampleobject");
        assert_eq!(result.parts.len(), 2);
        assert_eq!(result.parts[0].part_number, 1);
        assert_eq!(result.parts[0].size, 1048576);
        assert_eq!(result.parts[0].etag, "\"39270a968a357d24207e9911162507eb\"");
        assert!(!result.is_truncated);
        Ok(())
    }

    #[test]
    fn test_list_parts_decodes_url_encoding() -> CosResult<()> {
        let xml = r#"<ListPartsResult>
            <Bucket>examplebucket-1250000000</Bucket>
            <EncodingType>url</EncodingType>
            <Key>%E8%85%BE%E8%AE%AF%E4%BA%91.jpg</Key>
            <UploadId>upload-id-1</UploadId>
            <PartNumberMarker>0</PartNumberMarker>
            <MaxParts>1000</MaxParts>
            <IsTruncated>false</IsTruncated>
        </ListPartsResult>"#;
        let mut result: ListPartsResult = quick_xml::de::from_str(xml)?;
        result.decode_url_encoding()?;
        assert_eq!(result.key, "腾讯云.jpg");
        assert_eq!(result.upload_id, "upload-id-1");
        Ok(())
    }

    #[test]
    fn test_upload_part_options() -> CosResult<()> {
        let opt = UploadPartOptions::builder()
            .content_md5("OScKloo1fSQgfpkRFiUH6w==")
            .traffic_limit(819200)
            .psize_max(5 * 1024 * 1024)
            .build();
        let parts = RequestParts::from_options(Some(&opt))?;
        assert_eq!(
            parts.headers.get("content-md5").unwrap(),
            "OScKloo1fSQgfpkRFiUH6w=="
        );
        assert_eq!(parts.headers.get("x-cos-traffic-limit").unwrap(), "819200");
        assert_eq!(parts.headers.get("x-cos-psize-max").unwrap(), "5242880");
        Ok(())
    }

    #[test]
    fn test_list_multipart_uploads_options_query() -> CosResult<()> {
        let opt = ListMultipartUploadsOptions::builder()
            .prefix("example/")
            .delimiter("/")
            .max_uploads(10)
            .key_marker("a")
            .upload_id_marker("u1")
            .build();
        let parts = RequestParts::from_options(Some(&opt))?;
        assert_eq!(
            parts.query.get("prefix").map(String::as_str),
            Some("example/")
        );
        assert_eq!(parts.query.get("delimiter").map(String::as_str), Some("/"));
        assert_eq!(
            parts.query.get("max-uploads").map(String::as_str),
            Some("10")
        );
        assert_eq!(parts.query.get("key-marker").map(String::as_str), Some("a"));
        assert_eq!(
            parts.query.get("upload-id-marker").map(String::as_str),
            Some("u1")
        );
        Ok(())
    }
}
