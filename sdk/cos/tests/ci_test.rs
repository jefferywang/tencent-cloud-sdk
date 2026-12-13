use anyhow::Result;
use tencent_cloud_cos::{
    ci::{
        CreateVirusJobConf, CreateVirusJobInput, CreateVirusJobRequest, DescribeMediaJobsOptions,
        DescribeMediaTemplatesOptions, DescribeMediaWorkflowsOptions,
    },
    is_cos_error,
};

mod common;

fn is_ci_unavailable(err: &tencent_cloud_cos::CosError) -> bool {
    is_cos_error(err).is_some_and(|e| {
        e.status_code == 403
            || e.code.contains("AccessDenied")
            || e.code.contains("NoSuchBucket")
            || e.code.contains("AuditingJobNotFound")
            || e.code.contains("MediaBucketUnBinded")
            || e.message.contains("CI")
            || e.message.contains("万象")
            || e.message.contains("not activated")
    })
}

/// 提交并查询病毒检测任务（需开通数据万象；未开通则跳过）
#[tokio::test]
async fn virus_detect_job() -> Result<()> {
    common::init_tracing();
    let client = common::get_client()?;

    let key = "sdk-it-ci/virus-detect.txt";
    client
        .object()
        .put(key, b"sdk ci virus detect smoke test".as_slice(), None)
        .await?;

    let req = CreateVirusJobRequest::builder()
        .input(CreateVirusJobInput::builder().object(key).build())
        .conf(CreateVirusJobConf::virus())
        .build();

    let create = match client.ci().create_virus_job(req).await {
        Ok(resp) => resp,
        Err(err) if is_ci_unavailable(&err) => {
            let _ = client.object().delete(key, None).await;
            eprintln!("skip virus_detect_job: CI not available ({err})");
            return Ok(());
        }
        Err(err) => {
            let _ = client.object().delete(key, None).await;
            return Err(err.into());
        }
    };

    assert_eq!(create.status_code, 200);
    assert!(!create.data.jobs_detail.job_id.is_empty());
    assert!(!create.data.jobs_detail.state.is_empty());

    let job_id = create.data.jobs_detail.job_id.clone();
    let describe = {
        let mut last_err = None;
        let mut described = None;
        for attempt in 0..5 {
            match client.ci().describe_virus_job(&job_id).await {
                Ok(resp) => {
                    described = Some(resp);
                    break;
                }
                Err(err) if is_ci_unavailable(&err) => {
                    let _ = client.object().delete(key, None).await;
                    eprintln!("skip virus_detect_job: CI not available ({err})");
                    return Ok(());
                }
                Err(err) => {
                    last_err = Some(err);
                    if attempt + 1 < 5 {
                        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
                    }
                }
            }
        }
        match described {
            Some(resp) => resp,
            None => {
                let _ = client.object().delete(key, None).await;
                return Err(last_err.expect("describe_virus_job failed").into());
            }
        }
    };
    assert_eq!(describe.status_code, 200);
    assert_eq!(describe.data.jobs_detail.job_id, job_id);

    let _ = client.object().delete(key, None).await;
    Ok(())
}

/// 查询工作流 / 模板 / 任务列表（只读；未开通 CI 则跳过）
#[tokio::test]
async fn media_workflow_template_job_list() -> Result<()> {
    common::init_tracing();
    let client = common::get_client()?;

    match client
        .ci()
        .describe_media_workflows(Some(
            DescribeMediaWorkflowsOptions::builder()
                .page_number(1)
                .page_size(10)
                .build(),
        ))
        .await
    {
        Ok(resp) => {
            assert_eq!(resp.status_code, 200);
        }
        Err(err) if is_ci_unavailable(&err) => {
            eprintln!("skip media_workflow_template_job_list: CI not available ({err})");
            return Ok(());
        }
        Err(err) => return Err(err.into()),
    }

    match client
        .ci()
        .describe_media_templates(Some(
            DescribeMediaTemplatesOptions::builder()
                .page_number(1)
                .page_size(10)
                .build(),
        ))
        .await
    {
        Ok(templates) => assert_eq!(templates.status_code, 200),
        Err(err) if is_ci_unavailable(&err) => {
            eprintln!("skip media_workflow_template_job_list: CI not available ({err})");
            return Ok(());
        }
        Err(err) => return Err(err.into()),
    }

    match client
        .ci()
        .describe_media_jobs(
            DescribeMediaJobsOptions::builder()
                .tag("Transcode")
                .size(10)
                .build(),
        )
        .await
    {
        Ok(jobs) => assert_eq!(jobs.status_code, 200),
        Err(err) if is_ci_unavailable(&err) => {
            eprintln!("skip media_workflow_template_job_list: CI not available ({err})");
            return Ok(());
        }
        Err(err) => return Err(err.into()),
    }

    match client.ci().describe_inventory_trigger_jobs(None).await {
        Ok(inventory) => assert_eq!(inventory.status_code, 200),
        Err(err) if is_ci_unavailable(&err) => {
            eprintln!("skip media_workflow_template_job_list: CI not available ({err})");
            return Ok(());
        }
        Err(err) => return Err(err.into()),
    }

    Ok(())
}
