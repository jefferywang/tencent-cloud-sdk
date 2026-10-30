use anyhow::Result;
use tencent_cloud_common::Credential;
use tencent_cloud_cos::{BaseUrl, CosClient, Region, batch::ListJobsOptions};

mod common;

fn get_batch_client() -> Result<Option<(CosClient, String)>> {
    let uin = match std::env::var("TENCENT_UIN") {
        Ok(v) if !v.is_empty() => v,
        _ => return Ok(None),
    };
    let appid = match std::env::var("TENCENT_COS_APPID").or_else(|_| std::env::var("TENCENT_APPID"))
    {
        Ok(v) if !v.is_empty() => v,
        _ => {
            // 尝试从 bucket 名解析 APPID：examplebucket-1250000000
            let bucket = std::env::var("TENCENT_COS_BUCKET")?;
            bucket
                .rsplit_once('-')
                .map(|(_, id)| id.to_string())
                .ok_or_else(|| anyhow::anyhow!("cannot parse appid from TENCENT_COS_BUCKET"))?
        }
    };

    let secret_id = std::env::var("TENCENT_SECRET_ID")?;
    let secret_key = std::env::var("TENCENT_SECRET_KEY")?;
    let region = std::env::var("TENCENT_COS_REGION").unwrap_or_else(|_| "ap-shanghai".into());
    let region: Region = region.parse()?;

    let credential = Credential::builder()
        .secret_id(secret_id)
        .secret_key(secret_key)
        .build();
    let base_url = BaseUrl::batch_only(uin, region, true);
    let client = CosClient::builder()
        .credential(credential)
        .base_url(base_url)
        .build()?;
    Ok(Some((client, appid)))
}

/// ListJobs（需设置 TENCENT_UIN；未设置则跳过）
#[tokio::test]
async fn list_batch_jobs() -> Result<()> {
    common::init_tracing();
    let Some((client, appid)) = get_batch_client()? else {
        eprintln!("skip list_batch_jobs: TENCENT_UIN not set");
        return Ok(());
    };

    let resp = client
        .batch()
        .list_jobs(
            &appid,
            Some(ListJobsOptions::builder().max_results(10).build()),
        )
        .await?;
    assert_eq!(resp.status_code, 200);
    Ok(())
}
