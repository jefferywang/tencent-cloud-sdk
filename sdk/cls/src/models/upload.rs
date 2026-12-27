//! 上传日志（UploadLog）的请求与 protobuf 编码。
//!
//! 字段编号与类型来自官方文档中的 `cls.proto`：
//! <https://cloud.tencent.com/document/product/614/59470>

use bon::Builder;

/// `UploadLog` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/59470>
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct UploadLogRequest {
    /// 日志主题 ID，写入请求头 `X-CLS-TopicId`。通过 `DescribeTopics` 获取。
    pub topic_id: String,
    /// 压缩方法，写入请求头 `X-CLS-CompressType`。目前支持 `lz4`、`zstd`；`None` 表示不压缩。
    pub compress_type: Option<String>,
    /// 请求体：[`LogGroupList`] 的 protobuf 编码，或其压缩后的内容。
    pub data: Vec<u8>,
}

impl UploadLogRequest {
    /// 以不压缩的方式上传日志组。建议日志组数量不要超过 5 个。
    ///
    /// ```
    /// use tencent_cloud_cls::{Log, LogContent, LogGroup, LogGroupList, UploadLogRequest};
    ///
    /// let log = Log::builder()
    ///     .time(1_700_000_000_000)
    ///     .contents(vec![LogContent::new("level", "info")])
    ///     .build();
    /// let group = LogGroup::builder().logs(vec![log]).source("10.0.0.1").build();
    /// let request = UploadLogRequest::new("topic-id", &LogGroupList::new(vec![group]));
    /// assert!(request.compress_type.is_none());
    /// ```
    pub fn new(topic_id: impl Into<String>, log_group_list: &LogGroupList) -> Self {
        Self {
            topic_id: topic_id.into(),
            compress_type: None,
            data: log_group_list.encode(),
        }
    }

    /// 上传已经压缩好的内容。
    ///
    /// SDK 不内置压缩算法。`data` 应为 [`LogGroupList::encode`] 的结果经 `compress_type` 指定的算法压缩后的字节，
    /// `compress_type` 目前支持 `lz4`、`zstd`。
    pub fn compressed(
        topic_id: impl Into<String>,
        compress_type: impl Into<String>,
        data: impl Into<Vec<u8>>,
    ) -> Self {
        Self {
            topic_id: topic_id.into(),
            compress_type: Some(compress_type.into()),
            data: data.into(),
        }
    }
}

/// 日志组列表
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/59470>
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct LogGroupList {
    /// 日志组列表，建议数量不要超过 5 个。
    pub log_group_list: Vec<LogGroup>,
}

/// 日志组
///
/// 一个日志组中的日志条数不能超过 10000，所有 `value` 总和不能超过 5MB。
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/59470>
#[derive(Debug, Clone, Default, PartialEq, Eq, Builder)]
#[non_exhaustive]
pub struct LogGroup {
    /// 日志数组，一个 [`Log`] 表示一条日志。
    pub logs: Vec<Log>,
    /// 日志组的唯一 ID，需要使用上下文功能时传入。格式：`{上下文ID}-{LogGroupID}`。
    ///
    /// - 上下文 ID：唯一标识一个上下文（连续滚动的一系列日志文件，或需要保序的一系列日志），16 进制 64 位整型字符串
    /// - LogGroupID：连续递增的一串整型，16 进制 64 位整型字符串
    ///
    /// 样例：`102700A66102516A-59F59`。
    #[builder(into)]
    pub context_flow: Option<String>,
    /// 日志文件名。
    #[builder(into)]
    pub filename: Option<String>,
    /// 日志来源，一般使用机器 IP 作为标识。
    #[builder(into)]
    pub source: Option<String>,
    /// 日志的标签列表。
    #[builder(default)]
    pub log_tags: Vec<LogTag>,
}

/// 一条日志
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/59470>
#[derive(Debug, Clone, Default, PartialEq, Eq, Builder)]
#[non_exhaustive]
pub struct Log {
    /// 日志时间（Unix 格式时间戳），支持秒、毫秒、微秒，建议采用毫秒。
    pub time: i64,
    /// key-value 格式的日志内容，表示一条日志里的多个 key-value 组合。
    #[builder(default)]
    pub contents: Vec<LogContent>,
}

/// 日志字段
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/59470>
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct LogContent {
    /// 字段的 key，不能以 `_` 开头。
    pub key: String,
    /// 字段的 value，不能超过 1MB。
    pub value: String,
}

/// 日志标签
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/59470>
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct LogTag {
    /// 自定义的标签 key。
    pub key: String,
    /// 自定义的标签 key 对应的 value 值。
    pub value: String,
}

impl LogContent {
    /// 创建日志字段。
    pub fn new(key: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            value: value.into(),
        }
    }
}

impl LogTag {
    /// 创建日志标签。
    pub fn new(key: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            value: value.into(),
        }
    }
}

impl LogGroupList {
    /// 用日志组创建列表。
    pub fn new(log_group_list: Vec<LogGroup>) -> Self {
        Self { log_group_list }
    }

    /// 按官方 `cls.proto` 编码为 protobuf 二进制流。
    pub fn encode(&self) -> Vec<u8> {
        let mut buf = Vec::new();
        for group in &self.log_group_list {
            put_bytes(&mut buf, 1, &group.encode());
        }
        buf
    }
}

impl LogGroup {
    fn encode(&self) -> Vec<u8> {
        let mut buf = Vec::new();
        for log in &self.logs {
            put_bytes(&mut buf, 1, &log.encode());
        }
        if let Some(v) = &self.context_flow {
            put_bytes(&mut buf, 2, v.as_bytes());
        }
        if let Some(v) = &self.filename {
            put_bytes(&mut buf, 3, v.as_bytes());
        }
        if let Some(v) = &self.source {
            put_bytes(&mut buf, 4, v.as_bytes());
        }
        for tag in &self.log_tags {
            put_bytes(&mut buf, 5, &encode_pair(&tag.key, &tag.value));
        }
        buf
    }
}

impl Log {
    fn encode(&self) -> Vec<u8> {
        let mut buf = Vec::new();
        // 字段 1，varint。负数按 protobuf int64 规则用 64 位补码编码。
        put_varint(&mut buf, 1 << 3);
        put_varint(&mut buf, self.time as u64);
        for content in &self.contents {
            put_bytes(&mut buf, 2, &encode_pair(&content.key, &content.value));
        }
        buf
    }
}

fn encode_pair(key: &str, value: &str) -> Vec<u8> {
    let mut buf = Vec::with_capacity(key.len() + value.len() + 8);
    put_bytes(&mut buf, 1, key.as_bytes());
    put_bytes(&mut buf, 2, value.as_bytes());
    buf
}

/// 写入长度分隔（wire type 2）字段。
fn put_bytes(buf: &mut Vec<u8>, field: u64, bytes: &[u8]) {
    put_varint(buf, (field << 3) | 2);
    put_varint(buf, bytes.len() as u64);
    buf.extend_from_slice(bytes);
}

fn put_varint(buf: &mut Vec<u8>, mut value: u64) {
    while value >= 0x80 {
        buf.push(value as u8 | 0x80);
        value >>= 7;
    }
    buf.push(value as u8);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_log_group_list_by_official_proto() {
        let list = LogGroupList::new(vec![
            LogGroup::builder()
                .logs(vec![
                    Log::builder()
                        .time(300)
                        .contents(vec![LogContent::new("k", "v")])
                        .build(),
                ])
                .context_flow("c")
                .filename("f")
                .source("s")
                .log_tags(vec![LogTag::new("t", "")])
                .build(),
        ]);
        assert_eq!(
            list.encode(),
            [
                0x0a, 0x1d, // logGroupList，长度 29
                0x0a, 0x0b, // logs，长度 11
                0x08, 0xac, 0x02, // time = 300
                0x12, 0x06, 0x0a, 0x01, b'k', 0x12, 0x01, b'v', // contents
                0x12, 0x01, b'c', // contextFlow
                0x1a, 0x01, b'f', // filename
                0x22, 0x01, b's', // source
                0x2a, 0x05, 0x0a, 0x01, b't', 0x12, 0x00, // logTags，空 value 也要写出
            ]
        );
    }

    #[test]
    fn varint_handles_multi_byte_length() {
        let mut buf = Vec::new();
        put_bytes(&mut buf, 1, &[0u8; 200]);
        assert_eq!(&buf[..3], &[0x0a, 0xc8, 0x01]);
        assert_eq!(buf.len(), 203);
    }
}
