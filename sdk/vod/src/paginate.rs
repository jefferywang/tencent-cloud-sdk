//! 分页高级封装。原始单页接口保持不变。

use crate::*;

macro_rules! impl_offset_limit_request {
    ($req:ty) => {
        impl tencent_cloud_common::OffsetLimitRequest for $req {
            fn pagination_offset(&self) -> u64 {
                self.offset.unwrap_or(0)
            }
            fn set_pagination_offset(&mut self, offset: u64) {
                self.offset = Some(offset);
            }
            fn pagination_limit(&self) -> Option<u64> {
                self.limit
            }
            fn set_pagination_limit(&mut self, limit: u64) {
                self.limit = Some(limit);
            }
        }
    };
}

macro_rules! impl_offset_limit_page {
    ($resp:ty, $total:ident, $items:ident) => {
        impl tencent_cloud_common::OffsetLimitPage for $resp {
            fn page_total_count(&self) -> Option<u64> {
                Some(self.$total)
            }
            fn page_item_count(&self) -> usize {
                self.$items.len()
            }
        }
    };
}

impl_offset_limit_request!(SearchMediaRequest);
impl_offset_limit_page!(SearchMediaResponse, total_count, media_info_set);
impl_offset_limit_request!(DescribeKnowledgeBasesRequest);
impl_offset_limit_page!(
    DescribeKnowledgeBasesResponse,
    total_count,
    knowledge_base_set
);
impl_offset_limit_request!(DescribePersonSamplesRequest);
impl_offset_limit_page!(DescribePersonSamplesResponse, total_count, person_set);
impl_offset_limit_request!(DescribeWordSamplesRequest);
impl_offset_limit_page!(DescribeWordSamplesResponse, total_count, word_set);
impl_offset_limit_request!(DescribeCLSTopicsRequest);
impl_offset_limit_page!(DescribeCLSTopicsResponse, total_count, topics);
impl_offset_limit_request!(DescribeSubAppIdsRequest);
impl_offset_limit_page!(DescribeSubAppIdsResponse, total_count, sub_app_id_info_set);
impl_offset_limit_request!(DescribeJustInTimeTranscodeTemplatesRequest);
impl_offset_limit_page!(
    DescribeJustInTimeTranscodeTemplatesResponse,
    total_count,
    just_in_time_transcode_template_set
);
impl_offset_limit_request!(DescribeEnhanceMediaTemplatesRequest);
impl_offset_limit_page!(
    DescribeEnhanceMediaTemplatesResponse,
    total_count,
    rebuild_media_template_set
);
impl_offset_limit_request!(DescribeContentReviewTemplatesRequest);
impl_offset_limit_page!(
    DescribeContentReviewTemplatesResponse,
    total_count,
    content_review_template_set
);
impl_offset_limit_request!(DescribeSuperPlayerConfigsRequest);
impl_offset_limit_page!(
    DescribeSuperPlayerConfigsResponse,
    total_count,
    player_config_set
);
impl_offset_limit_request!(DescribeRebuildMediaTemplatesRequest);
impl_offset_limit_page!(
    DescribeRebuildMediaTemplatesResponse,
    total_count,
    rebuild_media_template_set
);
impl_offset_limit_request!(DescribeProcedureTemplatesRequest);
impl_offset_limit_page!(
    DescribeProcedureTemplatesResponse,
    total_count,
    procedure_template_set
);
impl_offset_limit_request!(DescribeVodDomainsRequest);
impl_offset_limit_page!(DescribeVodDomainsResponse, total_count, domain_set);
impl_offset_limit_request!(DescribeCdnLogsRequest);

macro_rules! impl_offset_limit_page_opt_total {
    ($resp:ty, $items:ident) => {
        impl tencent_cloud_common::OffsetLimitPage for $resp {
            fn page_total_count(&self) -> Option<u64> {
                self.total_count
            }
            fn page_item_count(&self) -> usize {
                self.$items.len()
            }
        }
    };
}

impl tencent_cloud_common::OffsetLimitPage for DescribeCdnLogsResponse {
    fn page_total_count(&self) -> Option<u64> {
        Some(self.total_count)
    }
    fn page_item_count(&self) -> usize {
        self.oversea_cdn_logs.len() + self.domestic_cdn_logs.len()
    }
}

impl_offset_limit_request!(DescribeAigcAdvancedCustomElementsRequest);
impl_offset_limit_page_opt_total!(DescribeAigcAdvancedCustomElementsResponse, element_set);
impl_offset_limit_request!(DescribeAigcQuotasRequest);
impl_offset_limit_page_opt_total!(DescribeAigcQuotasResponse, quota_set);
impl_offset_limit_request!(DescribeTranscodeTemplatesRequest);
impl_offset_limit_page_opt_total!(DescribeTranscodeTemplatesResponse, transcode_template_set);
impl_offset_limit_request!(DescribeWatermarkTemplatesRequest);
impl_offset_limit_page_opt_total!(DescribeWatermarkTemplatesResponse, watermark_template_set);
impl_offset_limit_request!(DescribeSnapshotByTimeOffsetTemplatesRequest);
impl_offset_limit_page_opt_total!(
    DescribeSnapshotByTimeOffsetTemplatesResponse,
    snapshot_by_time_offset_template_set
);
impl_offset_limit_request!(DescribeSampleSnapshotTemplatesRequest);
impl_offset_limit_page_opt_total!(
    DescribeSampleSnapshotTemplatesResponse,
    sample_snapshot_template_set
);
impl_offset_limit_request!(DescribeImageSpriteTemplatesRequest);
impl_offset_limit_page_opt_total!(
    DescribeImageSpriteTemplatesResponse,
    image_sprite_template_set
);
impl_offset_limit_request!(DescribeAnimatedGraphicsTemplatesRequest);
impl_offset_limit_page_opt_total!(
    DescribeAnimatedGraphicsTemplatesResponse,
    animated_graphics_template_set
);
impl_offset_limit_request!(DescribeAdaptiveDynamicStreamingTemplatesRequest);
impl_offset_limit_page_opt_total!(
    DescribeAdaptiveDynamicStreamingTemplatesResponse,
    adaptive_dynamic_streaming_template_set
);
impl_offset_limit_request!(DescribeAIRecognitionTemplatesRequest);
impl_offset_limit_page_opt_total!(
    DescribeAIRecognitionTemplatesResponse,
    ai_recognition_template_set
);
impl_offset_limit_request!(DescribeAIAnalysisTemplatesRequest);
impl_offset_limit_page_opt_total!(
    DescribeAIAnalysisTemplatesResponse,
    ai_analysis_template_set
);
impl_offset_limit_request!(DescribeReviewTemplatesRequest);
impl_offset_limit_page_opt_total!(DescribeReviewTemplatesResponse, review_template_set);
impl_offset_limit_request!(DescribeHeadTailTemplatesRequest);
impl_offset_limit_page_opt_total!(DescribeHeadTailTemplatesResponse, head_tail_template_set);
impl_offset_limit_request!(DescribeImageProcessingTemplatesRequest);
impl_offset_limit_page_opt_total!(
    DescribeImageProcessingTemplatesResponse,
    image_processing_template_set
);
impl_offset_limit_request!(DescribeQualityInspectTemplatesRequest);
impl_offset_limit_page_opt_total!(
    DescribeQualityInspectTemplatesResponse,
    quality_inspect_template_set
);
impl_offset_limit_request!(DescribeBlindWatermarkTemplatesRequest);
impl_offset_limit_page_opt_total!(
    DescribeBlindWatermarkTemplatesResponse,
    blind_watermark_template_set
);
impl_offset_limit_request!(DescribeLLMComprehendTemplatesRequest);
impl_offset_limit_page_opt_total!(
    DescribeLLMComprehendTemplatesResponse,
    llm_comprehend_template_set
);
impl_offset_limit_request!(DescribeProcessImageAsyncTemplatesRequest);
impl_offset_limit_page_opt_total!(
    DescribeProcessImageAsyncTemplatesResponse,
    process_image_async_template_set
);

impl Client {
    /// 分页调用 [`Client::search_media`]，自动翻页直到取完。
    pub fn search_media_pages(
        &self,
        request: SearchMediaRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<SearchMediaRequest, SearchMediaResponse> {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.search_media(request).await }
        })
    }

    /// 分页调用 [`Client::describe_knowledge_bases`]，自动翻页直到取完。
    pub fn describe_knowledge_bases_pages(
        &self,
        request: DescribeKnowledgeBasesRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeKnowledgeBasesRequest,
        DescribeKnowledgeBasesResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_knowledge_bases(request).await }
        })
    }

    /// 分页调用 [`Client::describe_person_samples`]，自动翻页直到取完。
    pub fn describe_person_samples_pages(
        &self,
        request: DescribePersonSamplesRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribePersonSamplesRequest,
        DescribePersonSamplesResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_person_samples(request).await }
        })
    }

    /// 分页调用 [`Client::describe_word_samples`]，自动翻页直到取完。
    pub fn describe_word_samples_pages(
        &self,
        request: DescribeWordSamplesRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeWordSamplesRequest,
        DescribeWordSamplesResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_word_samples(request).await }
        })
    }

    /// 分页调用 [`Client::describe_cls_topics`]，自动翻页直到取完。
    pub fn describe_cls_topics_pages(
        &self,
        request: DescribeCLSTopicsRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeCLSTopicsRequest,
        DescribeCLSTopicsResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_cls_topics(request).await }
        })
    }

    /// 分页调用 [`Client::describe_sub_app_ids`]，自动翻页直到取完。
    pub fn describe_sub_app_ids_pages(
        &self,
        request: DescribeSubAppIdsRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeSubAppIdsRequest,
        DescribeSubAppIdsResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_sub_app_ids(request).await }
        })
    }

    /// 分页调用 [`Client::describe_just_in_time_transcode_templates`]，自动翻页直到取完。
    ///
    /// 该接口已废弃，详见官方 API 概览。
    pub fn describe_just_in_time_transcode_templates_pages(
        &self,
        request: DescribeJustInTimeTranscodeTemplatesRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeJustInTimeTranscodeTemplatesRequest,
        DescribeJustInTimeTranscodeTemplatesResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move {
                client
                    .describe_just_in_time_transcode_templates(request)
                    .await
            }
        })
    }

    /// 分页调用 [`Client::describe_enhance_media_templates`]，自动翻页直到取完。
    ///
    /// 该接口已废弃，详见官方 API 概览。
    pub fn describe_enhance_media_templates_pages(
        &self,
        request: DescribeEnhanceMediaTemplatesRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeEnhanceMediaTemplatesRequest,
        DescribeEnhanceMediaTemplatesResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_enhance_media_templates(request).await }
        })
    }

    /// 分页调用 [`Client::describe_content_review_templates`]，自动翻页直到取完。
    ///
    /// 该接口已废弃，详见官方 API 概览。
    pub fn describe_content_review_templates_pages(
        &self,
        request: DescribeContentReviewTemplatesRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeContentReviewTemplatesRequest,
        DescribeContentReviewTemplatesResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_content_review_templates(request).await }
        })
    }

    /// 分页调用 [`Client::describe_super_player_configs`]，自动翻页直到取完。
    ///
    /// 该接口已废弃，详见官方 API 概览。
    pub fn describe_super_player_configs_pages(
        &self,
        request: DescribeSuperPlayerConfigsRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeSuperPlayerConfigsRequest,
        DescribeSuperPlayerConfigsResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_super_player_configs(request).await }
        })
    }

    /// 分页调用 [`Client::describe_rebuild_media_templates`]，自动翻页直到取完。
    ///
    /// 该接口已废弃，详见官方 API 概览。
    pub fn describe_rebuild_media_templates_pages(
        &self,
        request: DescribeRebuildMediaTemplatesRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeRebuildMediaTemplatesRequest,
        DescribeRebuildMediaTemplatesResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_rebuild_media_templates(request).await }
        })
    }

    /// 分页调用 [`Client::describe_procedure_templates`]，自动翻页直到取完。
    pub fn describe_procedure_templates_pages(
        &self,
        request: DescribeProcedureTemplatesRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeProcedureTemplatesRequest,
        DescribeProcedureTemplatesResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_procedure_templates(request).await }
        })
    }

    /// 分页调用 [`Client::describe_vod_domains`]，自动翻页直到取完。
    pub fn describe_vod_domains_pages(
        &self,
        request: DescribeVodDomainsRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeVodDomainsRequest,
        DescribeVodDomainsResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_vod_domains(request).await }
        })
    }

    /// 分页调用 [`Client::describe_cdn_logs`]，自动翻页直到取完。
    pub fn describe_cdn_logs_pages(
        &self,
        request: DescribeCdnLogsRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<DescribeCdnLogsRequest, DescribeCdnLogsResponse>
    {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_cdn_logs(request).await }
        })
    }

    /// 分页调用 [`Client::describe_aigc_advanced_custom_elements`]，自动翻页直到取完。
    pub fn describe_aigc_advanced_custom_elements_pages(
        &self,
        request: DescribeAigcAdvancedCustomElementsRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeAigcAdvancedCustomElementsRequest,
        DescribeAigcAdvancedCustomElementsResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_aigc_advanced_custom_elements(request).await }
        })
    }

    /// 分页调用 [`Client::describe_aigc_quotas`]，自动翻页直到取完。
    pub fn describe_aigc_quotas_pages(
        &self,
        request: DescribeAigcQuotasRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeAigcQuotasRequest,
        DescribeAigcQuotasResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_aigc_quotas(request).await }
        })
    }

    /// 分页调用 [`Client::describe_transcode_templates`]，自动翻页直到取完。
    pub fn describe_transcode_templates_pages(
        &self,
        request: DescribeTranscodeTemplatesRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeTranscodeTemplatesRequest,
        DescribeTranscodeTemplatesResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_transcode_templates(request).await }
        })
    }

    /// 分页调用 [`Client::describe_watermark_templates`]，自动翻页直到取完。
    pub fn describe_watermark_templates_pages(
        &self,
        request: DescribeWatermarkTemplatesRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeWatermarkTemplatesRequest,
        DescribeWatermarkTemplatesResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_watermark_templates(request).await }
        })
    }

    /// 分页调用 [`Client::describe_snapshot_by_time_offset_templates`]，自动翻页直到取完。
    pub fn describe_snapshot_by_time_offset_templates_pages(
        &self,
        request: DescribeSnapshotByTimeOffsetTemplatesRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeSnapshotByTimeOffsetTemplatesRequest,
        DescribeSnapshotByTimeOffsetTemplatesResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move {
                client
                    .describe_snapshot_by_time_offset_templates(request)
                    .await
            }
        })
    }

    /// 分页调用 [`Client::describe_sample_snapshot_templates`]，自动翻页直到取完。
    pub fn describe_sample_snapshot_templates_pages(
        &self,
        request: DescribeSampleSnapshotTemplatesRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeSampleSnapshotTemplatesRequest,
        DescribeSampleSnapshotTemplatesResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_sample_snapshot_templates(request).await }
        })
    }

    /// 分页调用 [`Client::describe_image_sprite_templates`]，自动翻页直到取完。
    pub fn describe_image_sprite_templates_pages(
        &self,
        request: DescribeImageSpriteTemplatesRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeImageSpriteTemplatesRequest,
        DescribeImageSpriteTemplatesResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_image_sprite_templates(request).await }
        })
    }

    /// 分页调用 [`Client::describe_animated_graphics_templates`]，自动翻页直到取完。
    pub fn describe_animated_graphics_templates_pages(
        &self,
        request: DescribeAnimatedGraphicsTemplatesRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeAnimatedGraphicsTemplatesRequest,
        DescribeAnimatedGraphicsTemplatesResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_animated_graphics_templates(request).await }
        })
    }

    /// 分页调用 [`Client::describe_adaptive_dynamic_streaming_templates`]，自动翻页直到取完。
    pub fn describe_adaptive_dynamic_streaming_templates_pages(
        &self,
        request: DescribeAdaptiveDynamicStreamingTemplatesRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeAdaptiveDynamicStreamingTemplatesRequest,
        DescribeAdaptiveDynamicStreamingTemplatesResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move {
                client
                    .describe_adaptive_dynamic_streaming_templates(request)
                    .await
            }
        })
    }

    /// 分页调用 [`Client::describe_ai_recognition_templates`]，自动翻页直到取完。
    pub fn describe_ai_recognition_templates_pages(
        &self,
        request: DescribeAIRecognitionTemplatesRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeAIRecognitionTemplatesRequest,
        DescribeAIRecognitionTemplatesResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_ai_recognition_templates(request).await }
        })
    }

    /// 分页调用 [`Client::describe_ai_analysis_templates`]，自动翻页直到取完。
    pub fn describe_ai_analysis_templates_pages(
        &self,
        request: DescribeAIAnalysisTemplatesRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeAIAnalysisTemplatesRequest,
        DescribeAIAnalysisTemplatesResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_ai_analysis_templates(request).await }
        })
    }

    /// 分页调用 [`Client::describe_review_templates`]，自动翻页直到取完。
    pub fn describe_review_templates_pages(
        &self,
        request: DescribeReviewTemplatesRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeReviewTemplatesRequest,
        DescribeReviewTemplatesResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_review_templates(request).await }
        })
    }

    /// 分页调用 [`Client::describe_head_tail_templates`]，自动翻页直到取完。
    pub fn describe_head_tail_templates_pages(
        &self,
        request: DescribeHeadTailTemplatesRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeHeadTailTemplatesRequest,
        DescribeHeadTailTemplatesResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_head_tail_templates(request).await }
        })
    }

    /// 分页调用 [`Client::describe_image_processing_templates`]，自动翻页直到取完。
    pub fn describe_image_processing_templates_pages(
        &self,
        request: DescribeImageProcessingTemplatesRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeImageProcessingTemplatesRequest,
        DescribeImageProcessingTemplatesResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_image_processing_templates(request).await }
        })
    }

    /// 分页调用 [`Client::describe_quality_inspect_templates`]，自动翻页直到取完。
    pub fn describe_quality_inspect_templates_pages(
        &self,
        request: DescribeQualityInspectTemplatesRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeQualityInspectTemplatesRequest,
        DescribeQualityInspectTemplatesResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_quality_inspect_templates(request).await }
        })
    }

    /// 分页调用 [`Client::describe_blind_watermark_templates`]，自动翻页直到取完。
    pub fn describe_blind_watermark_templates_pages(
        &self,
        request: DescribeBlindWatermarkTemplatesRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeBlindWatermarkTemplatesRequest,
        DescribeBlindWatermarkTemplatesResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_blind_watermark_templates(request).await }
        })
    }

    /// 分页调用 [`Client::describe_llm_comprehend_templates`]，自动翻页直到取完。
    pub fn describe_llm_comprehend_templates_pages(
        &self,
        request: DescribeLLMComprehendTemplatesRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeLLMComprehendTemplatesRequest,
        DescribeLLMComprehendTemplatesResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_llm_comprehend_templates(request).await }
        })
    }

    /// 分页调用 [`Client::describe_process_image_async_templates`]，自动翻页直到取完。
    pub fn describe_process_image_async_templates_pages(
        &self,
        request: DescribeProcessImageAsyncTemplatesRequest,
    ) -> tencent_cloud_common::OffsetLimitPaginator<
        DescribeProcessImageAsyncTemplatesRequest,
        DescribeProcessImageAsyncTemplatesResponse,
    > {
        let client = self.clone();
        tencent_cloud_common::OffsetLimitPaginator::new(request, move |request| {
            let client = client.clone();
            async move { client.describe_process_image_async_templates(request).await }
        })
    }
}
