use std::path::Path;

use crate::app::session_setup::{apply_session_config, ApplySessionConfigError};
use crate::domain::generate_session_name;
use crate::infrastructure::config::load_or_create;
use crate::infrastructure::session_config::{find, load};
use crate::infrastructure::tmux::{create_session, TmuxCreateSessionError};

#[derive(Debug)]
pub enum CreateSessionError {
    Tmux(TmuxCreateSessionError),
    Setup(ApplySessionConfigError),
}

impl std::fmt::Display for CreateSessionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Tmux(e) => write!(f, "tmux error: {e}"),
            Self::Setup(e) => write!(f, "session setup error: {e}"),
        }
    }
}

impl std::error::Error for CreateSessionError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Tmux(e) => Some(e),
            Self::Setup(e) => Some(e),
        }
    }
}

pub fn create_session_cmd(
    path: &str,
    name_override: Option<&str>,
) -> Result<(), CreateSessionError> {
    let config = load_or_create().unwrap_or_default();

    log::debug!(
        "tmuxinator_file_options: {:?}",
        config.project_tmuxinator_file_options
    );

    let (canonical) = match crate::infrastructure::git::get_root(path) {
        Ok(root) => root.clone(),
        Err(_) => path.to_string(),
    };

    let session_config_path = find(&canonical, &config.project_tmuxinator_file_options);

    if let Some(ref cfg) = session_config_path {
        log::info!(
            "Found session config for {}: {:?}",
            canonical.to_string(),
            cfg
        );
    } else {
        log::info!("No session config found for {}", canonical.to_string());
    }

    let session_config = match session_config_path {
        Some(ref cfg_path) => match load(Path::new(cfg_path)) {
            Ok(cfg) => Some(cfg),
            Err(e) => {
                log::error!("Failed to load session config from {}: {e}", cfg_path);
                None
            }
        },
        None => None,
    };

    let session_name = name_override
        .map(str::to_string)
        .or_else(|| session_config.as_ref().and_then(|c| c.name.clone()))
        .unwrap_or_else(|| generate_session_name(path));

    let root = session_config
        .as_ref()
        .and_then(|c| c.root.as_deref())
        .unwrap_or(path);

    create_session(&session_name, root).map_err(CreateSessionError::Tmux)?;

    if let Some(ref cfg) = session_config {
        if !cfg.windows.is_empty() {
            apply_session_config(&session_name, cfg, root).map_err(CreateSessionError::Setup)?;
        }
    }

    Ok(())
}
