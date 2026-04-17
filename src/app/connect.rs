use crate::domain::{EntryKind, PreviewInfo};
use crate::infrastructure::tmux::{TmuxAttachSessionError, TmuxCreateSessionError};
use crate::infrastructure::tmuxinator::{TmuxinatorParseError, TmuxinatorStartError};
use std::fmt;

#[derive(Debug)]
pub enum ConnectError {
    Attach(TmuxAttachSessionError),
    Create(TmuxCreateSessionError),
    TmuxinatorStart(TmuxinatorStartError),
    TmuxinatorParse(TmuxinatorParseError),
}

impl fmt::Display for ConnectError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConnectError::Attach(e) => write!(f, "failed to attach session: {e}"),
            ConnectError::Create(e) => write!(f, "failed to create session: {e}"),
            ConnectError::TmuxinatorStart(e) => write!(f, "failed to start tmuxinator: {e}"),
            ConnectError::TmuxinatorParse(e) => write!(f, "failed to parse tmuxinator config: {e}"),
        }
    }
}

impl std::error::Error for ConnectError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ConnectError::Attach(e) => Some(e),
            ConnectError::Create(e) => Some(e),
            ConnectError::TmuxinatorStart(e) => Some(e),
            ConnectError::TmuxinatorParse(e) => Some(e),
        }
    }
}

#[derive(Debug, PartialEq)]
enum ConnectAction {
    Attach {
        session_name: String,
    },
    StartTmuxinatorThenAttach {
        config_path: String,
        session_name: String,
    },
    CreateThenAttach {
        session_name: String,
        path: String,
    },
}

fn decide(info: &PreviewInfo) -> ConnectAction {
    match info.kind {
        EntryKind::Session => ConnectAction::Attach {
            session_name: info.session_name.clone(),
        },
        EntryKind::Dir => match &info.tmuxinator_config {
            Some(cfg) => {
                let name = crate::infrastructure::tmuxinator::parse_name(cfg)
                    .ok()
                    .flatten()
                    .unwrap_or_else(|| info.session_name.clone());
                ConnectAction::StartTmuxinatorThenAttach {
                    config_path: cfg.clone(),
                    session_name: name,
                }
            }
            None => ConnectAction::CreateThenAttach {
                session_name: info.session_name.clone(),
                path: info.path.clone(),
            },
        },
    }
}

pub fn connect(path: &str) -> Result<(), ConnectError> {
    let info = crate::app::preview::preview(path);

    match decide(&info) {
        ConnectAction::Attach { session_name } => {
            crate::infrastructure::tmux::attach_session(&session_name).map_err(ConnectError::Attach)
        }
        ConnectAction::StartTmuxinatorThenAttach {
            config_path,
            session_name,
        } => {
            crate::infrastructure::tmuxinator::start_with_config(&config_path)
                .map_err(ConnectError::TmuxinatorStart)?;
            crate::infrastructure::tmux::attach_session(&session_name).map_err(ConnectError::Attach)
        }
        ConnectAction::CreateThenAttach { session_name, path } => {
            crate::infrastructure::tmux::create_session(&session_name, &path)
                .map_err(ConnectError::Create)?;
            crate::infrastructure::tmux::attach_session(&session_name).map_err(ConnectError::Attach)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir_info(path: &str, session_name: &str, tmuxinator_config: Option<String>) -> PreviewInfo {
        PreviewInfo {
            kind: EntryKind::Dir,
            path: path.to_string(),
            session_name: session_name.to_string(),
            git_root: None,
            tmuxinator_config,
        }
    }

    fn session_info(session_name: &str) -> PreviewInfo {
        PreviewInfo {
            kind: EntryKind::Session,
            path: "/some/path".to_string(),
            session_name: session_name.to_string(),
            git_root: None,
            tmuxinator_config: None,
        }
    }

    #[test]
    fn active_session_attaches_directly() {
        let info = session_info("myproj");
        assert_eq!(
            decide(&info),
            ConnectAction::Attach {
                session_name: "myproj".to_string()
            }
        );
    }

    #[test]
    fn dir_without_tmuxinator_creates_and_attaches() {
        let info = dir_info("/home/user/myproj", "myproj", None);
        assert_eq!(
            decide(&info),
            ConnectAction::CreateThenAttach {
                session_name: "myproj".to_string(),
                path: "/home/user/myproj".to_string(),
            }
        );
    }

    #[test]
    fn dir_with_named_tmuxinator_uses_yaml_name() {
        let dir = tempfile::tempdir().unwrap();
        let cfg = format!("{}/tmuxinator.yml", dir.path().to_str().unwrap());
        std::fs::write(&cfg, "name: bar\nwindows:\n  - editor: vim\n").unwrap();
        let info = dir_info("/home/user/bar", "bar", Some(cfg.clone()));
        assert_eq!(
            decide(&info),
            ConnectAction::StartTmuxinatorThenAttach {
                config_path: cfg,
                session_name: "bar".to_string(),
            }
        );
    }

    #[test]
    fn dir_with_unnamed_tmuxinator_falls_back_to_generated_name() {
        let dir = tempfile::tempdir().unwrap();
        let cfg = format!("{}/tmuxinator.yml", dir.path().to_str().unwrap());
        std::fs::write(&cfg, "windows:\n  - editor: vim\n").unwrap();
        let info = dir_info("/home/user/proj", "proj", Some(cfg.clone()));
        assert_eq!(
            decide(&info),
            ConnectAction::StartTmuxinatorThenAttach {
                config_path: cfg,
                session_name: "proj".to_string(),
            }
        );
    }
}
