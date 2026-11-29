//! 图片处理请求校验（同步 + 异步）

use crate::{
    CosError, CosResult, Validate,
    ci::{
        AddImageStyleRequest, CreateImageInspectJobRequest, CreatePicProcessJobRequest,
        CreatePicProcessTemplateRequest, DeleteImageStyleRequest, OpenOriginProtectRequest,
        PicOperations, PutImageSlimRequest, SetHotLinkRequest, UpdatePicProcessQueueRequest,
    },
    ensure_non_empty, ensure_non_empty_str,
};

impl Validate for PicOperations {
    fn validate(&self) -> CosResult<()> {
        if self.rules.is_empty() {
            return Err(CosError::InvalidParameter(
                "PicOperations.rules must not be empty".into(),
            ));
        }
        for (i, rule) in self.rules.iter().enumerate() {
            ensure_non_empty_str(&rule.fileid, &format!("rules[{i}].fileid"))?;
            ensure_non_empty_str(&rule.rule, &format!("rules[{i}].rule"))?;
        }
        Ok(())
    }
}

impl Validate for AddImageStyleRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.style_name, "StyleName")?;
        ensure_non_empty_str(&self.style_body, "StyleBody")?;
        Ok(())
    }
}

impl Validate for DeleteImageStyleRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.style_name, "StyleName")?;
        Ok(())
    }
}

impl Validate for PutImageSlimRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.slim_mode, "SlimMode")?;
        Ok(())
    }
}

impl Validate for SetHotLinkRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.hotlink_type, "Type")?;
        let t = self.hotlink_type.as_str();
        if !matches!(t, "white" | "black" | "off") {
            return Err(CosError::InvalidParameter(
                "Type must be white, black, or off".into(),
            ));
        }
        if t != "off" {
            ensure_non_empty(&self.url, "Url")?;
        }
        Ok(())
    }
}

impl Validate for OpenOriginProtectRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty(&self.suffixs.suffix, "Suffixs.Suffix")?;
        Ok(())
    }
}

impl Validate for CreatePicProcessTemplateRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.tag, "Tag")?;
        ensure_non_empty_str(&self.name, "Name")?;
        ensure_non_empty_str(&self.pic_process.process_rule, "ProcessRule")?;
        Ok(())
    }
}

impl Validate for UpdatePicProcessQueueRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.name, "Name")?;
        ensure_non_empty_str(&self.state, "State")?;
        Ok(())
    }
}

impl Validate for CreatePicProcessJobRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.tag, "Tag")?;
        ensure_non_empty_str(&self.input.object, "Input.Object")?;
        if self
            .operation
            .template_id
            .as_ref()
            .is_none_or(|s| s.is_empty())
            && self
                .operation
                .pic_process
                .as_ref()
                .is_none_or(|p| p.process_rule.is_empty())
        {
            return Err(CosError::InvalidParameter(
                "Operation.TemplateId or Operation.PicProcess.ProcessRule is required".into(),
            ));
        }
        if self.operation.output.is_none() {
            return Err(CosError::InvalidParameter(
                "Operation.Output is required".into(),
            ));
        }
        Ok(())
    }
}

impl Validate for CreateImageInspectJobRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.tag, "Tag")?;
        ensure_non_empty_str(&self.input.object, "Input.Object")?;
        Ok(())
    }
}
