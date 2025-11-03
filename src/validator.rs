use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ValidationError {
    #[error("invalid json: {0}")]
    Json(#[from] serde_json::Error),
    #[error("missing required field: {0}")]
    MissingField(&'static str),
}

#[derive(Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct FeedManifest {
    pub partner_code: String,
    pub schema_version: String,
    pub batch_id: String,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct ValidationReport {
    pub valid: bool,
    pub partner_code: String,
}

pub fn validate_manifest_json(raw: &str) -> Result<ValidationReport, ValidationError> {
    let parsed: FeedManifest = serde_json::from_str(raw)?;
    if parsed.partner_code.trim().is_empty() {
        return Err(ValidationError::MissingField("partner_code"));
    }
    if parsed.batch_id.trim().is_empty() {
        return Err(ValidationError::MissingField("batch_id"));
    }
    Ok(ValidationReport { valid: true, partner_code: parsed.partner_code })
}
