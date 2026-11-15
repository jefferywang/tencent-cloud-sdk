//! SELECT Object Content 事件流与帧解码

use std::{
    collections::HashMap,
    pin::Pin,
    task::{Context, Poll},
};

use bytes::{Bytes, BytesMut};
use futures_util::Stream;

use super::{SelectObjectContentEvent, SelectObjectContentResult};
use crate::{CosError, CosResult, helper::cal_crc32};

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
pub(super) enum DecodePoll {
    NeedMore,
    Event(SelectObjectContentEvent),
}

/// COS Select 事件流帧解码器（增量缓冲）
#[derive(Debug, Default)]
pub(super) struct SelectFrameDecoder {
    buf: BytesMut,
    seen_end: bool,
}

impl SelectFrameDecoder {
    pub(super) fn new() -> Self {
        Self::default()
    }

    pub(super) fn push(&mut self, chunk: impl AsRef<[u8]>) {
        self.buf.extend_from_slice(chunk.as_ref());
    }

    /// 尝试解码下一条业务事件；Cont 帧会被跳过。
    ///
    /// - [`DecodePoll::NeedMore`]：缓冲不足，需继续喂数据
    /// - [`DecodePoll::Event`]：得到一条事件
    pub(super) fn try_next(&mut self) -> CosResult<DecodePoll> {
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
    pub(super) fn finish_eof(&self) -> CosResult<()> {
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
