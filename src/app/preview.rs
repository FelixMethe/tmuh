use crate::domain::{generate_session_name, Config, PreviewInfo, PreviewInfoKind};
use crate::infrastructure::config::load_or_create;
use crate::infrastructure::session_config::find;
use crate::infrastructure::tmux::TmuxSession;

pub fn preview(path: &str) -> PreviewInfo {
    let config = match load_or_create() {
        Ok(c) => c,
        Err(e) => {
            log::error!("Failed to load config, using defaults: {e}");
            Config::default()
        }
    };

    let path = absolutize(path);

    let (canonical, git_root) = match crate::infrastructure::git::get_root(&path) {
        Ok(root) => (root.clone(), Some(root)),
        Err(_) => (path.clone(), None),
    };

    let session_config_path = find(&canonical, &config.session_config_paths);

    let sessions = match crate::infrastructure::tmux::list_sessions() {
        Ok(s) => s,
        Err(e) => {
            log::error!("Error querying tmux: {e}");
            Vec::new()
        }
    };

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
        session_name: generate_session_name(&path),
        git_root,
        session_config: session_config_path,
    }
}

// Callers may pass a relative path (e.g. "..", "." typed directly on the CLI), unlike
// `tmuh list`'s output which is always absolute (sourced from zoxide/tmux). Resolve it
// to an absolute, normalized path so session matching and name generation are correct.
fn absolutize(path: &str) -> String {
    std::fs::canonicalize(path)
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|_| path.to_string())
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

    // ── absolutize ──────────────────────────────────────────────────────────

    #[test]
    fn absolutize_resolves_dotdot_components() {
        let base = tempfile::tempdir().unwrap();
        let sub = base.path().join("sub");
        std::fs::create_dir(&sub).unwrap();

        let relative = sub.join("..").join("sub");
        let resolved = absolutize(relative.to_str().unwrap());

        assert_eq!(resolved, std::fs::canonicalize(&sub).unwrap().to_str().unwrap());
    }

    #[test]
    fn absolutize_nonexistent_path_falls_back_to_input() {
        assert_eq!(absolutize("/this/path/does/not/exist"), "/this/path/does/not/exist");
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
