//! 源站防护相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/1552/80731>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// ConfirmOriginACLUpdate 本接口用于回源 IP 网段发生变更时，确认已将最新回源 IP 网段更新至源站防火墙。确认已更新至最新的回源 IP
    /// 网段后，相关变更通知将会停止推送。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/120409>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn confirm_origin_acl_update(
        &self,
        request: crate::ConfirmOriginACLUpdateRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ConfirmOriginACLUpdate", request);
        self.execute_no_data(req).await
    }

    /// DescribeAvailableOriginACLFamily 查询源站防护 IP 段控制域详细信息，包含版本号和具体IP网段信息等。 标准控制域和精简控制域主要区别在于提供的 IP
    /// 段数量差异，后者数量更少,但是使用上有些限制，具体限制请咨询产品。具体格式说明如下： 标准控制域： gaz：标准全球控制域； mlc：标准中国控制域； emc：标准海外(全球不含中国)控制域；
    /// 精简控制域控制域： plat-gaz：精简全球控制域； plat-mlc：精简中国控制域； plat-emc：精简海外(全球不含中国)控制域；
    /// plat-specific-gaz：定制版控全球可用区制域； plat-specific-mlc：定制版控中国大陆可用区控制域；
    /// plat-specific-emc：定制版控全球（不含中国大陆）可用区控制域； 缩写说明： gaz：Global AZ Availability Zone;
    /// mlc：mainlandChina; emc：Exclude mainlandChina.
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/138519>
    pub async fn describe_available_origin_acl_family(
        &self,
        request: crate::DescribeAvailableOriginACLFamilyRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeAvailableOriginACLFamilyResponse>> {
        let req = new_sdk_request("DescribeAvailableOriginACLFamily", request);
        self.execute(req).await
    }

    /// DescribeOriginACL 本接口用于查询站点下的七层加速域名/四层代理实例与回源 IP 网段的绑定关系，以及回源 IP 网段详情。如果您想通过自动化脚本定期获取回源 IP
    /// 网段的最新版本，可以较低频率（建议每三天一次）轮询本接口，若 NextOriginACL 字段有返回值，则将最新的回源 IP 网段同步到源站防火墙配置中。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/120408>
    pub async fn describe_origin_acl(
        &self,
        request: crate::DescribeOriginACLRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeOriginACLResponse>> {
        let req = new_sdk_request("DescribeOriginACL", request);
        self.execute(req).await
    }

    /// DisableOriginACL 本接口用于关闭站点的源站防护功能。停用后，相关资源不再仅使用「源站防护」提供的回源 IP 网段请求您的源站，同时停止发送回源 IP 网段更新通知。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/120407>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn disable_origin_acl(
        &self,
        request: crate::DisableOriginACLRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DisableOriginACL", request);
        self.execute_no_data(req).await
    }

    /// EnableOriginACL 本接口用于站点首次开启源站防护，启用后 EdgeOne 将会使用特定的回源 IP 网段为七层加速域名/四层代理实例回源。
    /// 本接口支持两种模式：**自动纳入防护模式** 和 **指定加入防护模式** 。 当使用 **自动纳入防护模式** 时（L7EnableMode/L4EnableMode 取值为
    /// all），会实时的将站点下的加速域名列表和四层代理实例自动加入到源站防护列表中，无需人工干预； 当使用 **指定加入防护模式** 时（L7EnableMode/L4EnableMode 取值为
    /// specific），需要人工指定期望加入到源站防护的资源，未指定的资源不会加入到源站防护列表中。如果有资源调整的需求，需要通过主动调用 ModifyOriginACL 接口来进行调整。
    /// 指定加入防护模式使用说明： 单次支持提交的七层加速域名的数量最大为 200，四层代理实例的数量最大为 100，支持七层加速域名/四层代理实例混合提交，总实例个数最大为 200; 当需要启用超过
    /// 200 个资源时，需要先通过本接口配置第一个分片的资源，再通过 ModifyOriginACL 接口进行分片配置。例如：需要加入 500 个七层加速域名，先使用本接口设置 200
    /// 个域名，再通过 ModifyOriginACL 接口分两次配置剩余的 300 个域名，每次上限不超过 200 个。 注意： – 开启的时候对开白的账户支持选择其他回源 IP
    /// 网段版本，例如精简版，来达到使用更少的 IP 网段回源效果。 – 调用本接口视为同意
    /// [源站防护启用特别约定](https://cloud.tencent.com/document/product/1552/120141)； – 回源 IP 网段会不定期变更，EdgeOne
    /// 将在回源 IP 网段变更前 14 天、前 7 天、前 3 天和前 1 天分别通过站内信、短信、邮件等一种或多种方式发起通知，为了能正常收到回源 IP 网段的变更通知，请务必确保您在
    /// [腾讯云消息中心控制台](https://console.cloud.tencent.com/message)内，已勾选边缘安全加速平台 EO
    /// 的产品服务相关消息通知，并配置正确的消息接收人。配置方式请参考 [消息订阅管理](https://cloud.tencent.com/document/product/567/43476)。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/120406>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn enable_origin_acl(
        &self,
        request: crate::EnableOriginACLRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("EnableOriginACL", request);
        self.execute_no_data(req).await
    }

    /// ModifyOriginACL 本接口用于修改站点的源站防护配置，支持以下操作： **资源增删**：对七层加速域名/四层代理实例启用/关闭特定回源 IP 网段回源，适用于
    /// **指定加入防护模式** 下的资源调整，未指定的资源不会发生变化； **模式切换**：调整七层加速域名/四层代理实例的源站防护模式。切换为 all
    /// 后，会实时的将站点下的加速域名列表或四层代理实例自动加入到源站防护列表中，且后续的资源发生变化时也会自动进行调整，无需人工干预；切换为 specific
    /// 后，仅变更模式，已纳入防护的资源保持不变； **网段版本切换**：对于开白的客户，支持切换到其他可用的源站防护 IP 网段版本，例如精简版，可以减少回源 IP 网段。
    /// 指定加入防护模式使用说明： 单次支持提交的七层加速域名的数量最大为 200，四层代理实例的数量最大为 100，支持七层加速域名/四层代理实例混合提交，总实例个数最大为 200; 当需要变更超过
    /// 200 个资源时，请通过本接口分批提交。例如：需要加入 500 个七层加速域名，先通过本接口提交 200 个域名，再分两次提交剩余的 300 个域名，每次不超过 200 个。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/120405>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_origin_acl(
        &self,
        request: crate::ModifyOriginACLRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyOriginACL", request);
        self.execute_no_data(req).await
    }
}
