//! SELECT Object Content API

use std::path::Path;

use bytes::Bytes;
use futures_util::StreamExt;
use http::Method;
use tokio::io::AsyncWriteExt;

use super::super::ObjectService;
use super::{
    SelectObjectContentEvent, SelectObjectContentRequest, SelectObjectContentResult,
    SelectObjectContentStream,
};
use crate::{
    CosError, CosRequest, CosResponse, CosResult, FromResponseHeaders, RequestParts, ResponseMeta,
    ensure_success,
};

impl<'a> ObjectService<'a> {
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
    /// 服务端错误帧会映射为 [`CosError::Select`](crate::CosError::Select)。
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
            pairs.append_key_only("select");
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

    /// SELECT Object Content 并将 Records 流式写入本地文件
    ///
    /// 对应 COS API: SELECT Object Content
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/37641>
    ///
    /// 基于 [`select_stream`](Self::select_stream) 边读边写，不把检索结果整包读入内存。
    /// 返回的 [`SelectObjectContentResult::payload`] 为空（内容已落盘）；`progress` /
    /// `stats` 与 [`select`](Self::select) 一致。
    pub async fn select_to_file(
        &self,
        key: impl Into<String>,
        local_path: impl AsRef<Path>,
        req: SelectObjectContentRequest,
    ) -> CosResult<CosResponse<SelectObjectContentResult>> {
        let resp = self.select_stream(key, req).await?;
        let status_code = resp.status_code;
        let headers = resp.headers;

        let mut file = tokio::fs::File::create(local_path.as_ref())
            .await
            .map_err(CosError::Io)?;
        let mut progress = Vec::new();
        let mut stats = None;

        let mut stream = resp.data;
        while let Some(item) = stream.next().await {
            match item? {
                SelectObjectContentEvent::Records(chunk) => {
                    file.write_all(&chunk).await.map_err(CosError::Io)?;
                }
                SelectObjectContentEvent::Progress(p) => progress.push(p),
                SelectObjectContentEvent::Stats(s) => stats = Some(s),
                SelectObjectContentEvent::End => break,
            }
        }
        file.flush().await.map_err(CosError::Io)?;

        Ok(CosResponse {
            status_code,
            headers,
            data: SelectObjectContentResult {
                payload: Bytes::new(),
                progress,
                stats,
            },
        })
    }
}
