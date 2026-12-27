//! 日志检索、上传、下载、修改及删除相关接口。

use tencent_cloud_common::{RawBody, SdkRequest, SdkResponse, SdkResult};

use crate::{API_VERSION, Client, SERVICE_NAME, new_sdk_request};

impl Client {
    /// 检索分析日志（SearchLog）。
    ///
    /// 获取后续更多原始日志时，把响应中的 `context` 填入下一次请求，且不要修改其他参数。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/56447>
    pub async fn search_log(
        &self,
        request: crate::SearchLogRequest,
    ) -> SdkResult<SdkResponse<crate::SearchLogResponse>> {
        let req = new_sdk_request("SearchLog", request);
        self.execute(req).await
    }

    /// 构建日志数量直方图（DescribeLogHistogram）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/71726>
    pub async fn describe_log_histogram(
        &self,
        request: crate::DescribeLogHistogramRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeLogHistogramResponse>> {
        let req = new_sdk_request("DescribeLogHistogram", request);
        self.execute(req).await
    }

    /// 搜索日志上下文附近的内容（DescribeLogContext）。
    ///
    /// 部分日志采集方式不支持本接口。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/56448>
    pub async fn describe_log_context(
        &self,
        request: crate::DescribeLogContextRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeLogContextResponse>> {
        let req = new_sdk_request("DescribeLogContext", request);
        self.execute(req).await
    }

    /// 上传日志，将日志写入到指定的日志主题（UploadLog）。
    ///
    /// 本接口的请求体是 protobuf 二进制流，以 `application/octet-stream` 发送。
    /// 用 [`crate::UploadLogRequest::new`] 传入日志组即可，SDK 按官方 `cls.proto` 编码。
    ///
    /// 上传不具备幂等性，SDK 默认不会在网络失败或 5xx 时自动重试，重试可能造成日志重复。
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/59470>
    pub async fn upload_log(&self, request: crate::UploadLogRequest) -> SdkResult<SdkResponse<()>> {
        let req = upload_log_request(request);
        self.execute_no_data(req).await
    }

    /// 创建日志下载任务（CreateExport）。
    ///
    /// 本接口仅创建下载任务，下载地址需调用 [`Client::describe_exports`] 获取，见返回的 `cos_path` 字段。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/56451>
    pub async fn create_export(
        &self,
        request: crate::CreateExportRequest,
    ) -> SdkResult<SdkResponse<crate::CreateExportResponse>> {
        let req = new_sdk_request("CreateExport", request);
        self.execute(req).await
    }

    /// 删除日志下载任务（DeleteExport）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/56450>
    pub async fn delete_export(
        &self,
        request: crate::DeleteExportRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteExport", request);
        self.execute_no_data(req).await
    }

    /// 获取日志下载任务列表（DescribeExports）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/56449>
    pub async fn describe_exports(
        &self,
        request: crate::DescribeExportsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeExportsResponse>> {
        let req = new_sdk_request("DescribeExports", request);
        self.execute(req).await
    }

    /// 获取时序 label values 列表（GetMetricLabelValues）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/126717>
    pub async fn get_metric_label_values(
        &self,
        request: crate::GetMetricLabelValuesRequest,
    ) -> SdkResult<SdkResponse<crate::GetMetricLabelValuesResponse>> {
        let req = new_sdk_request("GetMetricLabelValues", request);
        self.execute(req).await
    }

    /// 删除符合检索条件的日志（DeleteLog）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/135612>
    pub async fn delete_log(
        &self,
        request: crate::DeleteLogRequest,
    ) -> SdkResult<SdkResponse<crate::DeleteLogResponse>> {
        let req = new_sdk_request("DeleteLog", request);
        self.execute(req).await
    }

    /// 修改符合检索条件的日志（ModifyLog）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/135611>
    pub async fn modify_log(
        &self,
        request: crate::ModifyLogRequest,
    ) -> SdkResult<SdkResponse<crate::ModifyLogResponse>> {
        let req = new_sdk_request("ModifyLog", request);
        self.execute(req).await
    }
}

fn upload_log_request(request: crate::UploadLogRequest) -> SdkRequest<()> {
    let mut body = RawBody::new("application/octet-stream", request.data)
        .with_header("X-CLS-TopicId", request.topic_id);
    if let Some(compress_type) = request.compress_type {
        body = body.with_header("X-CLS-CompressType", compress_type);
    }
    SdkRequest::builder()
        .service(SERVICE_NAME)
        .action("UploadLog")
        .version(API_VERSION)
        .raw_body(body)
        .build()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Log, LogContent, LogGroup, LogGroupList, UploadLogRequest};

    #[test]
    fn upload_log_sends_protobuf_with_topic_header() {
        let groups = LogGroupList::new(vec![
            LogGroup::builder()
                .logs(vec![
                    Log::builder()
                        .time(1)
                        .contents(vec![LogContent::new("k", "v")])
                        .build(),
                ])
                .build(),
        ]);
        let req = upload_log_request(UploadLogRequest::new("topic-1", &groups));
        assert_eq!(req.action(), "UploadLog");
        assert_eq!(req.version(), "2020-10-16");
        assert!(!*req.retryable());

        let body = req.raw_body().as_ref().expect("raw body");
        assert_eq!(body.content_type(), "application/octet-stream");
        assert_eq!(body.data(), groups.encode());
        assert_eq!(
            body.headers(),
            [("X-CLS-TopicId".to_string(), "topic-1".to_string())]
        );
    }

    #[test]
    fn compressed_upload_adds_compress_type_header() {
        let req = upload_log_request(UploadLogRequest::compressed("topic-1", "lz4", [1u8, 2]));
        let body = req.raw_body().as_ref().expect("raw body");
        assert_eq!(body.data(), [1, 2]);
        assert_eq!(
            body.headers()[1],
            ("X-CLS-CompressType".to_string(), "lz4".to_string())
        );
    }
}
