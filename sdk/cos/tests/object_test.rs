use anyhow::Result;
use futures_util::StreamExt;
use tencent_cloud_cos::{
    AclHeaderOptions, is_not_found_error,
    object::{
        ACL_GROUP_ALL_USERS, AccessControlList, AccessControlPolicy, CasJobParameters,
        CompleteMultipartUploadOptions, CompleteMultipartUploadRequest, CompletedPart,
        DeleteMultipleObjectsRequest, DeleteObjectIdentifier, Grant, Grantee,
        InitiateMultipartUploadOptions, ListMultipartUploadsOptions, ListPartsOptions,
        ObjectCopyOptions, ObjectGetOptions, ObjectPutAclOptions, ObjectPutOptions,
        PostObjectOptions, RestoreObjectRequest, ReturnBodyOutcome, SelectCsvInput,
        SelectCsvOutput, SelectInputSerialization, SelectJsonInput, SelectJsonOutput,
        SelectObjectContentEvent, SelectObjectContentRequest, SelectOutputSerialization,
        SelectParquetInput, SelectRequestProgress, Tag, Tagging, UploadPartCopyOptions,
        encode_return_body,
    },
};

mod common;

/// 下载不存在的对象
#[tokio::test]
async fn download_not_exist_object() -> Result<()> {
    common::init_tracing();
    let client = common::get_client()?;

    // 下载不存在的文件
    let ret = client.object().get("/example/a.jpg", None).await;
    assert!(ret.is_err());
    assert!(is_not_found_error(&ret.unwrap_err()));

    Ok(())
}

/// 下载存在的对象
#[tokio::test]
async fn download_exist_object() -> Result<()> {
    common::init_tracing();
    let client = common::get_client()?;

    let ret = client.object().get("/example/ferris.png", None).await?;
    assert_eq!(ret.status().as_u16(), 200);
    assert_eq!(ret.headers().get("Content-Type").unwrap(), "image/png");
    assert_eq!(
        ret.headers().get("etag").unwrap(),
        "\"27c78f2138ba81a4f359eeb2e2387bee\""
    );

    Ok(())
}

/// 测试 Range 下载
#[tokio::test]
async fn download_range_object() -> Result<()> {
    common::init_tracing();
    let client = common::get_client()?;

    let opt = ObjectGetOptions::builder()
        .range(tencent_cloud_cos::format_range(11, Some(21)))
        .build();
    let ret = client
        .object()
        .get("/example/range_test.txt", Some(opt))
        .await?;
    assert_eq!(ret.status().as_u16(), 206);
    assert_eq!(ret.text().await?, "0123456789\n");

    Ok(())
}

/// 测试结束后自动删除临时文件的清理守卫。
///
/// 用 `Drop` 而非在断言后手动删除：即便断言 panic，文件也会被清理，不留残余。
struct TmpFile(std::path::PathBuf);

impl Drop for TmpFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// 测试下载到文件
#[tokio::test]
async fn download_to_file() -> Result<()> {
    common::init_tracing();
    let client = common::get_client()?;

    // 下载到系统临时目录，文件名带进程号避免并行冲突；guard 在作用域结束时删除文件。
    let path = std::env::temp_dir().join(format!("cos_download_{}.png", std::process::id()));
    let _guard = TmpFile(path.clone());
    let path_str = path.to_str().expect("临时路径应为合法 UTF-8");

    let ret = client
        .object()
        .get_to_file("/example/ferris.png", path_str, None)
        .await?;
    assert_eq!(ret.status_code, 200);
    assert!(ret.headers.etag.is_some());

    // 验证文件确实写入磁盘且非空
    let meta = std::fs::metadata(&path)?;
    assert!(meta.len() > 0, "下载的文件不应为空");

    Ok(())
}

/// 测试 Head 对象
#[tokio::test]
async fn head_object() -> Result<()> {
    common::init_tracing();
    let client = common::get_client()?;

    let file = "example/ferris.png";

    let ret = client.object().head(file, None).await?;
    assert_eq!(
        ret.headers.etag,
        Some("\"27c78f2138ba81a4f359eeb2e2387bee\"".to_string())
    );
    assert_eq!(ret.headers.crc64, Some(11759958861311569799));

    Ok(())
}

/// 测试对象是否存在
#[tokio::test]
async fn object_exists() -> Result<()> {
    common::init_tracing();
    let client = common::get_client()?;

    let ret = client.object().is_exist("example/ferris.png", None).await?;
    assert!(ret);

    let ret = client
        .object()
        .is_exist("example/not_exist.png", None)
        .await?;
    assert!(!ret);

    Ok(())
}

#[tokio::test]
async fn post_object() -> Result<()> {
    common::init_tracing();
    let client = common::get_client()?;

    let resp = client
        .object()
        .post(
            "example/example.txt",
            b"hello world".to_vec(),
            "example.txt",
            None,
        )
        .await?;
    assert_eq!(
        resp.headers.etag,
        Some("\"5eb63bbbe01eeed093cb22bb8f5acdc3\"".to_string())
    );
    assert_eq!(resp.headers.crc64, Some(5981764153023615706));

    Ok(())
}

fn assert_select_alice_only(payload: &str) {
    assert!(
        payload.contains("Alice"),
        "payload should contain Alice, got: {payload:?}"
    );
    assert!(
        !payload.contains("Bob"),
        "payload should not contain Bob, got: {payload:?}"
    );
}

/// 上传 CSV 对象并用 COS Select 检索内容。
#[tokio::test]
async fn select_csv_object() -> Result<()> {
    common::init_tracing();
    let client = common::get_client()?;

    let key = format!("example/select_{}.csv", std::process::id());
    client
        .object()
        .put_file(&key, common::fixture("example.csv"), None)
        .await?;

    let resp = client
        .object()
        .select(
            &key,
            SelectObjectContentRequest::builder()
                .expression("SELECT s.name, s.age FROM COSObject s WHERE cast(s.age as int) > 26")
                .input_serialization(
                    SelectInputSerialization::builder()
                        .compression_type("NONE")
                        .csv(
                            SelectCsvInput::builder()
                                .file_header_info("USE")
                                .record_delimiter("\n")
                                .field_delimiter(",")
                                .build(),
                        )
                        .build(),
                )
                .output_serialization(
                    SelectOutputSerialization::builder()
                        .csv(
                            SelectCsvOutput::builder()
                                .quote_fields("ASNEEDED")
                                .record_delimiter("\n")
                                .field_delimiter(",")
                                .build(),
                        )
                        .build(),
                )
                .build(),
        )
        .await?;

    assert_eq!(resp.status_code, 200);
    let payload = String::from_utf8(resp.data.payload.to_vec())?;
    assert_select_alice_only(&payload);
    assert!(resp.data.stats.is_some());

    client.object().delete(&key, None).await?;
    Ok(())
}

/// 流式 Select：增量消费 Records / End。
#[tokio::test]
async fn select_csv_object_stream() -> Result<()> {
    common::init_tracing();
    let client = common::get_client()?;

    let key = format!("example/select_stream_{}.csv", std::process::id());
    client
        .object()
        .put_file(&key, common::fixture("example.csv"), None)
        .await?;

    let resp = client
        .object()
        .select_stream(
            &key,
            SelectObjectContentRequest::builder()
                .expression("SELECT s.name, s.age FROM COSObject s WHERE cast(s.age as int) > 26")
                .input_serialization(
                    SelectInputSerialization::builder()
                        .compression_type("NONE")
                        .csv(
                            SelectCsvInput::builder()
                                .file_header_info("USE")
                                .record_delimiter("\n")
                                .field_delimiter(",")
                                .build(),
                        )
                        .build(),
                )
                .output_serialization(
                    SelectOutputSerialization::builder()
                        .csv(
                            SelectCsvOutput::builder()
                                .quote_fields("ASNEEDED")
                                .record_delimiter("\n")
                                .field_delimiter(",")
                                .build(),
                        )
                        .build(),
                )
                .request_progress(SelectRequestProgress::builder().enabled(true).build())
                .build(),
        )
        .await?;

    assert_eq!(resp.status_code, 200);

    let mut payload = Vec::new();
    let mut saw_end = false;
    let mut stream = resp.data;
    while let Some(ev) = stream.next().await {
        match ev? {
            SelectObjectContentEvent::Records(chunk) => payload.extend_from_slice(&chunk),
            SelectObjectContentEvent::Progress(_) => {}
            SelectObjectContentEvent::Stats(_) => {}
            SelectObjectContentEvent::End => {
                saw_end = true;
                break;
            }
        }
    }

    assert!(saw_end);
    let payload = String::from_utf8(payload)?;
    assert_select_alice_only(&payload);

    client.object().delete(&key, None).await?;
    Ok(())
}

/// JSON DOCUMENT（单个 JSON 对象）Select 检索。
#[tokio::test]
async fn select_json_document_object() -> Result<()> {
    common::init_tracing();
    let client = common::get_client()?;

    let key = format!("example/select_{}.json", std::process::id());
    client
        .object()
        .put_file(&key, common::fixture("example.json"), None)
        .await?;

    let resp = client
        .object()
        .select(
            &key,
            SelectObjectContentRequest::builder()
                .expression("SELECT s.name, s.age FROM COSObject s WHERE s.city = 'Seattle'")
                .input_serialization(
                    SelectInputSerialization::builder()
                        .compression_type("NONE")
                        .json(SelectJsonInput::builder().r#type("DOCUMENT").build())
                        .build(),
                )
                .output_serialization(
                    SelectOutputSerialization::builder()
                        .json(SelectJsonOutput::builder().record_delimiter("\n").build())
                        .build(),
                )
                .build(),
        )
        .await?;

    assert_eq!(resp.status_code, 200);
    let payload = String::from_utf8(resp.data.payload.to_vec())?;
    assert!(
        payload.contains("Alice"),
        "payload should contain Alice, got: {payload:?}"
    );
    assert!(
        payload.contains("30"),
        "payload should contain age 30, got: {payload:?}"
    );
    assert!(resp.data.stats.is_some());

    client.object().delete(&key, None).await?;
    Ok(())
}

/// JSON LINES（每行一个 JSON 对象）Select 检索。
#[tokio::test]
async fn select_json_lines_object() -> Result<()> {
    common::init_tracing();
    let client = common::get_client()?;

    let key = format!("example/select_{}.jsonl", std::process::id());
    client
        .object()
        .put_file(&key, common::fixture("example.jsonl"), None)
        .await?;

    let resp = client
        .object()
        .select(
            &key,
            SelectObjectContentRequest::builder()
                .expression("SELECT s.name, s.age FROM COSObject s WHERE cast(s.age as int) > 26")
                .input_serialization(
                    SelectInputSerialization::builder()
                        .compression_type("NONE")
                        .json(SelectJsonInput::builder().r#type("LINES").build())
                        .build(),
                )
                .output_serialization(
                    SelectOutputSerialization::builder()
                        .json(SelectJsonOutput::builder().record_delimiter("\n").build())
                        .build(),
                )
                .build(),
        )
        .await?;

    assert_eq!(resp.status_code, 200);
    let payload = String::from_utf8(resp.data.payload.to_vec())?;
    assert_select_alice_only(&payload);
    assert!(resp.data.stats.is_some());

    client.object().delete(&key, None).await?;
    Ok(())
}

/// Parquet 对象 Select 检索，结果输出为 JSON。
#[tokio::test]
async fn select_parquet_object() -> Result<()> {
    common::init_tracing();
    let client = common::get_client()?;

    let key = format!("example/select_{}.parquet", std::process::id());
    client
        .object()
        .put_file(&key, common::fixture("example.parquet"), None)
        .await?;

    let resp = client
        .object()
        .select(
            &key,
            SelectObjectContentRequest::builder()
                .expression("SELECT s.name, s.age FROM COSObject s WHERE cast(s.age as int) > 26")
                .input_serialization(
                    SelectInputSerialization::builder()
                        .compression_type("NONE")
                        .parquet(SelectParquetInput::builder().build())
                        .build(),
                )
                .output_serialization(
                    SelectOutputSerialization::builder()
                        .json(SelectJsonOutput::builder().record_delimiter("\n").build())
                        .build(),
                )
                .build(),
        )
        .await?;

    assert_eq!(resp.status_code, 200);
    let payload = String::from_utf8(resp.data.payload.to_vec())?;
    assert_select_alice_only(&payload);
    assert!(resp.data.stats.is_some());

    client.object().delete(&key, None).await?;
    Ok(())
}

/// 上传归档对象并发起 restore，成功应返回 202。
#[tokio::test]
async fn restore_archive_object() -> Result<()> {
    common::init_tracing();
    let client = common::get_client()?;

    let key = format!("example/restore_archive_{}.txt", std::process::id());
    client
        .object()
        .put(
            &key,
            b"restore-archive-test".as_slice(),
            Some(ObjectPutOptions::builder().storage_class("ARCHIVE").build()),
        )
        .await?;

    let resp = client
        .object()
        .restore(
            &key,
            RestoreObjectRequest::builder()
                .days(1)
                .cas_job_parameters(CasJobParameters::builder().tier("Expedited").build())
                .build(),
            None,
        )
        .await?;
    assert_eq!(resp.status_code, 202);

    // 恢复任务已受理后，HEAD 应带上 restore 相关头部
    let head = client.object().head(&key, None).await?;
    assert!(
        head.data.restore.is_some() || head.data.restore_status.is_some(),
        "restore 后应返回 x-cos-restore 或 x-cos-restore-status"
    );

    // 清理：归档对象也可直接删除
    client.object().delete(&key, None).await?;

    Ok(())
}

#[tokio::test]
async fn delete_multiple_objects() -> Result<()> {
    common::init_tracing();
    let client = common::get_client()?;

    let keys = [
        "example/delete_multi_1.txt",
        "example/delete_multi_2.txt",
        "example/delete_multi_3.txt",
    ];
    for key in keys {
        client
            .object()
            .put(key, b"delete-multiple-test".as_slice(), None)
            .await?;
    }

    let resp = client
        .object()
        .delete_multiple(
            DeleteMultipleObjectsRequest::builder()
                .objects(
                    keys.iter()
                        .map(|k| DeleteObjectIdentifier::from(*k))
                        .collect(),
                )
                .build(),
        )
        .await?;
    assert_eq!(resp.status_code, 200);
    assert!(resp.data.errors.is_empty());
    assert_eq!(resp.data.deleted.len(), 3);

    for key in keys {
        assert!(!client.object().is_exist(key, None).await?);
    }

    Ok(())
}

#[tokio::test]
async fn copy_object() -> Result<()> {
    common::init_tracing();
    let client = common::get_client()?;

    let source = client
        .object()
        .get_object_url("example/ferris.png")
        .await?
        .to_string();
    let source = source.strip_prefix("https://").unwrap();

    // 简单复制
    let ret = client
        .object()
        .copy("example/ferris1.png", source, None)
        .await?;
    assert_eq!(
        ret.data.etag,
        "\"27c78f2138ba81a4f359eeb2e2387bee\"".to_string()
    );
    assert_eq!(ret.data.crc64, 11759958861311569799);

    // 复制并修改元数据 + 存储类型
    let ret = client
        .object()
        .copy(
            "/example/ferris2.png",
            source,
            Some(
                ObjectCopyOptions::builder()
                    .metadata_directive("Replaced")
                    .content_type("image/png")
                    .storage_class("STANDARD_IA")
                    .build(),
            ),
        )
        .await?;
    assert_eq!(
        ret.data.etag,
        "\"27c78f2138ba81a4f359eeb2e2387bee\"".to_string()
    );
    assert_eq!(ret.data.crc64, 11759958861311569799);

    Ok(())
}

/// 分块上传完整流程：Initiate → Upload Part → List Parts → Complete
#[tokio::test]
async fn multipart_upload() -> Result<()> {
    common::init_tracing();
    let client = common::get_client()?;
    let key = "example/multipart_upload.txt";

    let init = client
        .object()
        .initiate_multipart_upload(
            key,
            Some(
                InitiateMultipartUploadOptions::builder()
                    .content_type("text/plain")
                    .build(),
            ),
        )
        .await?;
    assert_eq!(init.status_code, 200);
    assert!(!init.data.upload_id.is_empty());
    let upload_id = init.data.upload_id.clone();

    // 非最后一块最小 1MB；最后一块可更小
    let mut part1 = vec![b'a'; 1024 * 1024];
    part1.extend_from_slice(b"\npart1-end\n");
    let part2 = b"hello multipart part 2\n";
    let r1 = client
        .object()
        .upload_part(key, &upload_id, 1, part1.clone(), None)
        .await?;
    let r2 = client
        .object()
        .upload_part(key, &upload_id, 2, part2.to_vec(), None)
        .await?;
    let etag1 = r1.headers.etag.clone().expect("part1 etag");
    let etag2 = r2.headers.etag.clone().expect("part2 etag");

    let listed = client
        .object()
        .list_parts(
            key,
            &upload_id,
            Some(ListPartsOptions::builder().max_parts(10).build()),
        )
        .await?;
    assert_eq!(listed.data.parts.len(), 2);
    assert_eq!(listed.data.parts[0].part_number, 1);
    assert_eq!(listed.data.parts[0].size, part1.len() as u64);
    assert_eq!(listed.data.parts[1].part_number, 2);

    let uploads = client
        .object()
        .list_multipart_uploads(Some(
            ListMultipartUploadsOptions::builder()
                .prefix("example/multipart_upload")
                .build(),
        ))
        .await?;
    assert!(
        uploads
            .data
            .uploads
            .iter()
            .any(|u| u.upload_id == upload_id)
    );

    let complete = client
        .object()
        .complete_multipart_upload(
            key,
            &upload_id,
            CompleteMultipartUploadRequest::builder()
                .parts(vec![
                    CompletedPart::new(1, etag1),
                    CompletedPart::new(2, etag2),
                ])
                .build(),
            None,
        )
        .await?;
    assert_eq!(complete.status_code, 200);
    assert!(!complete.data.etag.is_empty());
    assert_eq!(complete.data.key, key.trim_start_matches('/'));

    assert!(client.object().is_exist(key, None).await?);
    let body = client.object().get(key, None).await?.bytes().await?;
    let mut expected = part1;
    expected.extend_from_slice(part2);
    assert_eq!(body.as_ref(), expected.as_slice());

    client.object().delete(key, None).await?;
    Ok(())
}

/// 舍弃分块上传：Initiate → Upload Part → Abort
#[tokio::test]
async fn multipart_abort() -> Result<()> {
    common::init_tracing();
    let client = common::get_client()?;
    let key = "example/multipart_abort.txt";

    let init = client
        .object()
        .initiate_multipart_upload(
            key,
            Some(
                InitiateMultipartUploadOptions::builder()
                    .content_type("text/plain")
                    .build(),
            ),
        )
        .await?;
    let upload_id = init.data.upload_id.clone();

    client
        .object()
        .upload_part(key, &upload_id, 1, b"will abort".as_slice(), None)
        .await?;

    let abort = client
        .object()
        .abort_multipart_upload(key, &upload_id)
        .await?;
    assert!(abort.status_code == 204 || abort.status_code == 200);

    // Abort 后 List Parts 应失败（NoSuchUpload）
    let list = client.object().list_parts(key, &upload_id, None).await;
    assert!(list.is_err());

    Ok(())
}

/// Upload Part - Copy：从已有对象拷贝分块后完成上传
#[tokio::test]
async fn multipart_upload_part_copy() -> Result<()> {
    common::init_tracing();
    let client = common::get_client()?;
    let key = "example/multipart_part_copy.bin";

    let source = client
        .object()
        .get_object_url("example/ferris.png")
        .await?
        .to_string();
    let source = source.strip_prefix("https://").unwrap();

    let init = client
        .object()
        .initiate_multipart_upload(
            key,
            Some(
                InitiateMultipartUploadOptions::builder()
                    .content_type("image/png")
                    .build(),
            ),
        )
        .await?;
    let upload_id = init.data.upload_id.clone();

    // ferris.png 较小，整对象作为最后一块（允许 < 1MB）
    let copy = client
        .object()
        .upload_part_copy(
            key,
            &upload_id,
            1,
            source,
            Some(
                UploadPartCopyOptions::builder()
                    .copy_source_range("bytes=0-99")
                    .build(),
            ),
        )
        .await?;
    assert_eq!(copy.status_code, 200);
    assert!(!copy.data.etag.is_empty());

    let complete = client
        .object()
        .complete_multipart_upload(
            key,
            &upload_id,
            CompleteMultipartUploadRequest::builder()
                .parts(vec![CompletedPart::new(1, copy.data.etag)])
                .build(),
            None,
        )
        .await?;
    assert_eq!(complete.status_code, 200);

    let head = client.object().head(key, None).await?;
    assert_eq!(head.headers.content_length, Some(100));

    client.object().delete(key, None).await?;
    Ok(())
}

fn basic_return_body_template() -> String {
    encode_return_body(
        r#"{"bucket":"${bucket}","key":"${object}","filesize":"${size}","mime_type":"${mimeType}"}"#,
    )
}

/// PUT Object + ReturnBody（仅基础元信息，不依赖 CI）
#[tokio::test]
async fn put_with_return_body() -> Result<()> {
    common::init_tracing();
    let client = common::get_client()?;
    let key = "example/return_body_put.txt";
    let body = b"return-body-put-content";

    let resp = client
        .object()
        .put(
            key,
            body.as_slice(),
            Some(
                ObjectPutOptions::builder()
                    .content_type("text/plain")
                    .return_body(basic_return_body_template())
                    .build(),
            ),
        )
        .await?;
    assert_eq!(resp.status_code, 200);
    let rb = resp.data.return_body.expect("return_body");
    match rb {
        ReturnBodyOutcome::Ok(v) => {
            assert!(v["bucket"].as_str().unwrap().contains('-'));
            assert_eq!(v["key"], key);
            assert_eq!(v["filesize"], body.len().to_string());
            assert_eq!(v["mime_type"], "text/plain");
        }
        other => panic!("expected Ok, got {other:?}"),
    }

    client.object().delete(key, None).await?;
    Ok(())
}

/// POST Object + ReturnBody
#[tokio::test]
async fn post_with_return_body() -> Result<()> {
    common::init_tracing();
    let client = common::get_client()?;
    let key = "example/return_body_post.txt";
    let body = b"return-body-post-content";

    let resp = client
        .object()
        .post(
            key,
            body.to_vec(),
            "return_body_post.txt",
            Some(
                PostObjectOptions::builder()
                    .content_type("text/plain")
                    .return_body(basic_return_body_template())
                    .build(),
            ),
        )
        .await?;
    assert!(resp.status_code == 200 || resp.status_code == 201);
    let rb = resp.data.return_body.expect("return_body");
    match rb {
        ReturnBodyOutcome::Ok(v) => {
            assert_eq!(v["key"], key);
            assert_eq!(v["filesize"], body.len().to_string());
        }
        other => panic!("expected Ok, got {other:?}"),
    }

    client.object().delete(key, None).await?;
    Ok(())
}

/// Complete Multipart Upload + ReturnBody
#[tokio::test]
async fn multipart_complete_with_return_body() -> Result<()> {
    common::init_tracing();
    let client = common::get_client()?;
    let key = "example/return_body_multipart.txt";

    let init = client
        .object()
        .initiate_multipart_upload(
            key,
            Some(
                InitiateMultipartUploadOptions::builder()
                    .content_type("text/plain")
                    .build(),
            ),
        )
        .await?;
    let upload_id = init.data.upload_id.clone();

    let part = b"multipart-return-body-part";
    let up = client
        .object()
        .upload_part(key, &upload_id, 1, part.to_vec(), None)
        .await?;
    let etag = up.headers.etag.expect("etag");

    let complete = client
        .object()
        .complete_multipart_upload(
            key,
            &upload_id,
            CompleteMultipartUploadRequest::builder()
                .parts(vec![CompletedPart::new(1, etag)])
                .build(),
            Some(
                CompleteMultipartUploadOptions::builder()
                    .return_body(basic_return_body_template())
                    .build(),
            ),
        )
        .await?;
    assert_eq!(complete.status_code, 200);
    let rb = complete
        .data
        .return_body_result
        .expect("return_body_result");
    assert!(rb.is_ok(), "status={}, err={:?}", rb.status, rb.error);
    let json = rb.decoded_json()?.expect("decoded json");
    assert_eq!(json["key"], key);
    assert_eq!(json["filesize"], part.len().to_string());

    client.object().delete(key, None).await?;
    Ok(())
}

/// GET / PUT Object ACL：请求头与 XML 体两种设置方式
#[tokio::test]
async fn object_acl() -> Result<()> {
    common::init_tracing();
    let client = common::get_client()?;

    let key = format!("example/acl_{}.txt", std::process::id());
    client
        .object()
        .put(&key, b"acl-test".to_vec(), None)
        .await?;

    // 通过请求头设置为 public-read
    let put = client
        .object()
        .put_acl(
            &key,
            ObjectPutAclOptions::builder()
                .acl(AclHeaderOptions::builder().x_cos_acl("public-read").build())
                .build(),
        )
        .await?;
    assert_eq!(put.status_code, 200);

    let get = client.object().get_acl(&key).await?;
    assert_eq!(get.status_code, 200);
    assert!(!get.data.owner.id.is_empty());
    let has_public_read =
        get.data.access_control_list.grants.iter().any(|g| {
            g.permission == "READ" && g.grantee.uri.as_deref() == Some(ACL_GROUP_ALL_USERS)
        });
    assert!(
        has_public_read,
        "expected AllUsers READ grant, got {:?}",
        get.data.access_control_list.grants
    );

    // 通过 XML 体覆盖为仅 owner FULL_CONTROL
    let owner = get.data.owner.clone();
    let policy = AccessControlPolicy {
        owner: owner.clone(),
        access_control_list: AccessControlList {
            grants: vec![
                Grant::builder()
                    .grantee(Grantee::canonical_user(
                        owner.id.clone(),
                        Some(owner.display_name.clone()),
                    ))
                    .permission("FULL_CONTROL")
                    .build(),
            ],
        },
    };
    let put_xml = client
        .object()
        .put_acl(
            &key,
            ObjectPutAclOptions::builder()
                .access_control_policy(policy)
                .build(),
        )
        .await?;
    assert_eq!(put_xml.status_code, 200);

    let get2 = client.object().get_acl(&key).await?;
    assert!(
        get2.data
            .access_control_list
            .grants
            .iter()
            .all(|g| g.grantee.uri.as_deref() != Some(ACL_GROUP_ALL_USERS)),
        "AllUsers grant should be removed after XML put_acl"
    );

    client.object().delete(&key, None).await?;
    Ok(())
}

/// PUT / GET / DELETE Object tagging
#[tokio::test]
async fn object_tagging() -> Result<()> {
    common::init_tracing();
    let client = common::get_client()?;

    let key = format!("example/tagging_{}.txt", std::process::id());
    client
        .object()
        .put(&key, b"tagging-test".to_vec(), None)
        .await?;

    let put = client
        .object()
        .put_tagging(
            &key,
            Tagging::from_tags([Tag::new("age", "18"), Tag::new("name", "xiaoming")]),
            None,
        )
        .await?;
    assert_eq!(put.status_code, 200);

    let get = client.object().get_tagging(&key, None).await?;
    assert_eq!(get.status_code, 200);
    assert_eq!(get.data.tag_set.tags.len(), 2);
    assert!(
        get.data
            .tag_set
            .tags
            .iter()
            .any(|t| t.key == "age" && t.value == "18")
    );
    assert!(
        get.data
            .tag_set
            .tags
            .iter()
            .any(|t| t.key == "name" && t.value == "xiaoming")
    );

    // 覆盖为单个标签
    client
        .object()
        .put_tagging(&key, Tagging::from_tags([Tag::new("env", "test")]), None)
        .await?;
    let get2 = client.object().get_tagging(&key, None).await?;
    assert_eq!(get2.data.tag_set.tags.len(), 1);
    assert_eq!(get2.data.tag_set.tags[0].key, "env");
    assert_eq!(get2.data.tag_set.tags[0].value, "test");

    let del = client.object().delete_tagging(&key, None).await?;
    assert_eq!(del.status_code, 204);

    let get3 = client.object().get_tagging(&key, None).await?;
    assert!(get3.data.tag_set.tags.is_empty());

    client.object().delete(&key, None).await?;
    Ok(())
}
