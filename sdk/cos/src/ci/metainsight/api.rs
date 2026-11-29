//! MetaInsight API

use http::Method;
use serde::Serialize;

use super::super::CiService;
use super::*;
use crate::{
    CosRequest, CosResponse, CosResult, FromHttpResponse, RequestOptions, RequestParts, Validate,
};

fn json_accept(parts: &mut RequestParts) -> CosResult<()> {
    parts.insert_header("accept", &&"application/json")
}

impl<'a> CiService<'a> {
    async fn metainsight_exec<R: FromHttpResponse>(
        &self,
        method: Method,
        path: &str,
        mut parts: RequestParts,
    ) -> CosResult<CosResponse<R>> {
        json_accept(&mut parts)?;
        let url = self.client.make_metainsight_url(path)?;
        let request = CosRequest::builder()
            .url(url)
            .method(method)
            .headers(parts.headers)
            .query(parts.query)
            .maybe_body(parts.body)
            .build();
        self.client.execute(request).await
    }

    async fn metainsight_json<R: FromHttpResponse>(
        &self,
        method: Method,
        path: &str,
        body: &impl Serialize,
    ) -> CosResult<CosResponse<R>> {
        let mut parts = RequestParts::default();
        parts.set_json_body(body)?;
        self.metainsight_exec(method, path, parts).await
    }

    async fn metainsight_query<R: FromHttpResponse>(
        &self,
        method: Method,
        path: &str,
        opt: Option<&impl RequestOptions>,
    ) -> CosResult<CosResponse<R>> {
        let parts = RequestParts::from_options(opt)?;
        self.metainsight_exec(method, path, parts).await
    }

    /// 创建数据集（`POST /dataset`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/107204>
    /// - CI：<https://cloud.tencent.com/document/product/460/106020>
    pub async fn create_dataset(
        &self,
        req: CreateDatasetRequest,
    ) -> CosResult<CosResponse<DatasetResult>> {
        req.validate()?;
        self.metainsight_json(Method::POST, "dataset", &req).await
    }

    /// 查询数据集（`GET /dataset`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/107205>
    /// - CI：<https://cloud.tencent.com/document/product/460/106155>
    pub async fn describe_dataset(
        &self,
        opt: DescribeDatasetOptions,
    ) -> CosResult<CosResponse<DatasetResult>> {
        opt.validate()?;
        self.metainsight_query(Method::GET, "dataset", Some(&opt))
            .await
    }

    /// 更新数据集（`PUT /dataset`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/107206>
    /// - CI：<https://cloud.tencent.com/document/product/460/106156>
    pub async fn update_dataset(
        &self,
        req: UpdateDatasetRequest,
    ) -> CosResult<CosResponse<DatasetResult>> {
        req.validate()?;
        self.metainsight_json(Method::PUT, "dataset", &req).await
    }

    /// 删除数据集（`DELETE /dataset`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/107207>
    /// - CI：<https://cloud.tencent.com/document/product/460/106157>
    pub async fn delete_dataset(
        &self,
        req: DeleteDatasetRequest,
    ) -> CosResult<CosResponse<DatasetResult>> {
        req.validate()?;
        self.metainsight_json(Method::DELETE, "dataset", &req).await
    }

    /// 列出数据集（`GET /datasets`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/107208>
    /// - CI：<https://cloud.tencent.com/document/product/460/106158>
    pub async fn describe_datasets(
        &self,
        opt: Option<DescribeDatasetsOptions>,
    ) -> CosResult<CosResponse<DescribeDatasetsResult>> {
        self.metainsight_query(Method::GET, "datasets", opt.as_ref())
            .await
    }

    /// 绑定存储桶与数据集（`POST /datasetbinding`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/107209>
    /// - CI：<https://cloud.tencent.com/document/product/460/106159>
    pub async fn create_dataset_binding(
        &self,
        req: CreateDatasetBindingRequest,
    ) -> CosResult<CosResponse<DatasetBindingResult>> {
        req.validate()?;
        self.metainsight_json(Method::POST, "datasetbinding", &req)
            .await
    }

    /// 解绑存储桶与数据集（`DELETE /datasetbinding`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/107211>
    /// - CI：<https://cloud.tencent.com/document/product/460/106160>
    pub async fn delete_dataset_binding(
        &self,
        req: DeleteDatasetBindingRequest,
    ) -> CosResult<CosResponse<MetaInsightRequestIdResult>> {
        req.validate()?;
        self.metainsight_json(Method::DELETE, "datasetbinding", &req)
            .await
    }

    /// 查询绑定关系（`GET /datasetbinding`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/107210>
    /// - CI：<https://cloud.tencent.com/document/product/460/106485>
    pub async fn describe_dataset_binding(
        &self,
        opt: DescribeDatasetBindingOptions,
    ) -> CosResult<CosResponse<DatasetBindingResult>> {
        opt.validate()?;
        self.metainsight_query(Method::GET, "datasetbinding", Some(&opt))
            .await
    }

    /// 查询绑定关系列表（`GET /datasetbindings`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/107212>
    /// - CI：<https://cloud.tencent.com/document/product/460/106161>
    pub async fn describe_dataset_bindings(
        &self,
        opt: DescribeDatasetBindingsOptions,
    ) -> CosResult<CosResponse<DescribeDatasetBindingsResult>> {
        opt.validate()?;
        self.metainsight_query(Method::GET, "datasetbindings", Some(&opt))
            .await
    }

    /// 创建元数据索引（`POST /filemeta`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/107215>
    /// - CI：<https://cloud.tencent.com/document/product/460/106022>
    pub async fn create_file_meta_index(
        &self,
        req: CreateFileMetaIndexRequest,
    ) -> CosResult<CosResponse<CreateFileMetaIndexResult>> {
        req.validate()?;
        self.metainsight_json(Method::POST, "filemeta", &req).await
    }

    /// 更新元数据索引（`PUT /filemeta`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/107216>
    /// - CI：<https://cloud.tencent.com/document/product/460/106162>
    pub async fn update_file_meta_index(
        &self,
        req: UpdateFileMetaIndexRequest,
    ) -> CosResult<CosResponse<MetaInsightRequestIdResult>> {
        req.validate()?;
        self.metainsight_json(Method::PUT, "filemeta", &req).await
    }

    /// 查询元数据索引（`GET /filemeta`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/107217>
    /// - CI：<https://cloud.tencent.com/document/product/460/106164>
    pub async fn describe_file_meta_index(
        &self,
        opt: DescribeFileMetaIndexOptions,
    ) -> CosResult<CosResponse<DescribeFileMetaIndexResult>> {
        opt.validate()?;
        self.metainsight_query(Method::GET, "filemeta", Some(&opt))
            .await
    }

    /// 删除元数据索引（`DELETE /filemeta`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/107218>
    /// - CI：<https://cloud.tencent.com/document/product/460/106163>
    pub async fn delete_file_meta_index(
        &self,
        req: DeleteFileMetaIndexRequest,
    ) -> CosResult<CosResponse<MetaInsightRequestIdResult>> {
        req.validate()?;
        self.metainsight_json(Method::DELETE, "filemeta", &req)
            .await
    }

    /// 标量检索（`POST /datasetquery/simple`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/107220>
    /// - CI：<https://cloud.tencent.com/document/product/460/106375>
    pub async fn dataset_simple_query(
        &self,
        req: DatasetSimpleQueryRequest,
    ) -> CosResult<CosResponse<DatasetSimpleQueryResult>> {
        req.validate()?;
        self.metainsight_json(Method::POST, "datasetquery/simple", &req)
            .await
    }

    /// 人脸比对（`POST /datasetquery/facesearch`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/107222>
    /// - CI：<https://cloud.tencent.com/document/product/460/106166>
    pub async fn dataset_face_search(
        &self,
        req: DatasetFaceSearchRequest,
    ) -> CosResult<CosResponse<DatasetFaceSearchResult>> {
        req.validate()?;
        self.metainsight_json(Method::POST, "datasetquery/facesearch", &req)
            .await
    }

    /// 数据集图像检索（`POST /datasetquery/imagesearch`）
    ///
    /// 与旧版图库 [`search_image`](Self::search_image) 不是同一接口。
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/108569>
    /// - CI：<https://cloud.tencent.com/document/product/460/108431>
    pub async fn dataset_search_image(
        &self,
        req: DatasetSearchImageRequest,
    ) -> CosResult<CosResponse<DatasetSearchImageResult>> {
        req.validate()?;
        self.metainsight_json(Method::POST, "datasetquery/imagesearch", &req)
            .await
    }

    /// 混合检索（图片 / 文档 / 视频，`POST /datasetquery/hybridsearch`）
    ///
    /// 官方文档：
    /// - 图片 COS：<https://cloud.tencent.com/document/product/436/135104>
    /// - 图片 CI：<https://cloud.tencent.com/document/product/460/135085>
    /// - 文档 COS：<https://cloud.tencent.com/document/product/436/128593>
    /// - 文档 CI：<https://cloud.tencent.com/document/product/460/128338>
    /// - 视频 COS：<https://cloud.tencent.com/document/product/436/135105>
    /// - 视频 CI：<https://cloud.tencent.com/document/product/460/135101>
    pub async fn dataset_hybrid_search(
        &self,
        req: DatasetHybridSearchRequest,
    ) -> CosResult<CosResponse<DatasetHybridSearchResult>> {
        req.validate()?;
        self.metainsight_json(Method::POST, "datasetquery/hybridsearch", &req)
            .await
    }

    /// 创建异步导出任务（`POST /datasetquery/export`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/125032>
    /// - CI：<https://cloud.tencent.com/document/product/460/120572>
    pub async fn create_dataset_export(
        &self,
        req: CreateDatasetExportRequest,
    ) -> CosResult<CosResponse<DatasetExportJobResult>> {
        req.validate()?;
        self.metainsight_json(Method::POST, "datasetquery/export", &req)
            .await
    }

    /// 查询异步导出任务（`GET /datasetquery/export`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/125033>
    /// - CI：<https://cloud.tencent.com/document/product/460/120573>
    pub async fn describe_dataset_export(
        &self,
        opt: DescribeDatasetExportOptions,
    ) -> CosResult<CosResponse<DatasetExportJobResult>> {
        opt.validate()?;
        self.metainsight_query(Method::GET, "datasetquery/export", Some(&opt))
            .await
    }

    /// 列出异步导出任务（`GET /datasetquery/exports`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/125034>
    /// - CI：<https://cloud.tencent.com/document/product/460/120574>
    pub async fn list_dataset_export(
        &self,
        opt: ListDatasetExportOptions,
    ) -> CosResult<CosResponse<ListDatasetExportResult>> {
        opt.validate()?;
        self.metainsight_query(Method::GET, "datasetquery/exports", Some(&opt))
            .await
    }

    /// 取消异步导出任务（`DELETE /datasetquery/export`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/130268>
    /// - CI：<https://cloud.tencent.com/document/product/460/130190>
    pub async fn cancel_dataset_export(
        &self,
        req: CancelDatasetExportRequest,
    ) -> CosResult<CosResponse<MetaInsightRequestIdResult>> {
        req.validate()?;
        let mut parts = RequestParts::from_options(Some(&req))?;
        parts.set_json_body(&req)?;
        self.metainsight_exec(Method::DELETE, "datasetquery/export", parts)
            .await
    }

    /// 获取媒资 AI 分析信息（`POST /datasetquery/getaimediainfo`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/135103>
    /// - CI：<https://cloud.tencent.com/document/product/460/135100>
    pub async fn get_ai_media_info(
        &self,
        req: GetAiMediaInfoRequest,
    ) -> CosResult<CosResponse<GetAiMediaInfoResult>> {
        req.validate()?;
        self.metainsight_json(Method::POST, "datasetquery/getaimediainfo", &req)
            .await
    }

    /// 人脸查找媒资（`POST /datasetquery/mediafacesearch`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/135108>
    /// - CI：<https://cloud.tencent.com/document/product/460/135087>
    pub async fn media_face_search(
        &self,
        req: MediaFaceSearchRequest,
    ) -> CosResult<CosResponse<MediaFaceSearchResult>> {
        req.validate()?;
        self.metainsight_json(Method::POST, "datasetquery/mediafacesearch", &req)
            .await
    }

    /// 人脸定位媒资片段（`POST /datasetquery/mediafaceclipsearch`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/135109>
    /// - CI：<https://cloud.tencent.com/document/product/460/135102>
    pub async fn media_face_clip_search(
        &self,
        req: MediaFaceClipSearchRequest,
    ) -> CosResult<CosResponse<MediaFaceClipSearchResult>> {
        req.validate()?;
        self.metainsight_json(Method::POST, "datasetquery/mediafaceclipsearch", &req)
            .await
    }
}
