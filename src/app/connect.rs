use crate::app::preview::preview;
use crate::domain::ListEntry;
use crate::infrastructure::tmux::{TmuxAttachSessionError, TmuxCreateSessionError};
use crate::infrastructure::tmuxinator::TmuxinatorStartError;
use std::fmt;

#[derive(Debug)]
pub enum ConnectError {
    Attach(TmuxAttachSessionError),
    Create(TmuxCreateSessionError),
    TmuxinatorStart(TmuxinatorStartError),
}

impl fmt::Display for ConnectError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConnectError::Attach(e) => write!(f, "failed to attach session: {e}"),
            ConnectError::Create(e) => write!(f, "failed to create session: {e}"),
            ConnectError::TmuxinatorStart(e) => write!(f, "failed to start tmuxinator: {e}"),
        }
    }
}

impl std::error::Error for ConnectError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ConnectError::Attach(e) => Some(e),
            ConnectError::Create(e) => Some(e),
            ConnectError::TmuxinatorStart(e) => Some(e),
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

fn decide(entry: &ListEntry) -> ConnectAction {
    match entry {
        ListEntry::Session(session_entry) => ConnectAction::Attach {
            session_name: session_entry.name.clone(),
        },
        ListEntry::Directory(_) => {
            let info = preview(entry);

            match &info.tmuxinator_config {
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
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{ActiveSession, Directory};

    fn session_entry(name: &str, root: &str) -> ListEntry {
        ListEntry::Session(ActiveSession {
            name: name.to_string(),
            root: root.to_string(),
        })
    }

    fn dir_entry(path: &str) -> ListEntry {
        ListEntry::Directory(Directory {
            path: path.to_string(),
            short_path: path.to_string(),
        })
    }

    #[test]
    fn session_entry_attaches_by_name() {
        let entry = session_entry("my-session", "/some/path");
        assert_eq!(
            decide(&entry),
            ConnectAction::Attach {
                session_name: "my-session".to_string()
            }
        );
    }

    #[test]
    fn directory_without_tmuxinator_creates_then_attaches() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().to_str().unwrap();
        let entry = dir_entry(path);
        let expected_name = crate::domain::generate_session_name(path);
        assert!(matches!(
            decide(&entry),
            ConnectAction::CreateThenAttach { ref session_name, .. } if session_name == &expected_name
        ));
    }

    #[test]
    fn directory_with_named_tmuxinator_config_uses_yaml_name() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().to_str().unwrap();
        std::fs::write(
            format!("{p}/.tmuxinator.yml"),
            "name: my-proj\nwindows:\n  - editor: vim\n",
        )
        .unwrap();
        let entry = dir_entry(p);
        assert!(matches!(
            decide(&entry),
            ConnectAction::StartTmuxinatorThenAttach { ref session_name, .. } if session_name == "my-proj"
        ));
    }

    #[test]
    fn directory_with_unnamed_tmuxinator_config_falls_back_to_generated_name() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().to_str().unwrap();
        std::fs::write(
            format!("{p}/.tmuxinator.yml"),
            "root: /some/path\nwindows:\n  - editor: vim\n",
        )
        .unwrap();
        let entry = dir_entry(p);
        let expected_name = crate::domain::generate_session_name(p);
        assert!(matches!(
            decide(&entry),
            ConnectAction::StartTmuxinatorThenAttach { ref session_name, .. } if session_name == &expected_name
        ));
    }
}

pub fn connect(entry: &ListEntry) -> Result<(), ConnectError> {
    match decide(&entry) {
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
