//! SELECT Object Content
//!
//! 官方文档：<https://cloud.tencent.com/document/product/436/37641>

use std::{
    collections::HashMap,
    pin::Pin,
    task::{Context, Poll},
};
use bon::Builder;
use bytes::{Bytes, BytesMut};
use futures_util::Stream;
use serde::{Serialize, Serializer};
use crate::{
    CosError,
    CosResult,
    helper::cal_crc32,
    CosRequest,
    CosResponse,
    FromResponseHeaders,
    RequestParts,
    ResponseMeta,
    ensure_success,
};
use http::Method;
use super::ObjectService;

/// SELECT Object Content 请求体
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/37641>
#[derive(Debug, Clone, Builder, Serialize)]
#[serde(rename = "SelectRequest")]
pub struct SelectObjectContentRequest {
    /// SQL 表达式，代表您需要发起的检索操作。例如`SELECT s._1 FROM COSObject s`。
    /// 这个表达式可以从 CSV 格式的对象中检索第一列内容。
    /// 有关 SQL 表达式的详细介绍，请参见 [Select 命令](https://cloud.tencent.com/document/product/436/37636)。
    #[builder(into)]
    #[serde(rename = "Expression")]
    pub expression: String,

    /// 表达式类型，该项为扩展项，目前只支持 SQL 表达式，仅支持 SQL 参数。
    #[builder(into, default = "SQL".to_string())]
    #[serde(rename = "ExpressionType")]
    pub expression_type: String,

    /// 待检索对象的输入格式
    #[serde(rename = "InputSerialization")]
    pub input_serialization: SelectInputSerialization,

    /// 检索结果的输出格式
    #[serde(rename = "OutputSerialization")]
    pub output_serialization: SelectOutputSerialization,

    /// 是否需要返回查询进度 QueryProgress 信息，如果选中 COS Select 将周期性返回查询进度。
    #[serde(rename = "RequestProgress", skip_serializing_if = "Option::is_none")]
    pub request_progress: Option<SelectRequestProgress>,
}

/// 输入序列化配置
#[derive(Debug, Clone, Default, Builder, Serialize)]
pub struct SelectInputSerialization {
    /// 描述待检索对象的压缩格式：如果对象未被压缩过，则该项为 `NONE`。
    /// 如果对象被压缩过，COS Select 目前支持的两种压缩格式为 `GZIP` 和 `BZIP2`，
    /// 可选项为 `NONE`、`GZIP`、`BZIP2`，默认值为 `NONE`。
    #[builder(into)]
    #[serde(rename = "CompressionType", skip_serializing_if = "Option::is_none")]
    pub compression_type: Option<String>,

    /// CSV 输入格式
    #[serde(rename = "CSV", skip_serializing_if = "Option::is_none")]
    pub csv: Option<SelectCsvInput>,

    /// JSON 输入格式
    #[serde(rename = "JSON", skip_serializing_if = "Option::is_none")]
    pub json: Option<SelectJsonInput>,

    /// Parquet 输入格式（空容器即可）
    #[serde(rename = "Parquet", skip_serializing_if = "Option::is_none")]
    pub parquet: Option<SelectParquetInput>,
}

/// CSV 输入格式参数
#[derive(Debug, Clone, Default, Builder, Serialize)]
pub struct SelectCsvInput {
    /// 待检索对象中是否存在列表头。该参数为存在 `NONE`、`USE`、`IGNORE` 三个选项。
    /// * `NONE` 代表对象中没有列表头
    /// * `USE` 代表对象中存在列表头并且您可以使用表头进行检索（例如 `SELECT "name" FROM COSObject`）
    /// * `IGNORE` 代表对象中存在列表头且您不打算使用表头进行检索（但您仍然可以通过列索引进行检索，如 `SELECT s._1 FROM COSObject s`）。
    #[builder(into)]
    #[serde(rename = "FileHeaderInfo", skip_serializing_if = "Option::is_none")]
    pub file_header_info: Option<String>,

    /// 将 CSV 对象中记录分隔为不同行的字符，默认您通过`\n`进行分隔。您可以指定任意8进制字符，如逗号、分号、Tab 等。
    /// 该参数最多支持2个字节，即您可以输入`\r\n`这类格式的分隔符。默认值为`\n` 。
    #[builder(into)]
    #[serde(rename = "RecordDelimiter", skip_serializing_if = "Option::is_none")]
    pub record_delimiter: Option<String>,

    /// 指定分隔 CSV 对象中每一行的字符，默认您通过,进行分隔。
    /// 您可以指定任意8进制字符，该参数最多支持1个字节。默认值为`,` 。
    #[builder(into)]
    #[serde(rename = "FieldDelimiter", skip_serializing_if = "Option::is_none")]
    pub field_delimiter: Option<String>,

    /// 如果您待检索的 CSV 对象中存在包含分隔符的字符串，您可以使用 QuoteCharacter 进行转义，避免该字符串被切割成几个部分。
    /// 如 CSV 对象中存在`"a, b"` 这个字符串，双引号"可以避免这一字符串被分隔成 `a` 和 `b` 两个字符。默认值为`"`。
    #[builder(into)]
    #[serde(rename = "QuoteCharacter", skip_serializing_if = "Option::is_none")]
    pub quote_character: Option<String>,

    /// 如果您待检索的字符串中已经存在`"`，那您需要使用`"`进行转义以保证字符串可以正常转义。
    /// 如您的字符串 `""" a , b """`将会被解析为`" a , b  "`。默认值为`"` 。
    #[builder(into)]
    #[serde(
        rename = "QuoteEscapeCharacter",
        skip_serializing_if = "Option::is_none"
    )]
    /// 转义字符
    pub quote_escape_character: Option<String>,

    /// 指定某行记录为注释行，该字符会被添加到该行记录的首字符。
    /// 如果某一行记录被指定为注释，则 COS Select 将不对此行做任何分析。默认值为`#`。
    #[builder(into)]
    #[serde(rename = "Comments", skip_serializing_if = "Option::is_none")]
    pub comments: Option<String>,

    /// 指定待检索对象中是否存在与分隔符相同且需要用 `"` 转义的字符。
    /// 设定为 TRUE 时，COS Select 将会在检索进行转义，这会导致检索性能下降；设定为 `FALSE` 时，则不会做转义处理。
    /// 默认值为 `FALSE`。
    #[serde(
        rename = "AllowQuotedRecordDelimiter",
        skip_serializing_if = "Option::is_none",
        serialize_with = "serialize_opt_bool_upper"
    )]
    /// 是否允许引号内记录分隔符
    pub allow_quoted_record_delimiter: Option<bool>,
}

/// JSON 输入格式参数
#[derive(Debug, Clone, Builder, Serialize)]
pub struct SelectJsonInput {
    /// JSON 类型：`DOCUMENT` 或 `LINES`。
    /// * `DOCUMENT` 表示 JSON 文件仅包含一个独立的 JSON 对象，且该对象可以被切割成多行。
    /// * `LINES` 表示 JSON 对象中的每一行包含了一个独立的 JSON 对象。
    #[builder(into)]
    #[serde(rename = "Type")]
    pub r#type: String,
}

/// Parquet 输入格式（空容器）
#[derive(Debug, Clone, Default, Builder, Serialize)]
pub struct SelectParquetInput {}

/// 输出序列化配置
#[derive(Debug, Clone, Default, Builder, Serialize)]
pub struct SelectOutputSerialization {
    /// CSV 输出格式
    #[serde(rename = "CSV", skip_serializing_if = "Option::is_none")]
    pub csv: Option<SelectCsvOutput>,

    /// JSON 输出格式
    #[serde(rename = "JSON", skip_serializing_if = "Option::is_none")]
    pub json: Option<SelectJsonOutput>,
}

/// CSV 输出格式参数
#[derive(Debug, Clone, Default, Builder, Serialize)]
pub struct SelectCsvOutput {
    /// 指定输出结果为文件时，是否需要使用`"`进行转义：`ALWAYS` / `ASNEEDED`。默认值为`ASNEEDED`。
    /// * `ALWAYS` 代表对所有本次输出的检索文件应用`"`。
    /// * `ASNEEDED` 代表仅在需要时使用。
    #[builder(into)]
    #[serde(rename = "QuoteFields", skip_serializing_if = "Option::is_none")]
    pub quote_fields: Option<String>,

    /// 行分隔符。默认值为`\n` 。
    ///
    /// 将输出结果中的记录分隔为不同行的字符，默认通过`\n`进行分隔。您可以指定任意8进制字符，如逗号、分号、Tab 等。
    /// 该参数最多支持2个字节，即您可以输入`\r\n`这类格式的分隔符。
    #[builder(into)]
    #[serde(rename = "RecordDelimiter", skip_serializing_if = "Option::is_none")]
    pub record_delimiter: Option<String>,

    /// 列分隔符。默认值为`,` 。
    ///
    /// 将输出结果中的每一行进行分列的字符，默认通过`,`进行分隔。您可以指定任意8进制字符，该参数最多支持1个字节。
    #[builder(into)]
    #[serde(rename = "FieldDelimiter", skip_serializing_if = "Option::is_none")]
    pub field_delimiter: Option<String>,

    /// 引用字符。默认值为`"` 。
    ///
    /// 如果输出结果中存在包含分隔符的字符串，可以使用 QuoteCharacter 进行转义，保证该字符串不会在后续分析中被切割。
    /// 如输出结果中存在`a,b`这个字符串，双引号`"`可以避免这一字符串被分隔成`a`和`b`两个字符，COS Select 将会将其转为`"a, b"`写入文件。
    #[builder(into)]
    #[serde(rename = "QuoteCharacter", skip_serializing_if = "Option::is_none")]
    pub quote_character: Option<String>,

    /// 引用转义字符。默认值为`"`。
    ///
    /// 如果您即将输出的字符串中已经存在`"`，那您需要使用`"`进行转义以保证该字符串可以正常转义。
    /// 如您的字符串`" a , b"` 将会在写入文件时被转换为`""" a , b """`。
    #[builder(into)]
    #[serde(
        rename = "QuoteEscapeCharacter",
        skip_serializing_if = "Option::is_none"
    )]
    /// 转义字符
    pub quote_escape_character: Option<String>,
}

/// JSON 输出格式参数
#[derive(Debug, Clone, Default, Builder, Serialize)]
pub struct SelectJsonOutput {
    /// 行分隔符。默认值为`\n` 。
    ///
    /// 将输出结果中的记录分隔为不同行的字符，默认通过`\n`进行分隔。您可以指定任意8进制字符，如逗号、分号、Tab 等。
    /// 该参数最多支持2个字节，即您可以输入`\r\n`这类格式的分隔符。
    #[builder(into)]
    #[serde(rename = "RecordDelimiter", skip_serializing_if = "Option::is_none")]
    pub record_delimiter: Option<String>,
}

/// 请求进度配置
#[derive(Debug, Clone, Builder, Serialize)]
pub struct SelectRequestProgress {
    /// 是否启用进度回报
    #[serde(rename = "Enabled", serialize_with = "serialize_bool_upper")]
    pub enabled: bool,
}

fn serialize_bool_upper<S: Serializer>(v: &bool, s: S) -> Result<S::Ok, S::Error> {
    s.serialize_str(if *v { "TRUE" } else { "FALSE" })
}

fn serialize_opt_bool_upper<S: Serializer>(v: &Option<bool>, s: S) -> Result<S::Ok, S::Error> {
    match v {
        Some(b) => serialize_bool_upper(b, s),
        None => s.serialize_none(),
    }
}

/// SELECT 查询进度
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Deserialize)]
#[serde(rename = "Progress")]
pub struct SelectProgress {
    /// 已扫描字节数
    #[serde(rename = "BytesScanned", default)]
    pub bytes_scanned: u64,
    /// 已处理字节数
    #[serde(rename = "BytesProcessed", default)]
    pub bytes_processed: u64,
    /// 已返回字节数
    #[serde(rename = "BytesReturned", default)]
    pub bytes_returned: u64,
}

/// SELECT 查询统计
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Deserialize)]
#[serde(rename = "Stats")]
pub struct SelectStats {
    /// 已扫描字节数
    #[serde(rename = "BytesScanned", default)]
    pub bytes_scanned: u64,
    /// 已处理字节数
    #[serde(rename = "BytesProcessed", default)]
    pub bytes_processed: u64,
    /// 已返回字节数
    #[serde(rename = "BytesReturned", default)]
    pub bytes_returned: u64,
}

/// SELECT Object Content 解析后的结果（聚合全部事件）
#[derive(Debug, Clone, Default)]
pub struct SelectObjectContentResult {
    /// 所有 Records 事件拼接后的检索结果
    pub payload: Bytes,
    /// 查询过程中收到的进度事件
    pub progress: Vec<SelectProgress>,
    /// 查询结束后的统计信息
    pub stats: Option<SelectStats>,
}

/// SELECT 事件流中的单条业务事件
///
/// Cont（保活）帧会被解码器静默跳过，不会出现在此枚举中。
#[derive(Debug, Clone)]
pub enum SelectObjectContentEvent {
    /// 检索结果数据（可能是多行或部分行，需由调用方自行拼接）
    Records(Bytes),
    /// 周期性查询进度
    Progress(SelectProgress),
    /// 查询统计（通常出现在 End 之前）
    Stats(SelectStats),
    /// 查询正常结束
    End,
}

/// COS Select 事件流（边读边解析）
///
/// 由 [`ObjectService::select_stream`](crate::object::ObjectService::select_stream) 返回。
///
/// 实现 [`Stream`]，`Item = CosResult<SelectObjectContentEvent>`：
/// * 成功时依次产出 Records / Progress / Stats / End
/// * Cont（保活）帧不会出现在流中
/// * 协议错误、CRC 失败或服务端 Select 错误以 `Err` 形式返回，之后流结束
///
/// 小结果或不需要增量处理时，可使用 [`collect_result`](Self::collect_result)
/// 或 [`ObjectService::select`](crate::object::ObjectService::select) 一次取回聚合结果。
pub struct SelectObjectContentStream {
    body: Pin<Box<dyn Stream<Item = Result<Bytes, reqwest::Error>> + Send>>,
    decoder: SelectFrameDecoder,
    done: bool,
}

impl std::fmt::Debug for SelectObjectContentStream {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SelectObjectContentStream")
            .field("done", &self.done)
            .field("buffered", &self.decoder.buf.len())
            .field("seen_end", &self.decoder.seen_end)
            .finish_non_exhaustive()
    }
}

impl SelectObjectContentStream {
    pub(crate) fn new(
        body: impl Stream<Item = Result<Bytes, reqwest::Error>> + Send + 'static,
    ) -> Self {
        Self {
            body: Box::pin(body),
            decoder: SelectFrameDecoder::new(),
            done: false,
        }
    }

    /// 消费本流并聚合为 [`SelectObjectContentResult`]
    ///
    /// 拼接全部 Records，收集 Progress，保留最后一次 Stats。
    /// 等价于 [`ObjectService::select`](crate::object::ObjectService::select) 的结果部分。
    pub async fn collect_result(mut self) -> CosResult<SelectObjectContentResult>
    where
        Self: Unpin,
    {
        use futures_util::StreamExt;

        let mut payload = Vec::new();
        let mut progress = Vec::new();
        let mut stats = None;

        while let Some(item) = self.next().await {
            match item? {
                SelectObjectContentEvent::Records(chunk) => payload.extend_from_slice(&chunk),
                SelectObjectContentEvent::Progress(p) => progress.push(p),
                SelectObjectContentEvent::Stats(s) => stats = Some(s),
                SelectObjectContentEvent::End => break,
            }
        }

        Ok(SelectObjectContentResult {
            payload: Bytes::from(payload),
            progress,
            stats,
        })
    }
}

impl Stream for SelectObjectContentStream {
    type Item = CosResult<SelectObjectContentEvent>;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let this = self.get_mut();
        if this.done {
            return Poll::Ready(None);
        }

        loop {
            match this.decoder.try_next() {
                Ok(DecodePoll::Event(ev)) => {
                    if matches!(ev, SelectObjectContentEvent::End) {
                        this.done = true;
                    }
                    return Poll::Ready(Some(Ok(ev)));
                }
                Ok(DecodePoll::NeedMore) => {}
                Err(e) => {
                    this.done = true;
                    return Poll::Ready(Some(Err(e)));
                }
            }

            match Pin::new(&mut this.body).poll_next(cx) {
                Poll::Ready(Some(Ok(chunk))) => {
                    this.decoder.push(chunk);
                }
                Poll::Ready(Some(Err(e))) => {
                    this.done = true;
                    return Poll::Ready(Some(Err(CosError::Http(e))));
                }
                Poll::Ready(None) => {
                    this.done = true;
                    return match this.decoder.finish_eof() {
                        Ok(()) => Poll::Ready(None),
                        Err(e) => Poll::Ready(Some(Err(e))),
                    };
                }
                Poll::Pending => return Poll::Pending,
            }
        }
    }
}

/// 帧解码结果
enum DecodePoll {
    NeedMore,
    Event(SelectObjectContentEvent),
}

/// COS Select 事件流帧解码器（增量缓冲）
#[derive(Debug, Default)]
struct SelectFrameDecoder {
    buf: BytesMut,
    seen_end: bool,
}

impl SelectFrameDecoder {
    fn new() -> Self {
        Self::default()
    }

    fn push(&mut self, chunk: impl AsRef<[u8]>) {
        self.buf.extend_from_slice(chunk.as_ref());
    }

    /// 尝试解码下一条业务事件；Cont 帧会被跳过。
    ///
    /// - [`DecodePoll::NeedMore`]：缓冲不足，需继续喂数据
    /// - [`DecodePoll::Event`]：得到一条事件
    fn try_next(&mut self) -> CosResult<DecodePoll> {
        if self.seen_end {
            return Ok(DecodePoll::NeedMore);
        }

        loop {
            match self.try_decode_message()? {
                None => return Ok(DecodePoll::NeedMore),
                Some(None) => continue, // Cont
                Some(Some(ev)) => {
                    if matches!(ev, SelectObjectContentEvent::End) {
                        self.seen_end = true;
                    }
                    return Ok(DecodePoll::Event(ev));
                }
            }
        }
    }

    /// `Ok(None)` = 需要更多字节；`Ok(Some(None))` = Cont；`Ok(Some(Some(ev)))` = 业务事件
    fn try_decode_message(&mut self) -> CosResult<Option<Option<SelectObjectContentEvent>>> {
        if self.buf.len() < 12 {
            return Ok(None);
        }

        let total_len = u32::from_be_bytes(self.buf[0..4].try_into().unwrap()) as usize;
        let headers_len = u32::from_be_bytes(self.buf[4..8].try_into().unwrap()) as usize;
        let prelude_crc = u32::from_be_bytes(self.buf[8..12].try_into().unwrap());
        let actual_prelude_crc = cal_crc32(&self.buf[0..8]);
        if actual_prelude_crc != prelude_crc {
            return Err(CosError::Crc32Mismatch {
                expected: prelude_crc,
                actual: actual_prelude_crc,
            });
        }

        if total_len < 16 {
            return Err(CosError::Internal(format!(
                "select event stream invalid total length: {total_len}"
            )));
        }
        if self.buf.len() < total_len {
            return Ok(None);
        }

        let message = self.buf.split_to(total_len).freeze();
        let message_crc = u32::from_be_bytes(message[total_len - 4..].try_into().unwrap());
        let actual_message_crc = cal_crc32(&message[..total_len - 4]);
        if actual_message_crc != message_crc {
            return Err(CosError::Crc32Mismatch {
                expected: message_crc,
                actual: actual_message_crc,
            });
        }

        let headers_end = 12 + headers_len;
        if headers_end + 4 > total_len {
            return Err(CosError::Internal(
                "select event stream header length overflows message".into(),
            ));
        }

        let headers = parse_headers(&message[12..headers_end])?;
        let payload = message.slice(headers_end..total_len - 4);
        message_to_event(&headers, payload).map(Some)
    }

    /// HTTP body EOF 后调用：缓冲必须为空，且必须已经见过 End
    fn finish_eof(&self) -> CosResult<()> {
        if !self.buf.is_empty() {
            return Err(CosError::Internal(format!(
                "select event stream truncated: {} leftover bytes",
                self.buf.len()
            )));
        }
        if !self.seen_end {
            return Err(CosError::Internal(
                "select event stream ended without End message".into(),
            ));
        }
        Ok(())
    }
}

/// 将单帧 headers + payload 转为业务事件；Cont 返回 `Ok(None)`
fn message_to_event(
    headers: &HashMap<String, String>,
    payload: Bytes,
) -> CosResult<Option<SelectObjectContentEvent>> {
    let message_type = headers
        .get(":message-type")
        .map(String::as_str)
        .unwrap_or("");
    match message_type {
        "error" => Err(CosError::Select {
            code: headers
                .get(":error-code")
                .cloned()
                .unwrap_or_else(|| "Unknown".into()),
            message: headers.get(":error-message").cloned().unwrap_or_default(),
        }),
        "event" => match headers.get(":event-type").map(String::as_str) {
            Some("Records") => Ok(Some(SelectObjectContentEvent::Records(payload))),
            Some("Cont") => Ok(None),
            Some("Progress") => Ok(Some(SelectObjectContentEvent::Progress(
                quick_xml::de::from_reader(payload.as_ref())?,
            ))),
            Some("Stats") => Ok(Some(SelectObjectContentEvent::Stats(
                quick_xml::de::from_reader(payload.as_ref())?,
            ))),
            Some("End") => Ok(Some(SelectObjectContentEvent::End)),
            Some(other) => Err(CosError::Internal(format!(
                "unknown select event-type: {other}"
            ))),
            None => Err(CosError::Internal(
                "select event missing :event-type header".into(),
            )),
        },
        other => Err(CosError::Internal(format!(
            "unknown select message-type: {other}"
        ))),
    }
}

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

}

/// 解析完整响应体（单元测试辅助）
#[cfg(test)]
fn parse_select_event_stream(body: &[u8]) -> CosResult<SelectObjectContentResult> {
    let mut decoder = SelectFrameDecoder::new();
    decoder.push(body);

    let mut payload = Vec::new();
    let mut progress = Vec::new();
    let mut stats = None;

    loop {
        match decoder.try_next()? {
            DecodePoll::NeedMore => break,
            DecodePoll::Event(SelectObjectContentEvent::Records(chunk)) => {
                payload.extend_from_slice(&chunk);
            }
            DecodePoll::Event(SelectObjectContentEvent::Progress(p)) => progress.push(p),
            DecodePoll::Event(SelectObjectContentEvent::Stats(s)) => stats = Some(s),
            DecodePoll::Event(SelectObjectContentEvent::End) => break,
        }
    }

    decoder.finish_eof()?;
    Ok(SelectObjectContentResult {
        payload: Bytes::from(payload),
        progress,
        stats,
    })
}

fn parse_headers(mut data: &[u8]) -> CosResult<HashMap<String, String>> {
    let mut headers = HashMap::new();
    while !data.is_empty() {
        let name_len = data[0] as usize;
        data = &data[1..];
        if data.len() < name_len + 3 {
            return Err(CosError::Internal(
                "select header truncated while reading name".into(),
            ));
        }
        let name = std::str::from_utf8(&data[..name_len])
            .map_err(|e| CosError::Internal(format!("invalid select header name: {e}")))?
            .to_string();
        data = &data[name_len..];

        // value type (1 byte, fixed 7) + value length (2 bytes BE)
        let value_len = u16::from_be_bytes(data[1..3].try_into().unwrap()) as usize;
        data = &data[3..];
        if data.len() < value_len {
            return Err(CosError::Internal(
                "select header truncated while reading value".into(),
            ));
        }
        let value = std::str::from_utf8(&data[..value_len])
            .map_err(|e| CosError::Internal(format!("invalid select header value: {e}")))?
            .to_string();
        data = &data[value_len..];
        headers.insert(name, value);
    }
    Ok(headers)
}

/// 构造一条 Select 事件流消息（仅用于测试）
#[cfg(test)]
pub(crate) fn build_select_message(headers: &[(&str, &str)], payload: &[u8]) -> Vec<u8> {
    let mut header_bytes = Vec::new();
    for (name, value) in headers {
        header_bytes.push(name.len() as u8);
        header_bytes.extend_from_slice(name.as_bytes());
        header_bytes.push(7); // string type
        header_bytes.extend_from_slice(&(value.len() as u16).to_be_bytes());
        header_bytes.extend_from_slice(value.as_bytes());
    }

    let total_len = 12 + header_bytes.len() + payload.len() + 4;
    let mut msg = Vec::with_capacity(total_len);
    msg.extend_from_slice(&(total_len as u32).to_be_bytes());
    msg.extend_from_slice(&(header_bytes.len() as u32).to_be_bytes());
    let prelude_crc = cal_crc32(&msg);
    msg.extend_from_slice(&prelude_crc.to_be_bytes());
    msg.extend_from_slice(&header_bytes);
    msg.extend_from_slice(payload);
    let message_crc = cal_crc32(&msg);
    msg.extend_from_slice(&message_crc.to_be_bytes());
    msg
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_select_request_csv_xml() -> CosResult<()> {
        let req = SelectObjectContentRequest::builder()
            .expression("Select * from COSObject")
            .input_serialization(
                SelectInputSerialization::builder()
                    .compression_type("NONE")
                    .csv(
                        SelectCsvInput::builder()
                            .file_header_info("IGNORE")
                            .record_delimiter("\n")
                            .field_delimiter(",")
                            .quote_character("\"")
                            .quote_escape_character("\"")
                            .comments("#")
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
                            .quote_character("\"")
                            .quote_escape_character("\"")
                            .build(),
                    )
                    .build(),
            )
            .request_progress(SelectRequestProgress::builder().enabled(false).build())
            .build();

        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.contains("<Expression>Select * from COSObject</Expression>"));
        assert!(xml.contains("<ExpressionType>SQL</ExpressionType>"));
        assert!(xml.contains("<CompressionType>NONE</CompressionType>"));
        assert!(xml.contains("<FileHeaderInfo>IGNORE</FileHeaderInfo>"));
        assert!(xml.contains("<QuoteFields>ASNEEDED</QuoteFields>"));
        assert!(xml.contains("<Enabled>FALSE</Enabled>"));
        Ok(())
    }

    #[test]
    fn test_select_request_json_xml() -> CosResult<()> {
        let req = SelectObjectContentRequest::builder()
            .expression("Select * from COSObject")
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
            .build();
        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.contains("<JSON><Type>DOCUMENT</Type></JSON>"));
        assert!(xml.contains("<OutputSerialization><JSON>"));
        Ok(())
    }

    #[test]
    fn test_parse_select_event_stream() -> CosResult<()> {
        let mut body = Vec::new();
        body.extend(build_select_message(
            &[
                (":message-type", "event"),
                (":event-type", "Records"),
                (":content-type", "text/csv"),
            ],
            b"a,1\nb,2\n",
        ));
        body.extend(build_select_message(
            &[(":message-type", "event"), (":event-type", "Cont")],
            b"",
        ));
        body.extend(build_select_message(
            &[
                (":message-type", "event"),
                (":event-type", "Stats"),
                (":content-type", "application/xml"),
            ],
            br#"<Stats><BytesScanned>10</BytesScanned><BytesProcessed>10</BytesProcessed><BytesReturned>8</BytesReturned></Stats>"#,
        ));
        body.extend(build_select_message(
            &[(":message-type", "event"), (":event-type", "End")],
            b"",
        ));

        let result = parse_select_event_stream(&body)?;
        assert_eq!(result.payload.as_ref(), b"a,1\nb,2\n");
        assert_eq!(
            result.stats,
            Some(SelectStats {
                bytes_scanned: 10,
                bytes_processed: 10,
                bytes_returned: 8,
            })
        );
        Ok(())
    }

    #[test]
    fn test_parse_select_error_frame() {
        let body = build_select_message(
            &[
                (":message-type", "error"),
                (":error-code", "SQLParsingError"),
                (":error-message", "bad sql"),
            ],
            b"",
        );
        let err = parse_select_event_stream(&body).unwrap_err();
        match err {
            CosError::Select { code, message } => {
                assert_eq!(code, "SQLParsingError");
                assert_eq!(message, "bad sql");
            }
            other => panic!("unexpected error: {other:?}"),
        }
    }

    #[test]
    fn test_decoder_across_chunks() -> CosResult<()> {
        let mut body = Vec::new();
        body.extend(build_select_message(
            &[
                (":message-type", "event"),
                (":event-type", "Records"),
                (":content-type", "text/csv"),
            ],
            b"hello",
        ));
        body.extend(build_select_message(
            &[
                (":message-type", "event"),
                (":event-type", "Progress"),
                (":content-type", "application/xml"),
            ],
            br#"<Progress><BytesScanned>1</BytesScanned><BytesProcessed>2</BytesProcessed><BytesReturned>3</BytesReturned></Progress>"#,
        ));
        body.extend(build_select_message(
            &[(":message-type", "event"), (":event-type", "End")],
            b"",
        ));

        let mut decoder = SelectFrameDecoder::new();
        let mut events = Vec::new();
        for chunk in body.chunks(7) {
            decoder.push(chunk);
            loop {
                match decoder.try_next()? {
                    DecodePoll::NeedMore => break,
                    DecodePoll::Event(ev) => events.push(ev),
                }
            }
        }
        decoder.finish_eof()?;

        assert_eq!(events.len(), 3);
        match &events[0] {
            SelectObjectContentEvent::Records(b) => assert_eq!(b.as_ref(), b"hello"),
            other => panic!("expected Records, got {other:?}"),
        }
        match &events[1] {
            SelectObjectContentEvent::Progress(p) => {
                assert_eq!(p.bytes_scanned, 1);
                assert_eq!(p.bytes_processed, 2);
                assert_eq!(p.bytes_returned, 3);
            }
            other => panic!("expected Progress, got {other:?}"),
        }
        assert!(matches!(events[2], SelectObjectContentEvent::End));
        Ok(())
    }

    #[test]
    fn test_decoder_eof_without_end() {
        let mut decoder = SelectFrameDecoder::new();
        decoder.push(build_select_message(
            &[
                (":message-type", "event"),
                (":event-type", "Records"),
                (":content-type", "text/csv"),
            ],
            b"x",
        ));
        assert!(matches!(
            decoder.try_next().unwrap(),
            DecodePoll::Event(SelectObjectContentEvent::Records(_))
        ));
        assert!(matches!(decoder.try_next().unwrap(), DecodePoll::NeedMore));
        let err = decoder.finish_eof().unwrap_err();
        assert!(matches!(err, CosError::Internal(_)));
    }
}
