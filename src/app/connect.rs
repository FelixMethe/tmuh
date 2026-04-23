use crate::app::preview::preview;
use crate::app::session_setup::ApplySessionConfigError;
use crate::domain::ListEntry;
use crate::infrastructure::session_config::{load, SessionConfigError};
use crate::infrastructure::tmux::{TmuxAttachSessionError, TmuxCreateSessionError};
use std::fmt;
use std::path::Path;

#[derive(Debug)]
pub enum ConnectError {
    Attach(TmuxAttachSessionError),
    Create(TmuxCreateSessionError),
    LoadSessionConfig(SessionConfigError),
    ApplySessionConfig(ApplySessionConfigError),
}

impl fmt::Display for ConnectError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConnectError::Attach(e) => write!(f, "failed to attach session: {e}"),
            ConnectError::Create(e) => write!(f, "failed to create session: {e}"),
            ConnectError::LoadSessionConfig(e) => {
                write!(f, "failed to load session config: {e}")
            }
            ConnectError::ApplySessionConfig(e) => {
                write!(f, "failed to apply session config: {e}")
            }
        }
    }
}

impl std::error::Error for ConnectError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ConnectError::Attach(e) => Some(e),
            ConnectError::Create(e) => Some(e),
            ConnectError::LoadSessionConfig(e) => Some(e),
            ConnectError::ApplySessionConfig(e) => Some(e),
        }
    }
}

pub fn connect(entry: &ListEntry) -> Result<(), ConnectError> {
    match entry {
        ListEntry::Session(s) => {
            crate::infrastructure::tmux::attach_session(&s.name).map_err(ConnectError::Attach)
        }
        ListEntry::Directory(_) => {
            let info = preview(entry);

            match &info.session_config {
                Some(cfg_path) => {
                    let cfg = match load(Path::new(cfg_path)) {
                        Ok(cfg) => cfg,
                        Err(e) => {
                            log::error!("Failed to load config at {cfg_path}: {e}");
                            return Err(ConnectError::LoadSessionConfig(e));
                        }
                    };

                    let session_name = cfg.name.as_ref().unwrap_or(&info.session_name);
                    let path = cfg.root.as_ref().unwrap_or(&info.path);

                    crate::infrastructure::tmux::create_session(&session_name, &path)
                        .map_err(ConnectError::Create)?;

                    crate::app::session_setup::apply_session_config(
                        &session_name,
                        &path.as_str(),
                        &cfg,
                    )
                    .map_err(ConnectError::ApplySessionConfig)?;

                    crate::infrastructure::tmux::attach_session(&session_name)
                        .map_err(ConnectError::Attach)
                }
                None => {
                    crate::infrastructure::tmux::create_session(&info.session_name, &info.path)
                        .map_err(ConnectError::Create)?;

                    crate::infrastructure::tmux::attach_session(&info.session_name)
                        .map_err(ConnectError::Attach)
                }
            }
        }
    }
}
