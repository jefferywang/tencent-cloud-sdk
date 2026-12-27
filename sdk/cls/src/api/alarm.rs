//! 告警策略、通知渠道组、告警屏蔽、通知内容模板与渠道回调相关接口。

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// 创建告警策略（CreateAlarm）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/56466>
    pub async fn create_alarm(
        &self,
        request: crate::CreateAlarmRequest,
    ) -> SdkResult<SdkResponse<crate::CreateAlarmResponse>> {
        let req = new_sdk_request("CreateAlarm", request);
        self.execute(req).await
    }

    /// 修改告警策略，需要至少修改一项有效内容（ModifyAlarm）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/56459>
    pub async fn modify_alarm(
        &self,
        request: crate::ModifyAlarmRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyAlarm", request);
        self.execute_no_data(req).await
    }

    /// 删除告警策略（DeleteAlarm）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/56464>
    pub async fn delete_alarm(
        &self,
        request: crate::DeleteAlarmRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteAlarm", request);
        self.execute_no_data(req).await
    }

    /// 获取告警策略列表（DescribeAlarms）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/56461>
    pub async fn describe_alarms(
        &self,
        request: crate::DescribeAlarmsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeAlarmsResponse>> {
        let req = new_sdk_request("DescribeAlarms", request);
        self.execute(req).await
    }

    /// 创建通知渠道组（CreateAlarmNotice）。
    ///
    /// 提供简易模式和高级模式两种配置方式，二选一，见 [`crate::CreateAlarmNoticeRequest`]。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/56465>
    pub async fn create_alarm_notice(
        &self,
        request: crate::CreateAlarmNoticeRequest,
    ) -> SdkResult<SdkResponse<crate::CreateAlarmNoticeResponse>> {
        let req = new_sdk_request("CreateAlarmNotice", request);
        self.execute(req).await
    }

    /// 删除通知渠道组（DeleteAlarmNotice）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/56463>
    pub async fn delete_alarm_notice(
        &self,
        request: crate::DeleteAlarmNoticeRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteAlarmNotice", request);
        self.execute_no_data(req).await
    }

    /// 修改通知渠道组（ModifyAlarmNotice）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/56458>
    pub async fn modify_alarm_notice(
        &self,
        request: crate::ModifyAlarmNoticeRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyAlarmNotice", request);
        self.execute_no_data(req).await
    }

    /// 获取通知渠道组列表（DescribeAlarmNotices）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/56462>
    pub async fn describe_alarm_notices(
        &self,
        request: crate::DescribeAlarmNoticesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeAlarmNoticesResponse>> {
        let req = new_sdk_request("DescribeAlarmNotices", request);
        self.execute(req).await
    }

    /// 创建告警屏蔽规则（CreateAlarmShield）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/103652>
    pub async fn create_alarm_shield(
        &self,
        request: crate::CreateAlarmShieldRequest,
    ) -> SdkResult<SdkResponse<crate::CreateAlarmShieldResponse>> {
        let req = new_sdk_request("CreateAlarmShield", request);
        self.execute(req).await
    }

    /// 删除告警屏蔽规则（DeleteAlarmShield）。
    ///
    /// 告警屏蔽规则在生效中或失效中时，无法被删除。
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/103651>
    pub async fn delete_alarm_shield(
        &self,
        request: crate::DeleteAlarmShieldRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteAlarmShield", request);
        self.execute_no_data(req).await
    }

    /// 修改告警屏蔽规则（ModifyAlarmShield）。
    ///
    /// 告警屏蔽规则为失效中时，无法对其进行修改。
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/103649>
    pub async fn modify_alarm_shield(
        &self,
        request: crate::ModifyAlarmShieldRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyAlarmShield", request);
        self.execute_no_data(req).await
    }

    /// 获取告警屏蔽配置规则（DescribeAlarmShields）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/103650>
    pub async fn describe_alarm_shields(
        &self,
        request: crate::DescribeAlarmShieldsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeAlarmShieldsResponse>> {
        let req = new_sdk_request("DescribeAlarmShields", request);
        self.execute(req).await
    }

    /// 创建通知内容（CreateNoticeContent）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/111716>
    pub async fn create_notice_content(
        &self,
        request: crate::CreateNoticeContentRequest,
    ) -> SdkResult<SdkResponse<crate::CreateNoticeContentResponse>> {
        let req = new_sdk_request("CreateNoticeContent", request);
        self.execute(req).await
    }

    /// 删除通知内容配置（DeleteNoticeContent）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/111715>
    pub async fn delete_notice_content(
        &self,
        request: crate::DeleteNoticeContentRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteNoticeContent", request);
        self.execute_no_data(req).await
    }

    /// 修改通知内容配置（ModifyNoticeContent）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/111713>
    pub async fn modify_notice_content(
        &self,
        request: crate::ModifyNoticeContentRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyNoticeContent", request);
        self.execute_no_data(req).await
    }

    /// 获取通知内容列表（DescribeNoticeContents）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/111714>
    pub async fn describe_notice_contents(
        &self,
        request: crate::DescribeNoticeContentsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeNoticeContentsResponse>> {
        let req = new_sdk_request("DescribeNoticeContents", request);
        self.execute(req).await
    }

    /// 创建告警渠道回调配置（CreateWebCallback）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/115231>
    pub async fn create_web_callback(
        &self,
        request: crate::CreateWebCallbackRequest,
    ) -> SdkResult<SdkResponse<crate::CreateWebCallbackResponse>> {
        let req = new_sdk_request("CreateWebCallback", request);
        self.execute(req).await
    }

    /// 删除告警渠道回调配置（DeleteWebCallback）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/115230>
    pub async fn delete_web_callback(
        &self,
        request: crate::DeleteWebCallbackRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteWebCallback", request);
        self.execute_no_data(req).await
    }

    /// 修改告警渠道回调配置（ModifyWebCallback）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/115228>
    pub async fn modify_web_callback(
        &self,
        request: crate::ModifyWebCallbackRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyWebCallback", request);
        self.execute_no_data(req).await
    }

    /// 获取告警渠道回调配置列表（DescribeWebCallbacks）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/115229>
    pub async fn describe_web_callbacks(
        &self,
        request: crate::DescribeWebCallbacksRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeWebCallbacksResponse>> {
        let req = new_sdk_request("DescribeWebCallbacks", request);
        self.execute(req).await
    }

    /// 获取告警历史，例如今天未恢复的告警（DescribeAlertRecordHistory）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/90291>
    pub async fn describe_alert_record_history(
        &self,
        request: crate::DescribeAlertRecordHistoryRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeAlertRecordHistoryResponse>> {
        let req = new_sdk_request("DescribeAlertRecordHistory", request);
        self.execute(req).await
    }

    /// 获取告警策略执行详情（GetAlarmLog）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/56460>
    pub async fn get_alarm_log(
        &self,
        request: crate::GetAlarmLogRequest,
    ) -> SdkResult<SdkResponse<crate::GetAlarmLogResponse>> {
        let req = new_sdk_request("GetAlarmLog", request);
        self.execute(req).await
    }
}
