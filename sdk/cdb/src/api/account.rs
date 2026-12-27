//! 账号相关接口。

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// 创建云数据库账号（CreateAccounts）。
    ///
    /// 需要指定新的账户名和域名，以及所对应的密码，同时可以设置账号的备注信息以及最大可用连接数。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/17502>
    pub async fn create_accounts(
        &self,
        request: crate::CreateAccountsRequest,
    ) -> SdkResult<SdkResponse<crate::CreateAccountsResponse>> {
        let req = new_sdk_request("CreateAccounts", request);
        self.execute(req).await
    }

    /// 删除云数据库账号（DeleteAccounts）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/17501>
    pub async fn delete_accounts(
        &self,
        request: crate::DeleteAccountsRequest,
    ) -> SdkResult<SdkResponse<crate::DeleteAccountsResponse>> {
        let req = new_sdk_request("DeleteAccounts", request);
        self.execute(req).await
    }

    /// 查询云数据库账户支持的权限信息（DescribeAccountPrivileges）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/17500>
    pub async fn describe_account_privileges(
        &self,
        request: crate::DescribeAccountPrivilegesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeAccountPrivilegesResponse>> {
        let req = new_sdk_request("DescribeAccountPrivileges", request);
        self.execute(req).await
    }

    /// 查询云数据库的所有账号信息（DescribeAccounts）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/17499>
    pub async fn describe_accounts(
        &self,
        request: crate::DescribeAccountsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeAccountsResponse>> {
        let req = new_sdk_request("DescribeAccounts", request);
        self.execute(req).await
    }

    /// 查询云数据库支持的权限信息（DescribeSupportedPrivileges）。
    ///
    /// 包括全局权限，数据库权限，表权限以及列权限。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/32825>
    pub async fn describe_supported_privileges(
        &self,
        request: crate::DescribeSupportedPrivilegesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeSupportedPrivilegesResponse>> {
        let req = new_sdk_request("DescribeSupportedPrivileges", request);
        self.execute(req).await
    }

    /// 修改云数据库账号的备注信息（ModifyAccountDescription）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/17498>
    pub async fn modify_account_description(
        &self,
        request: crate::ModifyAccountDescriptionRequest,
    ) -> SdkResult<SdkResponse<crate::ModifyAccountDescriptionResponse>> {
        let req = new_sdk_request("ModifyAccountDescription", request);
        self.execute(req).await
    }

    /// 修改云数据库账号的主机（ModifyAccountHost）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/60617>
    pub async fn modify_account_host(
        &self,
        request: crate::ModifyAccountHostRequest,
    ) -> SdkResult<SdkResponse<crate::ModifyAccountHostResponse>> {
        let req = new_sdk_request("ModifyAccountHost", request);
        self.execute(req).await
    }

    /// 修改云数据库账户最大可用连接数（ModifyAccountMaxUserConnections）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/56200>
    pub async fn modify_account_max_user_connections(
        &self,
        request: crate::ModifyAccountMaxUserConnectionsRequest,
    ) -> SdkResult<SdkResponse<crate::ModifyAccountMaxUserConnectionsResponse>> {
        let req = new_sdk_request("ModifyAccountMaxUserConnections", request);
        self.execute(req).await
    }

    /// 修改云数据库账号的密码（ModifyAccountPassword）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/17497>
    pub async fn modify_account_password(
        &self,
        request: crate::ModifyAccountPasswordRequest,
    ) -> SdkResult<SdkResponse<crate::ModifyAccountPasswordResponse>> {
        let req = new_sdk_request("ModifyAccountPassword", request);
        self.execute(req).await
    }

    /// 修改云数据库账号的权限信息（ModifyAccountPrivileges）。
    ///
    /// 修改账号权限时，需要传入该账号下的全量权限信息。可以先通过
    /// [`Client::describe_account_privileges`] 查询该账号下的全量权限信息，然后进行权限修改。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/17496>
    pub async fn modify_account_privileges(
        &self,
        request: crate::ModifyAccountPrivilegesRequest,
    ) -> SdkResult<SdkResponse<crate::ModifyAccountPrivilegesResponse>> {
        let req = new_sdk_request("ModifyAccountPrivileges", request);
        self.execute(req).await
    }

    /// 重置实例 ROOT 账号，初始化账号权限（ResetRootAccount）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/72551>
    pub async fn reset_root_account(
        &self,
        request: crate::ResetRootAccountRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ResetRootAccount", request);
        self.execute_no_data(req).await
    }

    /// 校验云数据库实例的 ROOT 账号是否有足够的权限进行授权操作（VerifyRootAccount）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/17495>
    pub async fn verify_root_account(
        &self,
        request: crate::VerifyRootAccountRequest,
    ) -> SdkResult<SdkResponse<crate::VerifyRootAccountResponse>> {
        let req = new_sdk_request("VerifyRootAccount", request);
        self.execute(req).await
    }

    /// 开启密码轮转（CreateRotationPassword）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/108310>
    pub async fn create_rotation_password(
        &self,
        request: crate::CreateRotationPasswordRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("CreateRotationPassword", request);
        self.execute_no_data(req).await
    }

    /// 关闭实例账户密码轮转（DeleteRotationPassword）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/108309>
    pub async fn delete_rotation_password(
        &self,
        request: crate::DeleteRotationPasswordRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteRotationPassword", request);
        self.execute_no_data(req).await
    }

    /// 手动刷新轮转密码（ResetPassword）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/108308>
    pub async fn reset_password(
        &self,
        request: crate::ResetPasswordRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ResetPassword", request);
        self.execute_no_data(req).await
    }

    /// 锁定云数据库 MySQL 账号（LockAccount）。
    ///
    /// 锁定后账号无法登录，并自动断开主实例所有存量连接，然后尝试依次断开 RO、DR 的存量链接。
    /// 仅本地盘实例（MySQL 5.7/8.0/8.4）支持。
    ///
    /// 官方文档目前没有列出业务参数，因此请求体为空对象。
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/142361>
    pub async fn lock_account(
        &self,
        request: crate::LockAccountRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("LockAccount", request);
        self.execute_no_data(req).await
    }

    /// 解锁云数据库 MySQL 账号（UnlockAccount）。
    ///
    /// 解锁后账号恢复正常登录。仅本地盘实例（MySQL 5.7/8.0/8.4）支持。
    ///
    /// 官方文档目前没有列出业务参数，因此请求体为空对象。
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/142360>
    pub async fn unlock_account(
        &self,
        request: crate::UnlockAccountRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("UnlockAccount", request);
        self.execute_no_data(req).await
    }
}
