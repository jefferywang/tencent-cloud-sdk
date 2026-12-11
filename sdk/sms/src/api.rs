use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{
    AddSmsSignRequest, AddSmsSignResponse, AddSmsTemplateRequest, AddSmsTemplateResponse,
    CallbackStatusStatisticsRequest, CallbackStatusStatisticsResponse, Client,
    DeleteSmsSignRequest, DeleteSmsSignResponse, DeleteSmsTemplateRequest,
    DeleteSmsTemplateResponse, DescribePhoneNumberInfoRequest, DescribePhoneNumberInfoResponse,
    DescribeSmsSignListRequest, DescribeSmsSignListResponse, DescribeSmsTemplateListRequest,
    DescribeSmsTemplateListResponse, ModifySmsSignRequest, ModifySmsSignResponse,
    ModifySmsTemplateRequest, ModifySmsTemplateResponse, PullSmsReplyStatusByPhoneNumberRequest,
    PullSmsReplyStatusByPhoneNumberResponse, PullSmsReplyStatusRequest, PullSmsReplyStatusResponse,
    PullSmsSendStatusByPhoneNumberRequest, PullSmsSendStatusByPhoneNumberResponse,
    PullSmsSendStatusRequest, PullSmsSendStatusResponse, ReportConversionRequest,
    ReportConversionResponse, SendMultiGlobalSmsRequest, SendMultiGlobalSmsResponse,
    SendSmsRequest, SendSmsResponse, SendStatusStatisticsRequest, SendStatusStatisticsResponse,
    SmsPackagesStatisticsRequest, SmsPackagesStatisticsResponse, new_sdk_request,
};

impl Client {
    // ========================================================================
    // 短信统计相关接口
    // ========================================================================

    /// 回执数据统计
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/382/55966>
    pub async fn callback_status_statistics(
        &self,
        request: CallbackStatusStatisticsRequest,
    ) -> SdkResult<SdkResponse<CallbackStatusStatisticsResponse>> {
        let req = new_sdk_request("CallbackStatusStatistics", request);
        self.execute(req).await
    }

    /// 发送短信数据统计
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/382/55965>
    pub async fn send_status_statistics(
        &self,
        request: SendStatusStatisticsRequest,
    ) -> SdkResult<SdkResponse<SendStatusStatisticsResponse>> {
        let req = new_sdk_request("SendStatusStatistics", request);
        self.execute(req).await
    }

    /// 套餐包信息统计
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/382/55964>
    pub async fn sms_packages_statistics(
        &self,
        request: SmsPackagesStatisticsRequest,
    ) -> SdkResult<SdkResponse<SmsPackagesStatisticsResponse>> {
        let req = new_sdk_request("SmsPackagesStatistics", request);
        self.execute(req).await
    }

    // ========================================================================
    // 短信模板相关接口
    // ========================================================================

    /// 添加短信模板
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/382/55974>
    pub async fn add_sms_template(
        &self,
        request: AddSmsTemplateRequest,
    ) -> SdkResult<SdkResponse<AddSmsTemplateResponse>> {
        let req = new_sdk_request("AddSmsTemplate", request);
        self.execute(req).await
    }

    /// 删除短信模板
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/382/55973>
    pub async fn delete_sms_template(
        &self,
        request: DeleteSmsTemplateRequest,
    ) -> SdkResult<SdkResponse<DeleteSmsTemplateResponse>> {
        let req = new_sdk_request("DeleteSmsTemplate", request);
        self.execute(req).await
    }

    /// 短信模板状态查询
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/382/52067>
    pub async fn describe_sms_template_list(
        &self,
        request: DescribeSmsTemplateListRequest,
    ) -> SdkResult<SdkResponse<DescribeSmsTemplateListResponse>> {
        let req = new_sdk_request("DescribeSmsTemplateList", request);
        self.execute(req).await
    }

    /// 修改短信模板
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/382/55972>
    pub async fn modify_sms_template(
        &self,
        request: ModifySmsTemplateRequest,
    ) -> SdkResult<SdkResponse<ModifySmsTemplateResponse>> {
        let req = new_sdk_request("ModifySmsTemplate", request);
        self.execute(req).await
    }

    // ========================================================================
    // 短信签名相关接口
    // ========================================================================

    /// 添加短信签名
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/382/55971>
    pub async fn add_sms_sign(
        &self,
        request: AddSmsSignRequest,
    ) -> SdkResult<SdkResponse<AddSmsSignResponse>> {
        let req = new_sdk_request("AddSmsSign", request);
        self.execute(req).await
    }

    /// 删除短信签名
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/382/55970>
    pub async fn delete_sms_sign(
        &self,
        request: DeleteSmsSignRequest,
    ) -> SdkResult<SdkResponse<DeleteSmsSignResponse>> {
        let req = new_sdk_request("DeleteSmsSign", request);
        self.execute(req).await
    }

    /// 短信签名状态查询
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/382/55969>
    pub async fn describe_sms_sign_list(
        &self,
        request: DescribeSmsSignListRequest,
    ) -> SdkResult<SdkResponse<DescribeSmsSignListResponse>> {
        let req = new_sdk_request("DescribeSmsSignList", request);
        self.execute(req).await
    }

    /// 修改短信签名
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/382/55968>
    pub async fn modify_sms_sign(
        &self,
        request: ModifySmsSignRequest,
    ) -> SdkResult<SdkResponse<ModifySmsSignResponse>> {
        let req = new_sdk_request("ModifySmsSign", request);
        self.execute(req).await
    }

    // ========================================================================
    // 拉取状态相关接口
    // ========================================================================

    /// 拉取短信回复状态
    ///
    /// 注：此接口需要联系腾讯云短信小助手开通。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/382/55979>
    pub async fn pull_sms_reply_status(
        &self,
        request: PullSmsReplyStatusRequest,
    ) -> SdkResult<SdkResponse<PullSmsReplyStatusResponse>> {
        let req = new_sdk_request("PullSmsReplyStatus", request);
        self.execute(req).await
    }

    /// 拉取单个号码短信回复状态
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/382/55978>
    pub async fn pull_sms_reply_status_by_phone_number(
        &self,
        request: PullSmsReplyStatusByPhoneNumberRequest,
    ) -> SdkResult<SdkResponse<PullSmsReplyStatusByPhoneNumberResponse>> {
        let req = new_sdk_request("PullSmsReplyStatusByPhoneNumber", request);
        self.execute(req).await
    }

    /// 拉取短信下发状态
    ///
    /// 注：此接口需要联系腾讯云短信小助手开通。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/382/55977>
    pub async fn pull_sms_send_status(
        &self,
        request: PullSmsSendStatusRequest,
    ) -> SdkResult<SdkResponse<PullSmsSendStatusResponse>> {
        let req = new_sdk_request("PullSmsSendStatus", request);
        self.execute(req).await
    }

    /// 拉取单个号码短信下发状态
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/382/55976>
    pub async fn pull_sms_send_status_by_phone_number(
        &self,
        request: PullSmsSendStatusByPhoneNumberRequest,
    ) -> SdkResult<SdkResponse<PullSmsSendStatusByPhoneNumberResponse>> {
        let req = new_sdk_request("PullSmsSendStatusByPhoneNumber", request);
        self.execute(req).await
    }

    // ========================================================================
    // 短信号码相关接口
    // ========================================================================

    /// 号码信息查询
    ///
    /// 单次请求最多支持 200 个手机号。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/382/61755>
    pub async fn describe_phone_number_info(
        &self,
        request: DescribePhoneNumberInfoRequest,
    ) -> SdkResult<SdkResponse<DescribePhoneNumberInfoResponse>> {
        let req = new_sdk_request("DescribePhoneNumberInfo", request);
        self.execute(req).await
    }

    // ========================================================================
    // 短信转化率相关接口
    // ========================================================================

    /// 上报转化率
    ///
    /// 注：此接口为白名单方式对外开放，需联系腾讯云短信小助手开通。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/382/79152>
    pub async fn report_conversion(
        &self,
        request: ReportConversionRequest,
    ) -> SdkResult<SdkResponse<ReportConversionResponse>> {
        let req = new_sdk_request("ReportConversion", request);
        self.execute(req).await
    }

    // ========================================================================
    // 发送短信相关接口
    // ========================================================================

    /// 发送短信
    ///
    /// 支持发送验证码、通知类短信和营销短信，支持国内短信与国际/港澳台短信。
    /// 单次请求最多支持 200 个手机号且要求全为境内手机号或全为境外手机号。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/382/55981>
    pub async fn send_sms(
        &self,
        request: SendSmsRequest,
    ) -> SdkResult<SdkResponse<SendSmsResponse>> {
        let req = new_sdk_request("SendSms", request);
        self.execute(req).await
    }

    /// 批量发送国际短信
    ///
    /// 支持单次请求向多个手机号发送不同内容的国际短信，并支持指定不同的 SenderId。
    /// 单次请求最多支持 200 个号码且要求全为国际/港澳台号码。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/382/130946>
    pub async fn send_multi_global_sms(
        &self,
        request: SendMultiGlobalSmsRequest,
    ) -> SdkResult<SdkResponse<SendMultiGlobalSmsResponse>> {
        let req = new_sdk_request("SendMultiGlobalSms", request);
        self.execute(req).await
    }
}
