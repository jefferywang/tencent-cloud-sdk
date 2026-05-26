#![allow(deprecated)] // 仍保留 deprecated 接口的调用便于向后兼容

use tencent_cloud_common::{EmptyData, SdkRequest, SdkResult};

use crate::{
    CaptchaStatisticDataResponse, Client, DescribeCaptchaAppIdInfoRequest,
    DescribeCaptchaAppIdInfoResponse, DescribeCaptchaDataRequest, DescribeCaptchaDataResponse,
    DescribeCaptchaDataSumRequest, DescribeCaptchaDataSumResponse, DescribeCaptchaMiniDataRequest,
    DescribeCaptchaMiniDataResponse, DescribeCaptchaMiniDataSumRequest,
    DescribeCaptchaMiniDataSumResponse, DescribeCaptchaMiniOperDataRequest,
    DescribeCaptchaMiniOperDataResponse, DescribeCaptchaMiniResultRequest,
    DescribeCaptchaMiniRiskResultRequest, DescribeCaptchaMiniRiskResultResponse,
    DescribeCaptchaOperDataRequest, DescribeCaptchaOperDataResponse,
    DescribeCaptchaRceResultRequest, DescribeCaptchaRceResultResponse,
    DescribeCaptchaResultRequest, DescribeCaptchaResultResponse, DescribeCaptchaTicketDataRequest,
    DescribeCaptchaTicketDataResponse, DescribeCaptchaUserAllAppIdResponse,
    GetRequestStatisticsRequest, GetTicketStatisticsRequest, GetTotalRequestStatisticsRequest,
    GetTotalTicketStatisticsRequest, UpdateCaptchaAppIdInfoRequest, new_sdk_request,
    new_sdk_request_no_payload,
};

impl Client {
    /// 查询安全验证码应用APPID信息
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/1110/40480>
    pub async fn describe_captcha_appid_info(
        &self,
        request: DescribeCaptchaAppIdInfoRequest,
    ) -> SdkResult<DescribeCaptchaAppIdInfoResponse> {
        let req = new_sdk_request("DescribeCaptchaAppIdInfo", request);
        self.execute(req).await
    }

    /// 安全验证码分类查询数据接口
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/1110/40479>
    pub async fn describe_captcha_data(
        &self,
        request: DescribeCaptchaDataRequest,
    ) -> SdkResult<DescribeCaptchaDataResponse> {
        let req = new_sdk_request("DescribeCaptchaData", request);
        self.execute(req).await
    }

    /// 安全验证码查询请求数据概况
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/1110/40478>
    pub async fn describe_captcha_data_sum(
        &self,
        request: DescribeCaptchaDataSumRequest,
    ) -> SdkResult<DescribeCaptchaDataSumResponse> {
        let req = new_sdk_request("DescribeCaptchaDataSum", request);
        self.execute(req).await
    }

    /// 安全验证码小程序插件分类查询数据
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/1110/48472>
    pub async fn describe_captcha_mini_data(
        &self,
        request: DescribeCaptchaMiniDataRequest,
    ) -> SdkResult<DescribeCaptchaMiniDataResponse> {
        let req = new_sdk_request("DescribeCaptchaMiniData", request);
        self.execute(req).await
    }

    /// 安全验证码小程序插件分类查询数据
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/1110/48471>
    pub async fn describe_captcha_mini_data_sum(
        &self,
        request: DescribeCaptchaMiniDataSumRequest,
    ) -> SdkResult<DescribeCaptchaMiniDataSumResponse> {
        let req = new_sdk_request("DescribeCaptchaMiniDataSum", request);
        self.execute(req).await
    }

    /// 安全验证码小程序插件用户操作数据查询
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/1110/48470>
    pub async fn describe_captcha_mini_oper_data(
        &self,
        request: DescribeCaptchaMiniOperDataRequest,
    ) -> SdkResult<DescribeCaptchaMiniOperDataResponse> {
        let req = new_sdk_request("DescribeCaptchaMiniOperData", request);
        self.execute(req).await
    }

    /// 安全验证码用户操作数据查询
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/1110/40477>
    pub async fn describe_captcha_oper_data(
        &self,
        request: DescribeCaptchaOperDataRequest,
    ) -> SdkResult<DescribeCaptchaOperDataResponse> {
        let req = new_sdk_request("DescribeCaptchaOperData", request);
        self.execute(req).await
    }

    /// 安全验证码用户操作票据数据查询
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/1110/47983>
    pub async fn describe_captcha_ticket_data(
        &self,
        request: DescribeCaptchaTicketDataRequest,
    ) -> SdkResult<DescribeCaptchaTicketDataResponse> {
        let req = new_sdk_request("DescribeCaptchaTicketData", request);
        self.execute(req).await
    }

    /// 安全验证码获取用户注册所有APPId和应用名称
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/1110/40476>
    pub async fn describe_captcha_user_all_app_id(
        &self,
    ) -> SdkResult<DescribeCaptchaUserAllAppIdResponse> {
        let req: SdkRequest<EmptyData> = new_sdk_request_no_payload("DescribeCaptchaUserAllAppId");
        self.execute(req).await
    }

    /// 更新验证码应用APPId信息
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/1110/40475>
    pub async fn update_captcha_app_id_info(
        &self,
        request: UpdateCaptchaAppIdInfoRequest,
    ) -> SdkResult<()> {
        let req = new_sdk_request("UpdateCaptchaAppIdInfo", request);
        self.execute_no_data(req).await
    }

    /// 查询单个CaptchaAppID验证数据
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/1110/86633>
    pub async fn get_request_statistics(
        &self,
        request: GetRequestStatisticsRequest,
    ) -> SdkResult<CaptchaStatisticDataResponse> {
        let req = new_sdk_request("GetRequestStatistics", request);
        self.execute(req).await
    }

    /// 查询单个CaptchaAppID票据校验数据
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/1110/82276>
    pub async fn get_ticket_statistics(
        &self,
        request: GetTicketStatisticsRequest,
    ) -> SdkResult<CaptchaStatisticDataResponse> {
        let req = new_sdk_request("GetTicketStatistics", request);
        self.execute(req).await
    }

    /// 查询全部验证统计数据
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/1110/86632>
    pub async fn get_total_request_statistics(
        &self,
        request: GetTotalRequestStatisticsRequest,
    ) -> SdkResult<CaptchaStatisticDataResponse> {
        let req = new_sdk_request("GetTotalRequestStatistics", request);
        self.execute(req).await
    }

    /// 查询全部票据校验统计数据
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/1110/81517>
    pub async fn get_total_ticket_statistics(
        &self,
        request: GetTotalTicketStatisticsRequest,
    ) -> SdkResult<CaptchaStatisticDataResponse> {
        let req = new_sdk_request("GetTotalTicketStatistics", request);
        self.execute(req).await
    }

    /// 核查验证码票据结果(小程序插件)
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/1110/48499>
    pub async fn describe_captcha_mini_result(
        &self,
        request: DescribeCaptchaMiniResultRequest,
    ) -> SdkResult<()> {
        let req = new_sdk_request("DescribeCaptchaMiniResult", request);
        self.execute_no_data(req).await
    }

    /// 核查验证码小程序插件票据接入风控结果(已停用)
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/1110/50711>
    #[deprecated(note = "服务端已停用，请改用 describe_captcha_mini_result")]
    pub async fn describe_captcha_mini_risk_result(
        &self,
        request: DescribeCaptchaMiniRiskResultRequest,
    ) -> SdkResult<DescribeCaptchaMiniRiskResultResponse> {
        let req = new_sdk_request("DescribeCaptchaMiniRiskResult", request);
        self.execute(req).await
    }

    /// 核查验证码票据结果(Web及APP)
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/1110/36926>
    pub async fn describe_captcha_result(
        &self,
        request: DescribeCaptchaResultRequest,
    ) -> SdkResult<DescribeCaptchaResultResponse> {
        let req = new_sdk_request("DescribeCaptchaResult", request);
        self.execute(req).await
    }

    /// Rce融合验证核查验证码票据结果(Web及APP)
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/1110/102104>
    pub async fn describe_captcha_rce_result(
        &self,
        request: DescribeCaptchaRceResultRequest,
    ) -> SdkResult<DescribeCaptchaRceResultResponse> {
        let req = new_sdk_request("DescribeCaptchaRceResult", request);
        self.execute(req).await
    }
}
