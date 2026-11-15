//! SELECT Object Content
//!
//! 官方文档：<https://cloud.tencent.com/document/product/436/37641>

mod api;
mod stream;
mod types;

pub use stream::*;
pub use types::*;

#[cfg(test)]
use crate::{CosResult, helper::cal_crc32};
#[cfg(test)]
use bytes::Bytes;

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
    use crate::CosError;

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
