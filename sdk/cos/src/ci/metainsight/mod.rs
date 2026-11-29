//! 智能检索 MetaInsight（数据集 / 元数据索引 / 检索）
//!
//! Host 为 `{APPID}.ci.{region}.myqcloud.com`（由桶级 CI Host 推导）。
//! 请求 / 响应均为 JSON。
//!
//! 官方文档：
//! - 创建数据集：
//!   - COS：<https://cloud.tencent.com/document/product/436/107204>
//!   - CI：<https://cloud.tencent.com/document/product/460/106020>
//! - 检索模板与算子：
//!   - COS：<https://cloud.tencent.com/document/product/436/107213>
//!   - CI：<https://cloud.tencent.com/document/product/460/106018>
//! - 标量检索表达式：
//!   - COS：<https://cloud.tencent.com/document/product/436/107223>
//!   - CI：<https://cloud.tencent.com/document/product/460/106154>
//! - 混合检索标量过滤：
//!   - COS：<https://cloud.tencent.com/document/product/436/135106>
//!   - CI：<https://cloud.tencent.com/document/product/460/135096>

mod api;
mod types;

pub use types::*;

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::Result;

    #[test]
    fn test_create_dataset_json() -> Result<()> {
        let req = CreateDatasetRequest::builder()
            .dataset_name("test")
            .description("d")
            .template_id("Official:COSBasicMeta")
            .build();
        let json = serde_json::to_string(&req)?;
        assert!(json.contains("\"DatasetName\":\"test\""));
        assert!(json.contains("Official:COSBasicMeta"));
        Ok(())
    }

    #[test]
    fn test_dataset_result_json() -> Result<()> {
        let json =
            r#"{"RequestId":"r1","Dataset":{"DatasetName":"test","BindCount":0,"FileCount":1}}"#;
        let resp: DatasetResult = serde_json::from_str(json)?;
        assert_eq!(resp.request_id.as_deref(), Some("r1"));
        assert_eq!(
            resp.dataset
                .as_ref()
                .and_then(|d| d.dataset_name.as_deref()),
            Some("test")
        );
        Ok(())
    }

    #[test]
    fn test_simple_query_json() -> Result<()> {
        let req = DatasetSimpleQueryRequest::builder()
            .dataset_name("test")
            .query(
                DatasetQueryCondition::builder()
                    .operation("eq")
                    .field("ContentType")
                    .value("image/jpeg")
                    .build(),
            )
            .max_results(100)
            .build();
        let json = serde_json::to_string(&req)?;
        assert!(json.contains("\"Operation\":\"eq\""));
        assert!(json.contains("image/jpeg"));
        Ok(())
    }

    #[test]
    fn test_hybrid_search_result_json() -> Result<()> {
        let json = r#"{"RequestId":"r","ImageResult":[{"URI":"cos://b/a.jpg","Score":99}],"VideoResult":[{"URI":"cos://b/a.mp4","From":1.0,"To":2.0,"Score":40}]}"#;
        let resp: DatasetHybridSearchResult = serde_json::from_str(json)?;
        assert_eq!(resp.image_result[0].score, Some(99));
        assert_eq!(resp.video_result[0].from, Some(1.0));
        Ok(())
    }

    #[test]
    fn test_face_search_result_json() -> Result<()> {
        let json = r#"{"RequestId":"r","FaceResult":[{"FaceInfos":[{"PersonId":"p1","Score":76,"URI":"cos://b/a.webp"}],"InputFaceBoundary":{"Height":1,"Width":2,"Left":3,"Top":4}}]}"#;
        let resp: DatasetFaceSearchResult = serde_json::from_str(json)?;
        assert_eq!(resp.face_result[0].face_infos[0].score, Some(76));
        Ok(())
    }

    #[test]
    fn test_search_image_json() -> Result<()> {
        let req = DatasetSearchImageRequest::builder()
            .dataset_name("img-1")
            .mode("pic")
            .uri("cos://b/q.jpg")
            .limit(10)
            .match_threshold(80)
            .build();
        let json = serde_json::to_string(&req)?;
        assert!(json.contains("\"Mode\":\"pic\""));
        assert!(json.contains("cos://b/q.jpg"));
        let resp: DatasetSearchImageResult = serde_json::from_str(
            r#"{"RequestId":"r","ImageResult":[{"URI":"cos://b/a.jpg","Score":91}]}"#,
        )?;
        assert_eq!(resp.image_result[0].score, Some(91));
        Ok(())
    }
}
