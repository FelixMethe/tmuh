use crate::domain::{generate_session_name, Config, ListEntry, PreviewInfo, PreviewInfoKind};
use crate::infrastructure::config::load_or_create;
use crate::infrastructure::session_config::find;
use crate::infrastructure::tmux::TmuxSession;

pub fn preview(entry: &ListEntry) -> PreviewInfo {
    let config = match load_or_create() {
        Ok(c) => c,
        Err(e) => {
            log::error!("Failed to load config, using defaults: {e}");
            Config::default()
        }
    };

    let path = entry.path();

    let (canonical, git_root) = match crate::infrastructure::git::get_root(path) {
        Ok(root) => (root.clone(), Some(root)),
        Err(_) => (path.to_string(), None),
    };

    let session_config_path = find(&canonical, &config.session_config_paths);

    let sessions = match crate::infrastructure::tmux::list_sessions() {
        Ok(s) => s,
        Err(e) => {
            log::error!("Error querying tmux: {e}");
            Vec::new()
        }
    };

    if let ListEntry::Session(s) = entry {
        return PreviewInfo {
            kind: PreviewInfoKind::Session,
            path: canonical,
            session_name: s.name.clone(),
            git_root,
            session_config: session_config_path,
        };
    }

    if let Some(session) = resolve_session(&sessions, &canonical) {
        return PreviewInfo {
            kind: PreviewInfoKind::Session,
            path: canonical,
            session_name: session.name.clone(),
            git_root,
            session_config: session_config_path,
        };
    }

    PreviewInfo {
        kind: PreviewInfoKind::Dir,
        path: canonical,
        session_name: generate_session_name(path),
        git_root,
        session_config: session_config_path,
    }
}

fn resolve_session<'a>(sessions: &'a [TmuxSession], canonical: &str) -> Option<&'a TmuxSession> {
    sessions.iter().find(|s| s.path == canonical)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session(name: &str, path: &str) -> TmuxSession {
        TmuxSession {
            name: name.to_string(),
            path: path.to_string(),
        }
    }

    // ── resolve_session ─────────────────────────────────────────────────────

    #[test]
    fn empty_sessions_returns_none() {
        assert!(resolve_session(&[], "/some/path").is_none());
    }

    #[test]
    fn matching_path_returns_session() {
        let sessions = vec![session("myproj", "/home/user/myproj")];
        let result = resolve_session(&sessions, "/home/user/myproj");
        assert!(result.is_some());
        assert_eq!(result.unwrap().name, "myproj");
    }

    #[test]
    fn nonmatching_path_returns_none() {
        let sessions = vec![session("other", "/home/user/other")];
        assert!(resolve_session(&sessions, "/home/user/myproj").is_none());
    }

    #[test]
    fn first_match_wins() {
        let sessions = vec![
            session("first", "/home/user/proj"),
            session("second", "/home/user/proj"),
        ];
        let result = resolve_session(&sessions, "/home/user/proj");
        assert_eq!(result.unwrap().name, "first");
    }
}
