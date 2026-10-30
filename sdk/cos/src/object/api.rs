use std::path::Path;

use bytes::Bytes;
use futures_util::StreamExt;
use http::Method;
use reqwest::Response;
use tokio::io::AsyncWriteExt;
use url::Url;

use crate::{
    CosError, CosRequest, CosResponse, CosResult, FromResponseHeaders, RequestParts, ResponseMeta,
    build_post_object_auth, ensure_success,
    helper::md5_base64,
    object::{
        AccessControlPolicy, CompleteMultipartUploadOptions, CompleteMultipartUploadRequest,
        CompleteMultipartUploadResult, CopyObjectResult, CopyPartResult,
        DeleteMultipleObjectsRequest, DeleteMultipleObjectsResult, InitiateMultipartUploadOptions,
        InitiateMultipartUploadResult, ListMultipartUploadsOptions, ListMultipartUploadsResult,
        ListPartsOptions, ListPartsResult, ObjectCopyOptions, ObjectDeleteResponse,
        ObjectGetOptions, ObjectHeadOptions, ObjectHeadResponse, ObjectPutAclOptions,
        ObjectPutOptions, ObjectPutResponse, ObjectService, OptionsObjectOptions,
        OptionsObjectResponse, PostObjectOptions, PostObjectResponse, RestoreObjectRequest,
        SelectObjectContentRequest, SelectObjectContentResult, SelectObjectContentStream, Tagging,
        UploadPartCopyOptions, UploadPartOptions, UploadPartResponse,
    },
};

impl<'a> ObjectService<'a> {
    /// 下载对象（流式）
    ///
    /// 对应 COS API: GET Object
    ///
    /// 官方文档: <https://cloud.tencent.com/document/product/436/7753>
    ///
    /// 返回完整的 HTTP 响应，调用方可以流式读取 body
    pub async fn get(
        &self,
        key: impl Into<String>,
        opt: Option<ObjectGetOptions>,
    ) -> CosResult<Response> {
        let url = self.client.make_bucket_url(&key.into())?;
        let request = self.client.build_request(url, Method::GET, opt.as_ref())?;

        let resp = self.client.send(&request).await?;
        ensure_success(resp).await
    }

    /// 下载对象到本地文件（流式写入）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/7753>
    pub async fn get_to_file(
        &self,
        key: impl Into<String>,
        local_path: impl AsRef<Path>,
        opt: Option<ObjectGetOptions>,
    ) -> CosResult<CosResponse<()>> {
        let resp = self.get(key, opt).await?;
        let status_code = resp.status().as_u16();
        let resp_headers = resp.headers().clone();

        // 流式写入文件
        let mut file = tokio::fs::File::create(local_path.as_ref())
            .await
            .map_err(CosError::Io)?;
        let mut stream = resp.bytes_stream();
        while let Some(chunk) = stream.next().await {
            let chunk = chunk.map_err(CosError::Http)?;
            file.write_all(&chunk).await.map_err(CosError::Io)?;
        }
        file.flush().await.map_err(CosError::Io)?;

        CosResponse::from_header_map(status_code, &resp_headers)
    }

    /// 获取对象 URL（不包含签名）
    pub async fn get_object_url(&self, key: impl Into<String>) -> CosResult<Url> {
        let url = self.client.make_bucket_url(&key.into())?;
        Ok(url)
    }

    /// 上传对象
    ///
    /// 对应 COS API: PUT Object
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/7749>
    ///
    /// 可通过 [`ObjectPutOptions::return_body`] 携带
    /// [ReturnBody](https://cloud.tencent.com/document/product/436/97529)；成功时
    /// [`ObjectPutResponse::return_body`] 为 JSON，HTTP 203 表示上传成功但 ReturnBody 失败。
    pub async fn put(
        &self,
        key: impl Into<String>,
        data: impl Into<Bytes>,
        opt: Option<ObjectPutOptions>,
    ) -> CosResult<CosResponse<ObjectPutResponse>> {
        let url = self.client.make_bucket_url(&key.into())?;
        let mut request = self.client.build_request(url, Method::PUT, opt.as_ref())?;
        request.body = Some(data.into());
        self.client.execute(request).await
    }

    /// 流式上传本地文件
    ///
    /// 对应 COS API: PUT Object
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/7749>
    ///
    /// 以流式方式边读边传，不会把整个文件读入内存，适合大文件。会根据文件大小自动
    /// 设置 `Content-Length`。
    ///
    /// 注意：流式请求体无法重放，因此此方法**不参与重试**（与 [`put`](Self::put) 不同）。
    pub async fn put_file(
        &self,
        key: impl Into<String>,
        local_path: impl AsRef<Path>,
        opt: Option<ObjectPutOptions>,
    ) -> CosResult<CosResponse<ObjectPutResponse>> {
        let local_path = local_path.as_ref();
        let file = tokio::fs::File::open(local_path)
            .await
            .map_err(CosError::Io)?;
        let len = file.metadata().await.map_err(CosError::Io)?.len();
        let stream = tokio_util::io::ReaderStream::new(file);
        let body = reqwest::Body::wrap_stream(stream);

        let url = self.client.make_bucket_url(&key.into())?;
        let mut parts = RequestParts::from_options(opt.as_ref())?;
        parts.insert_header("content-length", &len)?;

        let request = CosRequest::builder()
            .url(url)
            .method(Method::PUT)
            .headers(parts.headers)
            .query(parts.query)
            .stream(body)
            .build();

        self.client.execute_streaming(request).await
    }

    /// HEAD Object 接口请求可以判断指定对象是否存在和有权限，并在指定对象可访问时获取其元数据。
    /// 该 API 的请求者需要对目标对象有读取权限，或者目标对象向所有人开放了读取权限（公有读）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/7745>
    pub async fn head(
        &self,
        key: impl Into<String>,
        opts: Option<ObjectHeadOptions>,
    ) -> CosResult<CosResponse<ObjectHeadResponse>> {
        let url = self.client.make_bucket_url(&key.into())?;
        let request = self
            .client
            .build_request(url, Method::HEAD, opts.as_ref())?;
        self.client.execute(request).await
    }

    /// 判断对象是否存在
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/7745>
    pub async fn is_exist(
        &self,
        key: impl Into<String>,
        opts: Option<ObjectHeadOptions>,
    ) -> CosResult<bool> {
        match self.head(key, opts).await {
            Ok(_) => Ok(true),
            Err(CosError::Server(ref resp)) if resp.status_code == 404 => Ok(false),
            Err(e) => Err(e),
        }
    }

    /// DELETE Object 接口请求可以删除一个指定的对象（Object）。该 API 的请求者需要对存储桶有写入权限。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/7743>
    pub async fn delete(
        &self,
        key: impl Into<String>,
        version_id: Option<String>,
    ) -> CosResult<CosResponse<ObjectDeleteResponse>> {
        let mut url = self.client.make_bucket_url(&key.into())?;
        if let Some(version_id) = version_id {
            url.query_pairs_mut().append_pair("versionId", &version_id);
        }
        let request = self.client.simple_request(url, Method::DELETE);
        self.client.execute(request).await
    }

    /// 批量删除对象
    ///
    /// 对应 COS API: DELETE Multiple Objects
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/8289>
    ///
    /// 单次请求最多删除 1000 个对象。Quiet 模式下响应仅包含删除失败的对象；
    /// Verbose 模式（默认）包含每个对象的删除结果。
    ///
    /// SDK 会自动计算并设置 `Content-MD5` 请求头。
    pub async fn delete_multiple(
        &self,
        req: DeleteMultipleObjectsRequest,
    ) -> CosResult<CosResponse<DeleteMultipleObjectsResult>> {
        if req.objects.len() > 1000 {
            return Err(CosError::InvalidParameter(
                "delete_multiple supports at most 1000 objects per request".into(),
            ));
        }
        if req.objects.is_empty() {
            return Err(CosError::InvalidParameter(
                "delete_multiple requires at least one object".into(),
            ));
        }

        let mut url = self.client.bucket_url()?.clone();
        url.query_pairs_mut().append_pair("delete", "");

        let mut parts = RequestParts::default();
        parts.set_xml_body(&req)?;
        let content_md5 = md5_base64(parts.body.as_deref().unwrap_or_default());
        parts.insert_header("content-md5", &content_md5)?;

        let request = CosRequest::builder()
            .url(url)
            .method(Method::POST)
            .headers(parts.headers)
            .query(parts.query)
            .maybe_body(parts.body)
            .build();

        self.client.execute(request).await
    }

    /// 恢复归档 / 深度归档 / 智能分层归档层对象
    ///
    /// 对应 COS API: POST Object restore
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/12633>
    ///
    /// 对归档存储或深度归档存储对象发起恢复（解冻），生成临时可读副本；
    /// 也可用于恢复智能分层存储归档层或深度归档层对象（恢复后直接回到标准层，无需指定 `days`）。
    ///
    /// SDK 会自动计算并设置 `Content-MD5` 请求头。成功时通常返回 HTTP 202。
    ///
    /// # Arguments
    /// * `key` - 对象键
    /// * `req` - 恢复参数（天数、取回模式）
    /// * `version_id` - 启用版本控制时指定要恢复的版本；不指定则恢复最新版本
    pub async fn restore(
        &self,
        key: impl Into<String>,
        req: RestoreObjectRequest,
        version_id: Option<String>,
    ) -> CosResult<CosResponse<()>> {
        if let Some(days) = req.days
            && !(1..=365).contains(&days)
        {
            return Err(CosError::InvalidParameter(
                "restore days must be in range 1..=365".into(),
            ));
        }

        let mut url = self.client.make_bucket_url(&key.into())?;
        url.query_pairs_mut().append_pair("restore", "");
        if let Some(version_id) = version_id {
            url.query_pairs_mut().append_pair("versionId", &version_id);
        }

        let mut parts = RequestParts::default();
        parts.set_xml_body(&req)?;
        let content_md5 = md5_base64(parts.body.as_deref().unwrap_or_default());
        parts.insert_header("content-md5", &content_md5)?;

        let request = CosRequest::builder()
            .url(url)
            .method(Method::POST)
            .headers(parts.headers)
            .query(parts.query)
            .maybe_body(parts.body)
            .build();

        self.client.execute(request).await
    }

    /// 使用 SQL 从对象中检索内容（COS Select），并聚合全部事件。
    ///
    /// 对应 COS API: SELECT Object Content
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/37641>
    ///
    /// 内部基于 [`select_stream`](Self::select_stream) 消费事件流，拼接 Records，
    /// 并收集 Progress / Stats。大结果或需要增量进度时请直接使用 `select_stream`。
    ///
    /// # Arguments
    /// * `key` - 对象键
    /// * `req` - Select 请求参数（表达式、输入/输出序列化等）
    pub async fn select(
        &self,
        key: impl Into<String>,
        req: SelectObjectContentRequest,
    ) -> CosResult<CosResponse<SelectObjectContentResult>> {
        let resp = self.select_stream(key, req).await?;
        let data = resp.data.collect_result().await?;
        Ok(CosResponse {
            data,
            status_code: resp.status_code,
            headers: resp.headers,
        })
    }

    /// 使用 SQL 从对象中检索内容（COS Select），以事件流形式返回。
    ///
    /// 对应 COS API: SELECT Object Content
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/37641>
    ///
    /// 与 [`select`](Self::select) 不同，本方法**不会**把响应体整包读入内存，而是边接收
    /// HTTP body 边解析事件帧，适合：
    /// * 检索结果较大，需要边读边写文件或下游处理
    /// * 需要增量消费 [`Progress`](crate::object::SelectObjectContentEvent::Progress)
    ///   （需在请求中开启 [`SelectRequestProgress`](crate::object::SelectRequestProgress)）
    ///
    /// 返回的 [`SelectObjectContentStream`] 实现 [`Stream`](futures_util::Stream)，
    /// `Item = CosResult<SelectObjectContentEvent>`。Cont（保活）帧由 SDK 内部跳过；
    /// 服务端错误帧会映射为 [`CosError::Select`]。
    /// 正常结束时会产出 [`End`](crate::object::SelectObjectContentEvent::End)，之后流结束。
    ///
    /// 若只需聚合结果，可调用 [`SelectObjectContentStream::collect_result`]，
    /// 或直接使用 [`select`](Self::select)。
    ///
    /// # Arguments
    /// * `key` - 对象键
    /// * `req` - Select 请求参数（表达式、输入/输出序列化、是否启用进度等）
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use futures_util::StreamExt;
    /// use tencent_cloud_cos::object::{
    ///     SelectCsvInput, SelectCsvOutput, SelectInputSerialization,
    ///     SelectObjectContentEvent, SelectObjectContentRequest, SelectOutputSerialization,
    /// };
    /// # async fn demo(client: tencent_cloud_cos::CosClient) -> tencent_cloud_cos::CosResult<()> {
    /// let resp = client
    ///     .object()
    ///     .select_stream(
    ///         "data.csv",
    ///         SelectObjectContentRequest::builder()
    ///             .expression("SELECT * FROM COSObject s")
    ///             .input_serialization(
    ///                 SelectInputSerialization::builder()
    ///                     .csv(SelectCsvInput::builder().file_header_info("USE").build())
    ///                     .build(),
    ///             )
    ///             .output_serialization(
    ///                 SelectOutputSerialization::builder()
    ///                     .csv(SelectCsvOutput::builder().quote_fields("ASNEEDED").build())
    ///                     .build(),
    ///             )
    ///             .build(),
    ///     )
    ///     .await?;
    ///
    /// let mut stream = resp.data;
    /// while let Some(ev) = stream.next().await {
    ///     match ev? {
    ///         SelectObjectContentEvent::Records(chunk) => {
    ///             // 增量处理检索结果
    ///             let _ = chunk;
    ///         }
    ///         SelectObjectContentEvent::Progress(p) => {
    ///             let _ = p.bytes_scanned;
    ///         }
    ///         SelectObjectContentEvent::Stats(_) => {}
    ///         SelectObjectContentEvent::End => break,
    ///     }
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn select_stream(
        &self,
        key: impl Into<String>,
        req: SelectObjectContentRequest,
    ) -> CosResult<CosResponse<SelectObjectContentStream>> {
        let mut url = self.client.make_bucket_url(&key.into())?;
        {
            let mut pairs = url.query_pairs_mut();
            pairs.append_pair("select", "");
            pairs.append_pair("select-type", "2");
        }

        let mut parts = RequestParts::default();
        parts.set_xml_body(&req)?;

        let request = CosRequest::builder()
            .url(url)
            .method(Method::POST)
            .headers(parts.headers)
            .query(parts.query)
            .maybe_body(parts.body)
            .build();

        let resp = ensure_success(self.client.send(&request).await?).await?;
        let status_code = resp.status().as_u16();
        let meta = ResponseMeta::from_headers(resp.headers())?;
        let data = SelectObjectContentStream::new(resp.bytes_stream());
        Ok(CosResponse {
            data,
            status_code,
            headers: meta,
        })
    }

    /// CORS 预检请求
    ///
    /// 对应 COS API: OPTIONS Object
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/8288>
    ///
    /// 用于跨域资源共享（CORS）的预检（Preflight）请求。当浏览器发起 CORS 请求时，
    /// 浏览器会判断是否有必要发起预检请求并自动发出。预检请求**不携带 Authorization
    /// 签名**。
    ///
    /// 如果指定存储桶存在 CORS 配置且预检条件符合，COS 正常返回，允许浏览器继续
    /// CORS 请求；否则返回 HTTP 403 Forbidden。
    pub async fn options(
        &self,
        key: impl Into<String>,
        opts: OptionsObjectOptions,
    ) -> CosResult<CosResponse<OptionsObjectResponse>> {
        let url = self.client.make_bucket_url(&key.into())?;
        let request = self
            .client
            .build_request(url, Method::OPTIONS, Some(&opts))?;

        CosResponse::parse(self.client.send_unsigned(&request).await?).await
    }

    /// 复制对象
    ///
    /// 对应 COS API: PUT Object - Copy
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/10881>
    ///
    /// 创建一个已存在 COS 的对象的副本，即将一个对象从源路径复制到目标路径。
    /// 建议对象大小为 1MB \~ 5GB，超过 5GB 的对象请使用分块复制 Upload Part - Copy。
    ///
    /// # Arguments
    /// * `key` - 目标对象键
    /// * `copy_source` - 源对象 URL（不含 `https://`），格式：
    ///   `<BucketName-APPID>.cos.<Region>.myqcloud.com/<SourceObjectKey>`，
    ///   对象键需 URL 编码，可通过 `?versionId=<ID>` 指定版本
    /// * `opt` - 可选的复制选项（元数据指令、条件复制、ACL、SSE 等）
    pub async fn copy(
        &self,
        key: impl Into<String>,
        copy_source: impl Into<String>,
        opt: Option<ObjectCopyOptions>,
    ) -> CosResult<CosResponse<CopyObjectResult>> {
        let url = self.client.make_bucket_url(&key.into())?;
        let mut request = self.client.build_request(url, Method::PUT, opt.as_ref())?;
        let headers = request.headers.get_or_insert_with(http::HeaderMap::new);
        headers.insert(
            "x-cos-copy-source",
            copy_source
                .into()
                .parse()
                .map_err(|e| CosError::InvalidConfig(format!("invalid x-cos-copy-source: {e}")))?,
        );
        self.client.execute(request).await
    }

    /// 表单上传对象
    ///
    /// 对应 COS API: POST Object
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/14690>
    ///
    /// 以 HTML 表单（multipart/form-data）形式上传不超过 5GB 的对象。
    /// POST Object 使用独立的 policy 签名方式（非 Authorization 头部签名）。
    ///
    /// # Arguments
    /// * `key` - 对象键，支持 `${filename}` 占位符（会被实际文件名替换）
    /// * `data` - 对象内容
    /// * `filename` - 文件名（用于 multipart 中 file 字段的 filename）
    /// * `opt` - 可选的上传选项
    pub async fn post(
        &self,
        key: impl Into<String>,
        data: impl Into<Bytes>,
        filename: impl Into<String>,
        opt: Option<PostObjectOptions>,
    ) -> CosResult<CosResponse<PostObjectResponse>> {
        let key = key.into();
        let filename = filename.into();
        let data: Bytes = data.into();
        let parts = RequestParts::from_options(opt.as_ref())?;
        let form_fields = parts.form;

        let url = self.client.bucket_url()?.clone();
        let resp = self
            .client
            .send_post_form(url, |credential, auth_time| {
                let auth = build_post_object_auth(credential, auth_time, &form_fields)?;

                let mut form = reqwest::multipart::Form::new().text("key", key.clone());
                for (name, value) in auth.fields {
                    form = form.text(name, value);
                }
                for (name, value) in &form_fields {
                    form = form.text(name.clone(), value.clone());
                }
                let file_part =
                    reqwest::multipart::Part::bytes(data.to_vec()).file_name(filename.clone());
                form = form.part("file", file_part);

                Ok(form)
            })
            .await?;

        CosResponse::parse(resp).await
    }

    /// 初始化分块上传
    ///
    /// 对应 COS API: Initiate Multipart Upload
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/7746>
    ///
    /// 成功后返回 `UploadId`，用于后续 Upload Part / Complete / Abort。
    ///
    /// # Arguments
    /// * `key` - 对象键
    /// * `opt` - 元数据、ACL、SSE 等选项；`content_type` 为 COS 必选头部
    pub async fn initiate_multipart_upload(
        &self,
        key: impl Into<String>,
        opt: Option<InitiateMultipartUploadOptions>,
    ) -> CosResult<CosResponse<InitiateMultipartUploadResult>> {
        let mut url = self.client.make_bucket_url(&key.into())?;
        url.query_pairs_mut().append_pair("uploads", "");

        let request = self.client.build_request(url, Method::POST, opt.as_ref())?;
        self.client.execute(request).await
    }

    /// 上传分块
    ///
    /// 对应 COS API: Upload Part
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/7750>
    ///
    /// 分块编号范围 1–10000，单块大小 1MB–5GB（最后一块可小于 1MB）。
    /// 成功后的分块 ETag 在 [`CosResponse::headers`](crate::CosResponse::headers) 的 `etag` 字段中，
    /// Complete 时需原样提交。若 Initiate 时启用了服务端加密，[`UploadPartResponse::sse`]
    /// 会包含对应的 SSE 响应头。
    ///
    /// # Arguments
    /// * `key` - 与 Initiate 时相同的对象键
    /// * `upload_id` - Initiate 返回的 UploadId
    /// * `part_number` - 分块编号（1–10000）
    /// * `data` - 分块内容
    /// * `opt` - 可选限速、SSE-C 等
    pub async fn upload_part(
        &self,
        key: impl Into<String>,
        upload_id: impl Into<String>,
        part_number: u32,
        data: impl Into<Bytes>,
        opt: Option<UploadPartOptions>,
    ) -> CosResult<CosResponse<UploadPartResponse>> {
        if !(1..=10000).contains(&part_number) {
            return Err(CosError::InvalidParameter(
                "part_number must be in range 1..=10000".into(),
            ));
        }

        let mut url = self.client.make_bucket_url(&key.into())?;
        url.query_pairs_mut()
            .append_pair("partNumber", &part_number.to_string())
            .append_pair("uploadId", &upload_id.into());

        let mut request = self.client.build_request(url, Method::PUT, opt.as_ref())?;
        request.body = Some(data.into());
        self.client.execute(request).await
    }

    /// 分块拷贝
    ///
    /// 对应 COS API: Upload Part - Copy
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/8287>
    ///
    /// 将源对象（或其字节范围）复制为当前分块上传任务中的一个分块。
    /// 允许的分块大小为 1MB–5GB。
    ///
    /// # Arguments
    /// * `key` - 目标对象键（与 Initiate 时相同）
    /// * `upload_id` - Initiate 返回的 UploadId
    /// * `part_number` - 分块编号（1–10000）
    /// * `copy_source` - 源对象 URL（不含 `https://`），格式同 [`copy`](Self::copy)
    /// * `opt` - 字节范围、条件拷贝、SSE-C 等
    pub async fn upload_part_copy(
        &self,
        key: impl Into<String>,
        upload_id: impl Into<String>,
        part_number: u32,
        copy_source: impl Into<String>,
        opt: Option<UploadPartCopyOptions>,
    ) -> CosResult<CosResponse<CopyPartResult>> {
        if !(1..=10000).contains(&part_number) {
            return Err(CosError::InvalidParameter(
                "part_number must be in range 1..=10000".into(),
            ));
        }

        let mut url = self.client.make_bucket_url(&key.into())?;
        url.query_pairs_mut()
            .append_pair("partNumber", &part_number.to_string())
            .append_pair("uploadId", &upload_id.into());

        let mut request = self.client.build_request(url, Method::PUT, opt.as_ref())?;
        let headers = request.headers.get_or_insert_with(http::HeaderMap::new);
        headers.insert(
            "x-cos-copy-source",
            copy_source
                .into()
                .parse()
                .map_err(|e| CosError::InvalidConfig(format!("invalid x-cos-copy-source: {e}")))?,
        );
        self.client.execute(request).await
    }

    /// 完成分块上传
    ///
    /// 对应 COS API: Complete Multipart Upload
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/7742>
    ///
    /// 提交所有分块的 PartNumber 与 ETag 以合并为完整对象。
    /// SDK 会按 PartNumber 升序排序，并自动设置 `Content-MD5`。
    ///
    /// 可通过 [`CompleteMultipartUploadOptions::return_body`] 携带
    /// [ReturnBody](https://cloud.tencent.com/document/product/436/97529)；
    /// 结果在 [`CompleteMultipartUploadResult::return_body_result`]。
    ///
    /// # Arguments
    /// * `key` - 对象键
    /// * `upload_id` - Initiate 返回的 UploadId
    /// * `req` - 分块列表
    /// * `opt` - 禁止覆盖、分块数量限制、ReturnBody 等
    pub async fn complete_multipart_upload(
        &self,
        key: impl Into<String>,
        upload_id: impl Into<String>,
        mut req: CompleteMultipartUploadRequest,
        opt: Option<CompleteMultipartUploadOptions>,
    ) -> CosResult<CosResponse<CompleteMultipartUploadResult>> {
        if req.parts.is_empty() {
            return Err(CosError::InvalidParameter(
                "complete_multipart_upload requires at least one part".into(),
            ));
        }
        if req.parts.len() > 10000 {
            return Err(CosError::InvalidParameter(
                "complete_multipart_upload supports at most 10000 parts".into(),
            ));
        }
        req.parts.sort_by_key(|p| p.part_number);

        let mut url = self.client.make_bucket_url(&key.into())?;
        url.query_pairs_mut()
            .append_pair("uploadId", &upload_id.into());

        let mut parts = RequestParts::from_options(opt.as_ref())?;
        parts.set_xml_body(&req)?;
        let content_md5 = md5_base64(parts.body.as_deref().unwrap_or_default());
        parts.insert_header("content-md5", &content_md5)?;

        let request = CosRequest::builder()
            .url(url)
            .method(Method::POST)
            .headers(parts.headers)
            .query(parts.query)
            .maybe_body(parts.body)
            .build();

        self.client.execute(request).await
    }

    /// 舍弃分块上传
    ///
    /// 对应 COS API: Abort Multipart Upload
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/7740>
    ///
    /// 删除已上传的分块并终止该 UploadId。成功时通常返回 HTTP 204。
    pub async fn abort_multipart_upload(
        &self,
        key: impl Into<String>,
        upload_id: impl Into<String>,
    ) -> CosResult<CosResponse<()>> {
        let mut url = self.client.make_bucket_url(&key.into())?;
        url.query_pairs_mut()
            .append_pair("uploadId", &upload_id.into());
        let request = self.client.simple_request(url, Method::DELETE);
        self.client.execute(request).await
    }

    /// 列出进行中的分块上传
    ///
    /// 对应 COS API: List Multipart Uploads
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/7736>
    ///
    /// 单次最多返回 1000 条。
    pub async fn list_multipart_uploads(
        &self,
        opt: Option<ListMultipartUploadsOptions>,
    ) -> CosResult<CosResponse<ListMultipartUploadsResult>> {
        if let Some(max) = opt.as_ref().and_then(|o| o.max_uploads)
            && !(1..=1000).contains(&max)
        {
            return Err(CosError::InvalidParameter(
                "max_uploads must be in range 1..=1000".into(),
            ));
        }

        let mut url = self.client.bucket_url()?.clone();
        url.query_pairs_mut().append_pair("uploads", "");
        let request = self.client.build_request(url, Method::GET, opt.as_ref())?;
        self.client.execute(request).await
    }

    /// 列出指定 UploadId 下已上传的分块
    ///
    /// 对应 COS API: List Parts
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/7747>
    ///
    /// 单次最多返回 1000 条。
    pub async fn list_parts(
        &self,
        key: impl Into<String>,
        upload_id: impl Into<String>,
        opt: Option<ListPartsOptions>,
    ) -> CosResult<CosResponse<ListPartsResult>> {
        if let Some(max) = opt.as_ref().and_then(|o| o.max_parts)
            && !(1..=1000).contains(&max)
        {
            return Err(CosError::InvalidParameter(
                "max_parts must be in range 1..=1000".into(),
            ));
        }

        let mut url = self.client.make_bucket_url(&key.into())?;
        url.query_pairs_mut()
            .append_pair("uploadId", &upload_id.into());
        let request = self.client.build_request(url, Method::GET, opt.as_ref())?;
        self.client.execute(request).await
    }

    /// 获取对象 ACL
    ///
    /// 对应 COS API: GET Object acl
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/7744>
    pub async fn get_acl(
        &self,
        key: impl Into<String>,
    ) -> CosResult<CosResponse<AccessControlPolicy>> {
        let mut url = self.client.make_bucket_url(&key.into())?;
        url.query_pairs_mut().append_pair("acl", "");
        let request = self.client.simple_request(url, Method::GET);
        self.client.execute(request).await
    }

    /// 设置对象 ACL
    ///
    /// 对应 COS API: PUT Object acl
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/7748>
    ///
    /// 通过请求头或 XML 请求体设置 ACL，二者只能选其一。使用请求体时 SDK 会自动计算
    /// `Content-MD5`。这是覆盖操作，新 ACL 会替换原有 ACL。
    pub async fn put_acl(
        &self,
        key: impl Into<String>,
        opt: ObjectPutAclOptions,
    ) -> CosResult<CosResponse<()>> {
        let has_policy = opt.access_control_policy.is_some();
        let has_headers = opt.acl.as_ref().is_some_and(|a| !a.is_empty());
        if has_policy == has_headers {
            return Err(CosError::InvalidParameter(
                "put_acl requires either ACL headers or AccessControlPolicy body, exclusive".into(),
            ));
        }
        if let Some(policy) = opt.access_control_policy.as_ref()
            && policy.access_control_list.grants.len() > 100
        {
            return Err(CosError::InvalidParameter(
                "AccessControlList supports at most 100 Grant entries".into(),
            ));
        }

        let mut url = self.client.make_bucket_url(&key.into())?;
        url.query_pairs_mut().append_pair("acl", "");

        let mut parts = RequestParts::from_options(Some(&opt))?;
        if has_policy {
            let content_md5 = md5_base64(parts.body.as_deref().unwrap_or_default());
            parts.insert_header("content-md5", &content_md5)?;
        }

        let request = CosRequest::builder()
            .url(url)
            .method(Method::PUT)
            .headers(parts.headers)
            .query(parts.query)
            .maybe_body(parts.body)
            .build();

        self.client.execute(request).await
    }

    /// 设置对象标签
    ///
    /// 对应 COS API: PUT Object tagging
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/42997>
    ///
    /// 为已存在对象设置标签（最多 10 个）。若对象已有标签，本接口会**覆盖**全部标签。
    /// SDK 会自动计算并设置 `Content-MD5`。启用版本控制时可通过 `version_id` 指定版本。
    pub async fn put_tagging(
        &self,
        key: impl Into<String>,
        tagging: Tagging,
        version_id: Option<String>,
    ) -> CosResult<CosResponse<()>> {
        if tagging.tag_set.tags.len() > 10 {
            return Err(CosError::InvalidParameter(
                "put_tagging supports at most 10 tags".into(),
            ));
        }
        if tagging.tag_set.tags.iter().any(|t| t.key.is_empty()) {
            return Err(CosError::InvalidParameter(
                "tag key must not be empty".into(),
            ));
        }

        let mut url = self.client.make_bucket_url(&key.into())?;
        url.query_pairs_mut().append_pair("tagging", "");
        if let Some(version_id) = version_id {
            url.query_pairs_mut().append_pair("versionId", &version_id);
        }

        let mut parts = RequestParts::default();
        parts.set_xml_body(&tagging)?;
        let content_md5 = md5_base64(parts.body.as_deref().unwrap_or_default());
        parts.insert_header("content-md5", &content_md5)?;

        let request = CosRequest::builder()
            .url(url)
            .method(Method::PUT)
            .headers(parts.headers)
            .query(parts.query)
            .maybe_body(parts.body)
            .build();

        self.client.execute(request).await
    }

    /// 获取对象标签
    ///
    /// 对应 COS API: GET Object tagging
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/42998>
    ///
    /// 启用版本控制时可通过 `version_id` 查询指定版本的标签。
    pub async fn get_tagging(
        &self,
        key: impl Into<String>,
        version_id: Option<String>,
    ) -> CosResult<CosResponse<Tagging>> {
        let mut url = self.client.make_bucket_url(&key.into())?;
        url.query_pairs_mut().append_pair("tagging", "");
        if let Some(version_id) = version_id {
            url.query_pairs_mut().append_pair("versionId", &version_id);
        }
        let request = self.client.simple_request(url, Method::GET);
        self.client.execute(request).await
    }

    /// 删除对象标签
    ///
    /// 对应 COS API: DELETE Object tagging
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/42999>
    ///
    /// 删除指定对象下的全部标签。成功时通常返回 HTTP 204。
    /// 启用版本控制时可通过 `version_id` 删除指定版本的标签。
    pub async fn delete_tagging(
        &self,
        key: impl Into<String>,
        version_id: Option<String>,
    ) -> CosResult<CosResponse<()>> {
        let mut url = self.client.make_bucket_url(&key.into())?;
        url.query_pairs_mut().append_pair("tagging", "");
        if let Some(version_id) = version_id {
            url.query_pairs_mut().append_pair("versionId", &version_id);
        }
        let request = self.client.simple_request(url, Method::DELETE);
        self.client.execute(request).await
    }
}
