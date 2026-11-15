//! SELECT Object Content 请求 / 响应类型
//!
//! 官方文档：<https://cloud.tencent.com/document/product/436/37641>

use bon::Builder;
use bytes::Bytes;
use serde::{Serialize, Serializer};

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
