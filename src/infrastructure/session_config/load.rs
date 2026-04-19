use std::{fs, path::Path};

use crate::domain::session_config::SessionConfig;

use super::error::SessionConfigError;

pub fn load(path: &Path) -> Result<SessionConfig, SessionConfigError> {
    let content = fs::read_to_string(path)?;
    let config: SessionConfig = serde_yaml::from_str(&content)?;
    log::debug!("loaded session config from {}", path.display());
    Ok(config)
}
