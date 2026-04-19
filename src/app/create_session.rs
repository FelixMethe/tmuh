use std::path::Path;

use crate::domain::generate_session_name;
use crate::infrastructure::config::load_or_create;
use crate::infrastructure::session_config::{find, load};
use crate::infrastructure::tmux::{create_session, TmuxCreateSessionError};

#[derive(Debug)]
pub enum CreateSessionError {
    Tmux(TmuxCreateSessionError),
}

impl std::fmt::Display for CreateSessionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Tmux(e) => write!(f, "tmux error: {e}"),
        }
    }
}

impl std::error::Error for CreateSessionError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Tmux(e) => Some(e),
        }
    }
}

pub fn create_session_cmd(path: &str, name_override: Option<&str>) -> Result<(), CreateSessionError> {
    let config = load_or_create().unwrap_or_default();

    let session_config = find(path, &config.project_tmuxinator_file_options)
        .and_then(|cfg_path| load(Path::new(&cfg_path)).ok());

    let session_name = name_override
        .map(str::to_string)
        .or_else(|| session_config.as_ref().and_then(|c| c.name.clone()))
        .unwrap_or_else(|| generate_session_name(path));

    let root = session_config
        .as_ref()
        .and_then(|c| c.root.as_deref())
        .unwrap_or(path);

    create_session(&session_name, root).map_err(CreateSessionError::Tmux)
}
