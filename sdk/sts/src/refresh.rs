//! STS 临时凭证自动刷新。

use tencent_cloud_common::{Credential, CredentialHandle, SdkResult, spawn_auto_refresh};

use crate::{AssumeRoleRequest, Client, GetFederationTokenRequest};

/// 会在到期前自动刷新的 STS 临时凭证。
///
/// 把 [`RefreshingCredential::handle`] 注入 CVM、COS 等客户端后，后续请求会使用刷新后的密钥。
/// 刷新任务在所有 handle 引用释放后结束。当前线程没有 Tokio runtime 时，申请接口返回错误。
/// 刷新失败会保留当前密钥并记到 handle 上；到期后签名返回 [`SdkError::CredentialExpired`](tencent_cloud_common::SdkError::CredentialExpired)。
///
/// ```no_run
/// use tencent_cloud_sts::{AssumeRoleRequest, StsClient, Credential, Region};
///
/// # async fn demo() -> tencent_cloud_sts::SdkResult<()> {
/// let sts = StsClient::new(Credential::new("AKIDxxx", "xxx"), Region::Guangzhou)?;
/// let refreshing = sts
///     .assume_role_refreshing(
///         AssumeRoleRequest::builder()
///             .role_arn("qcs::cam::uin/12345678:roleName/testRoleName")
///             .role_session_name("cts")
///             .build(),
///     )
///     .await?;
/// let handle = refreshing.handle();
/// # let _ = handle;
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone)]
pub struct RefreshingCredential {
    handle: CredentialHandle,
    expired_time: i64,
}

impl RefreshingCredential {
    /// 当前共享句柄，可注入其他产品客户端。
    pub fn handle(&self) -> CredentialHandle {
        self.handle.clone()
    }

    /// 当前凭证快照。
    pub fn credential(&self) -> Credential {
        self.handle.snapshot()
    }

    /// 当前过期时间（Unix 秒）。
    ///
    /// 自动刷新成功后会跟随共享句柄上的最新到期点。
    pub fn expired_time(&self) -> i64 {
        self.handle.expired_time().unwrap_or(self.expired_time)
    }
}

impl Client {
    /// 扮演角色，并在临时凭证到期前自动刷新。
    pub async fn assume_role_refreshing(
        &self,
        request: AssumeRoleRequest,
    ) -> SdkResult<RefreshingCredential> {
        let resp = self.assume_role(request.clone()).await?;
        let expired_time = resp.expired_time;
        let handle = Credential::from(&resp.credentials).into_handle();
        let client = self.clone();
        spawn_auto_refresh(&handle, expired_time, move || {
            let client = client.clone();
            let request = request.clone();
            async move {
                let resp = client.assume_role(request).await?;
                Ok((Credential::from(&resp.credentials), resp.expired_time))
            }
        })?;
        Ok(RefreshingCredential {
            handle,
            expired_time,
        })
    }

    /// 申请联合身份临时凭证，并在到期前自动刷新。
    pub async fn get_federation_token_refreshing(
        &self,
        request: GetFederationTokenRequest,
    ) -> SdkResult<RefreshingCredential> {
        let resp = self.get_federation_token(request.clone()).await?;
        let expired_time = resp.expired_time;
        let handle = Credential::from(&resp.credentials).into_handle();
        let client = self.clone();
        spawn_auto_refresh(&handle, expired_time, move || {
            let client = client.clone();
            let request = request.clone();
            async move {
                let resp = client.get_federation_token(request).await?;
                Ok((Credential::from(&resp.credentials), resp.expired_time))
            }
        })?;
        Ok(RefreshingCredential {
            handle,
            expired_time,
        })
    }
}
