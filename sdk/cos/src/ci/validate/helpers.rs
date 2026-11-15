//! CI 请求校验

use crate::{
    CosResult,
    ci::{
        AudioAuditingInput, CiAuditingUserInfo, DocumentAuditingConf, DocumentAuditingInput,
        ImageAuditingInput, LiveAuditingConf, LiveAuditingInput, TextAuditingConf,
        TextAuditingInput, TextAuditingJobConf, VideoAuditingInput, WebpageAuditingConf,
        WebpageAuditingInput,
    },
    ensure_exclusive, ensure_in_range, ensure_max_str_len, ensure_non_empty_str, ensure_one_of,
};

pub(super) fn ensure_http_callback(url: &str, field: &str) -> CosResult<()> {
    ensure_non_empty_str(url, field)?;
    if !(url.starts_with("http://") || url.starts_with("https://")) {
        return Err(crate::CosError::InvalidParameter(format!(
            "{field} must start with http:// or https://"
        )));
    }
    Ok(())
}

pub(super) fn ensure_opt_max_len(value: Option<&str>, max: usize, field: &str) -> CosResult<()> {
    if let Some(value) = value {
        ensure_max_str_len(value, max, field)?;
    }
    Ok(())
}

pub(super) fn validate_image_input(input: &ImageAuditingInput, index: usize) -> CosResult<()> {
    let has_content = input.content.as_ref().is_some_and(|s| !s.is_empty());
    let has_object = input.object.as_ref().is_some_and(|s| !s.is_empty());
    let has_url = input.url.as_ref().is_some_and(|s| !s.is_empty());
    if !(has_content || has_object || has_url) {
        return Err(crate::CosError::InvalidParameter(format!(
            "Input[{index}] requires one of Content, Object or Url"
        )));
    }
    ensure_opt_max_len(
        input.data_id.as_deref(),
        512,
        &format!("Input[{index}].DataId"),
    )?;
    if let Some(max_frames) = input.max_frames {
        ensure_in_range(
            &max_frames,
            1..=i32::MAX,
            &format!("Input[{index}].MaxFrames"),
        )?;
    }
    if let Some(flag) = input.large_image_detect {
        ensure_in_range(&flag, 0..=1, &format!("Input[{index}].LargeImageDetect"))?;
    }
    if let Some(info) = &input.user_info {
        for (field, value) in [
            ("TokenId", info.token_id.as_deref()),
            ("Nickname", info.nickname.as_deref()),
            ("DeviceId", info.device_id.as_deref()),
            ("AppId", info.app_id.as_deref()),
            ("Room", info.room.as_deref()),
            ("IP", info.ip.as_deref()),
            ("Type", info.r#type.as_deref()),
            ("ReceiveTokenId", info.receive_token_id.as_deref()),
            ("Gender", info.gender.as_deref()),
            ("Level", info.level.as_deref()),
            ("Role", info.role.as_deref()),
        ] {
            ensure_opt_max_len(value, 128, &format!("Input[{index}].UserInfo.{field}"))?;
        }
    }
    Ok(())
}

pub(super) fn validate_video_input(input: &VideoAuditingInput) -> CosResult<()> {
    let has_object = input.object.as_ref().is_some_and(|s| !s.is_empty());
    let has_url = input.url.as_ref().is_some_and(|s| !s.is_empty());
    ensure_exclusive(
        has_object,
        has_url,
        "Input requires either Object or Url, exclusive",
    )?;
    ensure_opt_max_len(input.data_id.as_deref(), 512, "Input.DataId")?;
    if let Some(info) = &input.user_info {
        validate_auditing_user_info(info, "Input.UserInfo")?;
    }
    Ok(())
}

pub(super) fn validate_live_input(input: &LiveAuditingInput) -> CosResult<()> {
    ensure_non_empty_str(&input.url, "Input.Url")?;
    ensure_opt_max_len(input.data_id.as_deref(), 512, "Input.DataId")?;
    if let Some(info) = &input.user_info {
        validate_auditing_user_info(info, "Input.UserInfo")?;
    }
    Ok(())
}

pub(super) fn validate_live_conf(conf: &LiveAuditingConf) -> CosResult<()> {
    ensure_non_empty_str(&conf.biz_type, "Conf.BizType")?;
    if let Some(callback) = conf.callback.as_deref() {
        ensure_http_callback(callback, "Conf.Callback")?;
    }
    if let Some(callback_type) = conf.callback_type {
        ensure_in_range(&callback_type, 1..=2, "Conf.CallbackType")?;
    }
    Ok(())
}

pub(super) fn validate_audio_input(input: &AudioAuditingInput) -> CosResult<()> {
    let has_object = input.object.as_ref().is_some_and(|s| !s.is_empty());
    let has_url = input.url.as_ref().is_some_and(|s| !s.is_empty());
    ensure_exclusive(
        has_object,
        has_url,
        "Input requires either Object or Url, exclusive",
    )?;
    ensure_opt_max_len(input.data_id.as_deref(), 512, "Input.DataId")?;
    if let Some(info) = &input.user_info {
        validate_auditing_user_info(info, "Input.UserInfo")?;
    }
    Ok(())
}

pub(super) fn validate_text_job_input(input: &TextAuditingInput) -> CosResult<()> {
    let has_object = input.object.as_ref().is_some_and(|s| !s.is_empty());
    let has_url = input.url.as_ref().is_some_and(|s| !s.is_empty());
    ensure_exclusive(
        has_object,
        has_url,
        "Input requires either Object or Url, exclusive",
    )?;
    ensure_opt_max_len(input.data_id.as_deref(), 512, "Input.DataId")?;
    if let Some(info) = &input.user_info {
        validate_auditing_user_info(info, "Input.UserInfo")?;
    }
    Ok(())
}

pub(super) fn validate_text_conf(conf: &TextAuditingConf) -> CosResult<()> {
    if let Some(callback) = conf.callback.as_deref() {
        ensure_http_callback(callback, "Conf.Callback")?;
    }
    if let Some(version) = conf.callback_version.as_deref() {
        ensure_one_of(version, &["Simple", "Detail"], "Conf.CallbackVersion")?;
    }
    if let Some(callback_type) = conf.callback_type {
        ensure_in_range(&callback_type, 1..=2, "Conf.CallbackType")?;
    }
    Ok(())
}

pub(super) fn validate_text_job_conf(conf: &TextAuditingJobConf) -> CosResult<()> {
    if let Some(callback) = conf.callback.as_deref() {
        ensure_http_callback(callback, "Conf.Callback")?;
    }
    if let Some(version) = conf.callback_version.as_deref() {
        ensure_one_of(version, &["Simple", "Detail"], "Conf.CallbackVersion")?;
    }
    if let Some(callback_type) = conf.callback_type {
        ensure_in_range(&callback_type, 1..=2, "Conf.CallbackType")?;
    }
    if let Some(freeze) = &conf.freeze {
        if let Some(score) = freeze.porn_score {
            ensure_in_range(&score, 0..=100, "Conf.Freeze.PornScore")?;
        }
        if let Some(score) = freeze.ads_score {
            ensure_in_range(&score, 0..=100, "Conf.Freeze.AdsScore")?;
        }
        if let Some(score) = freeze.illegal_score {
            ensure_in_range(&score, 0..=100, "Conf.Freeze.IllegalScore")?;
        }
        if let Some(score) = freeze.abuse_score {
            ensure_in_range(&score, 0..=100, "Conf.Freeze.AbuseScore")?;
        }
    }
    Ok(())
}

pub(super) fn validate_document_input(input: &DocumentAuditingInput) -> CosResult<()> {
    let has_object = input.object.as_ref().is_some_and(|s| !s.is_empty());
    let has_url = input.url.as_ref().is_some_and(|s| !s.is_empty());
    ensure_exclusive(
        has_object,
        has_url,
        "Input requires either Object or Url, exclusive",
    )?;
    ensure_opt_max_len(input.data_id.as_deref(), 512, "Input.DataId")?;
    if let Some(info) = &input.user_info {
        validate_auditing_user_info(info, "Input.UserInfo")?;
    }
    Ok(())
}

pub(super) fn validate_document_conf(conf: &DocumentAuditingConf) -> CosResult<()> {
    if let Some(callback) = conf.callback.as_deref() {
        ensure_http_callback(callback, "Conf.Callback")?;
    }
    if let Some(callback_type) = conf.callback_type {
        ensure_in_range(&callback_type, 1..=2, "Conf.CallbackType")?;
    }
    if let Some(freeze) = &conf.freeze {
        if let Some(score) = freeze.porn_score {
            ensure_in_range(&score, 0..=100, "Conf.Freeze.PornScore")?;
        }
        if let Some(score) = freeze.ads_score {
            ensure_in_range(&score, 0..=100, "Conf.Freeze.AdsScore")?;
        }
    }
    Ok(())
}

pub(super) fn validate_webpage_input(input: &WebpageAuditingInput) -> CosResult<()> {
    ensure_non_empty_str(&input.url, "Input.Url")?;
    ensure_opt_max_len(input.data_id.as_deref(), 512, "Input.DataId")?;
    if let Some(info) = &input.user_info {
        validate_auditing_user_info(info, "Input.UserInfo")?;
    }
    Ok(())
}

pub(super) fn validate_webpage_conf(conf: &WebpageAuditingConf) -> CosResult<()> {
    if let Some(callback) = conf.callback.as_deref() {
        ensure_http_callback(callback, "Conf.Callback")?;
    }
    Ok(())
}

pub(super) fn validate_auditing_user_info(
    info: &CiAuditingUserInfo,
    prefix: &str,
) -> CosResult<()> {
    for (field, value) in [
        ("TokenId", info.token_id.as_deref()),
        ("Nickname", info.nickname.as_deref()),
        ("DeviceId", info.device_id.as_deref()),
        ("AppId", info.app_id.as_deref()),
        ("Room", info.room.as_deref()),
        ("IP", info.ip.as_deref()),
        ("Type", info.r#type.as_deref()),
        ("ReceiveTokenId", info.receive_token_id.as_deref()),
        ("Gender", info.gender.as_deref()),
        ("Level", info.level.as_deref()),
        ("Role", info.role.as_deref()),
    ] {
        ensure_opt_max_len(value, 128, &format!("{prefix}.{field}"))?;
    }
    Ok(())
}

/// 校验查询视频审核任务的 `jobId`（逗号分隔，1..=10 个）
pub(crate) fn validate_video_auditing_job_ids(job_id: &str) -> CosResult<()> {
    ensure_non_empty_str(job_id, "job_id")?;
    let count = job_id
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .count();
    if !(1..=10).contains(&count) {
        return Err(crate::CosError::InvalidParameter(
            "job_id must contain 1 to 10 ids separated by commas".into(),
        ));
    }
    Ok(())
}
