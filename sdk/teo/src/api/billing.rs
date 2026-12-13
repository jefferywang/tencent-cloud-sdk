//! 计费相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/1552/80731>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// BindZoneToPlan 将未绑定套餐的站点绑定到已有套餐
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/83042>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn bind_zone_to_plan(
        &self,
        request: crate::BindZoneToPlanRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("BindZoneToPlan", request);
        self.execute_no_data(req).await
    }

    /// CreatePlan 若您需要使用 Edgeone 产品，您需要通过此接口创建计费套餐。 > 创建套餐后，您需要通过
    /// [CreateZone](https://cloud.tencent.com/document/product/1552/80719) 完成创建站点，绑定套餐的流程，Edgeone
    /// 才能正常提供服务。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/105771>
    pub async fn create_plan(
        &self,
        request: crate::CreatePlanRequest,
    ) -> SdkResult<SdkResponse<crate::CreatePlanResponse>> {
        let req = new_sdk_request("CreatePlan", request);
        self.execute(req).await
    }

    /// CreatePlanForZone 为未购买套餐的站点购买套餐
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/80607>
    pub async fn create_plan_for_zone(
        &self,
        request: crate::CreatePlanForZoneRequest,
    ) -> SdkResult<SdkResponse<crate::CreatePlanForZoneResponse>> {
        let req = new_sdk_request("CreatePlanForZone", request);
        self.execute(req).await
    }

    /// DescribeAvailablePlans 查询当前账户可用套餐信息列表
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/80606>
    pub async fn describe_available_plans(
        &self,
        request: crate::DescribeAvailablePlansRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeAvailablePlansResponse>> {
        let req = new_sdk_request("DescribeAvailablePlans", request);
        self.execute(req).await
    }

    /// DescribeBillingData 通过本接口查询计费数据。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/103562>
    pub async fn describe_billing_data(
        &self,
        request: crate::DescribeBillingDataRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeBillingDataResponse>> {
        let req = new_sdk_request("DescribeBillingData", request);
        self.execute(req).await
    }

    /// DescribePlans 查询套餐信息列表，支持分页。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/118485>
    pub async fn describe_plans(
        &self,
        request: crate::DescribePlansRequest,
    ) -> SdkResult<SdkResponse<crate::DescribePlansResponse>> {
        let req = new_sdk_request("DescribePlans", request);
        self.execute(req).await
    }

    /// DestroyPlan 当您需要停止 Edgeone 套餐的计费，可以通过该接口销毁计费套餐。 > 销毁计费套餐需要满足以下条件： 1.套餐已过期（企业版套餐除外）；
    /// 2.套餐下所有站点均已关闭或删除。 > 站点状态可以通过 [查询站点列表](https://cloud.tencent.com/document/product/1552/80713)
    /// 接口进行查询 停用站点可以通过 [切换站点状态](https://cloud.tencent.com/document/product/1552/80707) 接口将站点切换至关闭状态
    /// 删除站点可以通过 [删除站点](https://cloud.tencent.com/document/product/1552/80717) 接口将站点删除
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/105770>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn destroy_plan(
        &self,
        request: crate::DestroyPlanRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DestroyPlan", request);
        self.execute_no_data(req).await
    }

    /// IncreasePlanQuota 当您的套餐绑定的站点数，或配置的 Web 防护 – 自定义规则 – 精准匹配策略的规则数，或 Web 防护 – 速率限制 –
    /// 精准速率限制模块的规则数达到套餐允许的配额上限，可以通过该接口增购对应配额。 > 该接口该仅支持企业版套餐。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/105769>
    pub async fn increase_plan_quota(
        &self,
        request: crate::IncreasePlanQuotaRequest,
    ) -> SdkResult<SdkResponse<crate::IncreasePlanQuotaResponse>> {
        let req = new_sdk_request("IncreasePlanQuota", request);
        self.execute(req).await
    }

    /// ModifyPlan 修改套餐配置。目前仅支持修改预付费套餐的自动续费开关。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/105768>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_plan(
        &self,
        request: crate::ModifyPlanRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyPlan", request);
        self.execute_no_data(req).await
    }

    /// RenewPlan 当您的套餐需要延长有效期，可以通过该接口进行续费。套餐续费仅支持个人版，基础版，标准版套餐。 > 费用详情可参考
    /// [套餐费用](https://cloud.tencent.com/document/product/1552/94158)
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/105767>
    pub async fn renew_plan(
        &self,
        request: crate::RenewPlanRequest,
    ) -> SdkResult<SdkResponse<crate::RenewPlanResponse>> {
        let req = new_sdk_request("RenewPlan", request);
        self.execute(req).await
    }

    /// UpgradePlan 当您需要使用高等级套餐才拥有的功能，可以通过本接口升级套餐，仅支持个人版，基础版套餐进行升级。 > 不同类型 Edgeone 计费套餐区别参考
    /// [Edgeone计费套餐选型对比](https://cloud.tencent.com/document/product/1552/94165) 计费套餐升级规则以及资费详情参考
    /// [Edgeone计费套餐升配说明](https://cloud.tencent.com/document/product/1552/95291) 如果需要将套餐升级至企业版，请
    /// [联系我们](https://cloud.tencent.com/online-service)
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/105766>
    pub async fn upgrade_plan(
        &self,
        request: crate::UpgradePlanRequest,
    ) -> SdkResult<SdkResponse<crate::UpgradePlanResponse>> {
        let req = new_sdk_request("UpgradePlan", request);
        self.execute(req).await
    }
}
