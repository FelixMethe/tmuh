use crate::domain::{generate_session_name, Config, ListEntry, PreviewInfo, PreviewInfoKind};
use crate::infrastructure::config::load_or_create;
use crate::infrastructure::tmux::TmuxSession;

use std::path::Path;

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

    let tmuxinator_config =
        find_tmuxinator_config(&canonical, &config.project_tmuxinator_file_options);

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
            tmuxinator_config,
        };
    }

    if let Some(session) = resolve_session(&sessions, &canonical) {
        return PreviewInfo {
            kind: PreviewInfoKind::Session,
            path: canonical,
            session_name: session.name.clone(),
            git_root,
            tmuxinator_config,
        };
    }

    PreviewInfo {
        kind: PreviewInfoKind::Dir,
        path: canonical,
        session_name: generate_session_name(path),
        git_root,
        tmuxinator_config,
    }
}

fn find_tmuxinator_config(canonical: &str, options: &[String]) -> Option<String> {
    for option in options {
        let candidate = format!("{canonical}/{option}");
        if Path::new(&candidate).exists() {
            return Some(candidate);
        }
    }
    None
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

    // ── find_tmuxinator_config ──────────────────────────────────────────────

    #[test]
    fn no_options_returns_none() {
        assert!(find_tmuxinator_config("/some/path", &[]).is_none());
    }

    #[test]
    fn nonexistent_files_returns_none() {
        let options = vec![".tmuxinator.yml".to_string()];
        assert!(find_tmuxinator_config("/nonexistent/path/xyz", &options).is_none());
    }

    #[test]
    fn first_existing_wins() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().to_str().unwrap();
        std::fs::write(format!("{p}/.tmuxinator.yml"), "").unwrap();
        std::fs::write(format!("{p}/.tmuxinator.conf"), "").unwrap();
        let options = vec![
            ".tmuxinator.yml".to_string(),
            ".tmuxinator.conf".to_string(),
        ];
        assert_eq!(
            find_tmuxinator_config(p, &options),
            Some(format!("{p}/.tmuxinator.yml"))
        );
    }

    #[test]
    fn second_wins_when_first_missing() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().to_str().unwrap();
        std::fs::write(format!("{p}/.tmuxinator.conf"), "").unwrap();
        let options = vec![
            ".tmuxinator.yml".to_string(),
            ".tmuxinator.conf".to_string(),
        ];
        assert_eq!(
            find_tmuxinator_config(p, &options),
            Some(format!("{p}/.tmuxinator.conf"))
        );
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
