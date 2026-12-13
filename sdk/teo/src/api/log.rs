//! 日志服务相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/1552/80731>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// CreateCLSIndex 针对指定实时日志投递任务（task-id），在对应的腾讯云 CLS 日志主题中创建投递日志字段对应的键值索引。如果您在腾讯云 CLS
    /// 已经创建索引，本接口将采用合并的方式追加索引。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/104113>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn create_cls_index(
        &self,
        request: crate::CreateCLSIndexRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("CreateCLSIndex", request);
        self.execute_no_data(req).await
    }

    /// CreateLogAnalysisDownloadTask 本接口用以创建日志分析下载任务，创建完成后可通过 DescribeLogAnalysisDownloadTasks
    /// 接口查询下载任务。 注意： 1.单次最多支持下载 5000万条日志。 2.日志文件将保留 3 天。 3.同时存在多个任务时将按照任务创建时间依次处理。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/134164>
    pub async fn create_log_analysis_download_task(
        &self,
        request: crate::CreateLogAnalysisDownloadTaskRequest,
    ) -> SdkResult<SdkResponse<crate::CreateLogAnalysisDownloadTaskResponse>> {
        let req = new_sdk_request("CreateLogAnalysisDownloadTask", request);
        self.execute(req).await
    }

    /// CreateRealtimeLogDeliveryTask 本接口用于创建实时日志投递任务。 **限制规则** 同一实体（七层域名、四层代理实例、边缘函数实例）在同一 `LogType` +
    /// `Area` 组合下，每种 `TaskType` 仅允许创建一个任务。不同 `LogType` 的互斥规则如下： | LogType | 互斥的 TaskType | | --- | ---
    /// | | 四层代理日志、边缘函数运行日志 | `custom_endpoint`、`s3`、`aws_s3` 三选一 | 当 `TaskType` 为 `log_analysis` 时： –
    /// 仅支持 `LogType` 为 `l7-access-logs` 或 `web-attack`。 – 同一 `ZoneId` + `Area` 下，每种 `LogType`
    /// 仅允许创建一个任务。 **建议**：创建前先通过
    /// [DescribeRealtimeLogDeliveryTasks](https://cloud.tencent.com/document/product/1552/104110)
    /// 接口查询已有任务，避免重复添加。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/104112>
    pub async fn create_realtime_log_delivery_task(
        &self,
        request: crate::CreateRealtimeLogDeliveryTaskRequest,
    ) -> SdkResult<SdkResponse<crate::CreateRealtimeLogDeliveryTaskResponse>> {
        let req = new_sdk_request("CreateRealtimeLogDeliveryTask", request);
        self.execute(req).await
    }

    /// DeleteRealtimeLogDeliveryTask 通过本接口删除实时日志投递任务。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/104111>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_realtime_log_delivery_task(
        &self,
        request: crate::DeleteRealtimeLogDeliveryTaskRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteRealtimeLogDeliveryTask", request);
        self.execute_no_data(req).await
    }

    /// DescribeLogAnalysisDetail 本接口用以查询日志分析日志详情，数据来自站点下实时日志推送任务目的地为 "log-analysis" 的任务推送的日志数据。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/134163>
    pub async fn describe_log_analysis_detail(
        &self,
        request: crate::DescribeLogAnalysisDetailRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeLogAnalysisDetailResponse>> {
        let req = new_sdk_request("DescribeLogAnalysisDetail", request);
        self.execute(req).await
    }

    /// DescribeLogAnalysisDownloadTasks 本接口用以查询日志分析日志下载任务列表。注意：只保留最近三天的下载任务记录。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/134162>
    pub async fn describe_log_analysis_download_tasks(
        &self,
        request: crate::DescribeLogAnalysisDownloadTasksRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeLogAnalysisDownloadTasksResponse>> {
        let req = new_sdk_request("DescribeLogAnalysisDownloadTasks", request);
        self.execute(req).await
    }

    /// DescribeLogAnalysisStatistics 本接口用于日志分析统计结果查询。用户在检索语句后追加 SQL 聚合语句（[检索条件] |
    /// [SQL语句]），后端执行聚合并返回列式统计结果（列定义 + 数据行）。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/139856>
    pub async fn describe_log_analysis_statistics(
        &self,
        request: crate::DescribeLogAnalysisStatisticsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeLogAnalysisStatisticsResponse>> {
        let req = new_sdk_request("DescribeLogAnalysisStatistics", request);
        self.execute(req).await
    }

    /// DescribeRealtimeLogDeliveryTasks 通过本接口查询实时日志投递任务列表。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/104110>
    pub async fn describe_realtime_log_delivery_tasks(
        &self,
        request: crate::DescribeRealtimeLogDeliveryTasksRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeRealtimeLogDeliveryTasksResponse>> {
        let req = new_sdk_request("DescribeRealtimeLogDeliveryTasks", request);
        self.execute(req).await
    }

    /// DownloadL4Logs 本接口（DownloadL4Logs）用于获取四层代理业务的离线日志下载链接。 **注意：**仅当离线日志功能开启期间，EO
    /// 才会存储相关离线日志并提供下载服务。具体功能介绍请见[文档](https://cloud.tencent.com/document/product/1552/73660)。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/80636>
    pub async fn download_l4_logs(
        &self,
        request: crate::DownloadL4LogsRequest,
    ) -> SdkResult<SdkResponse<crate::DownloadL4LogsResponse>> {
        let req = new_sdk_request("DownloadL4Logs", request);
        self.execute(req).await
    }

    /// DownloadL7Logs 本接口（DownloadL7Logs）用于获取七层域名业务的离线日志下载链接。 **注意：**仅当离线日志功能开启期间，EO
    /// 才会存储相关离线日志并提供下载服务。具体功能介绍请见[文档](https://cloud.tencent.com/document/product/1552/73660)。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/80635>
    pub async fn download_l7_logs(
        &self,
        request: crate::DownloadL7LogsRequest,
    ) -> SdkResult<SdkResponse<crate::DownloadL7LogsResponse>> {
        let req = new_sdk_request("DownloadL7Logs", request);
        self.execute(req).await
    }

    /// ModifyRealtimeLogDeliveryTask 通过本接口修改实时日志投递任务配置。本接口有如下限制： 不支持修改实时日志投递任务目的地类型（TaskType）；
    /// 不支持修改数据投递类型（LogType） 不支持修改数据投递区域（Area） 当原实时日志投递任务的目的地为腾讯云 CLS 时，不支持修改目的地详细配置，如日志集、日志主题。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/104109>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_realtime_log_delivery_task(
        &self,
        request: crate::ModifyRealtimeLogDeliveryTaskRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyRealtimeLogDeliveryTask", request);
        self.execute_no_data(req).await
    }
}
