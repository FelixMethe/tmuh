use crate::domain::{Config, ListEntry, ListEntryKind};
use crate::infrastructure::config::load_or_create;
use crate::infrastructure::tmux::TmuxSession;

pub fn list(tmux_only: bool, zoxide_only: bool) -> Vec<ListEntry> {
    let config = match load_or_create() {
        Ok(c) => c,
        Err(e) => {
            log::error!("Failed to load config, using defaults: {e}");
            Config::default()
        }
    };

    let sessions = if !zoxide_only {
        match crate::infrastructure::tmux::list_sessions() {
            Ok(s) => s,
            Err(e) => {
                log::error!("Error listing tmux: {e}");
                Vec::new()
            }
        }
    } else {
        Vec::new()
    };

    if tmux_only {
        return sessions_to_entries(sessions, &config.path_shortening_rules);
    }

    let zoxide_paths = match crate::infrastructure::zoxide::query() {
        Ok(paths) => paths,
        Err(e) => {
            log::error!("Error listing zoxide: {e}");
            Vec::new()
        }
    };

    merge_entries(zoxide_paths, &sessions, &config.path_shortening_rules)
}

fn sessions_to_entries(sessions: Vec<TmuxSession>, rules: &[(String, String)]) -> Vec<ListEntry> {
    sessions
        .into_iter()
        .map(|s| {
            let short_path = apply_shortening(&s.path, rules);
            ListEntry {
                kind: ListEntryKind::Session,
                path: s.path,
                session_name: Some(s.name),
                short_path,
            }
        })
        .collect()
}

fn merge_entries(
    zoxide_paths: Vec<String>,
    sessions: &[TmuxSession],
    rules: &[(String, String)],
) -> Vec<ListEntry> {
    let session_paths: std::collections::HashSet<&str> =
        sessions.iter().map(|s| s.path.as_str()).collect();

    let dir_entries: Vec<ListEntry> = zoxide_paths
        .into_iter()
        .filter(|p| !session_paths.contains(p.as_str()))
        .map(|path| {
            let short_path = apply_shortening(&path, rules);
            ListEntry {
                kind: ListEntryKind::Dir,
                path,
                session_name: None,
                short_path,
            }
        })
        .collect();

    sessions
        .iter()
        .map(|s| {
            let short_path = apply_shortening(&s.path, rules);
            ListEntry {
                kind: ListEntryKind::Session,
                path: s.path.clone(),
                session_name: Some(s.name.clone()),
                short_path,
            }
        })
        .chain(dir_entries)
        .collect()
}

fn apply_shortening(path: &str, rules: &[(String, String)]) -> String {
    for (from, to) in rules {
        let expanded = if from.starts_with('$') {
            match std::env::var(from.trim_start_matches('$')) {
                Ok(val) => val,
                Err(_) => continue,
            }
        } else {
            from.clone()
        };
        if path == expanded || path.starts_with(&format!("{expanded}/")) {
            return format!("{}{}", to, &path[expanded.len()..]);
        }
    }
    path.to_string()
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

    fn rules(list: &[(&str, &str)]) -> Vec<(String, String)> {
        list.iter()
            .map(|(f, t)| (f.to_string(), t.to_string()))
            .collect()
    }

    // ── apply_shortening ────────────────────────────────────────────────────

    #[test]
    fn shortening_no_rules() {
        assert_eq!(apply_shortening("/home/user/foo", &[]), "/home/user/foo");
    }

    #[test]
    fn shortening_literal_prefix() {
        let r = rules(&[("/home/user", "~")]);
        assert_eq!(apply_shortening("/home/user/foo", &r), "~/foo");
    }

    #[test]
    fn shortening_literal_no_match() {
        let r = rules(&[("/other", "~")]);
        assert_eq!(apply_shortening("/home/user/foo", &r), "/home/user/foo");
    }

    #[test]
    fn shortening_first_rule_wins() {
        let r = rules(&[("/home/user", "~"), ("/home", "/h")]);
        assert_eq!(apply_shortening("/home/user/foo", &r), "~/foo");
    }

    #[test]
    fn shortening_env_var_unset_falls_through() {
        // Use a var that cannot exist; falls through to the literal rule.
        let r = rules(&[("$TMUH_UNSET_VAR_XYZ_ABC", "nope"), ("/home", "/h")]);
        assert_eq!(apply_shortening("/home/foo", &r), "/h/foo");
    }

    #[test]
    fn shortening_home_env_var() {
        if let Ok(home) = std::env::var("HOME") {
            let path = format!("{}/projects", home);
            let r = rules(&[("$HOME", "~")]);
            assert_eq!(apply_shortening(&path, &r), "~/projects");
        }
    }

    #[test]
    fn shortening_exact_path_becomes_replacement() {
        let r = rules(&[("/home/user", "~")]);
        assert_eq!(apply_shortening("/home/user", &r), "~");
    }

    #[test]
    fn shortening_no_partial_component_match() {
        let r = rules(&[("/home/user", "~")]);
        assert_eq!(
            apply_shortening("/home/username/foo", &r),
            "/home/username/foo"
        );
    }

    // ── sessions_to_entries ─────────────────────────────────────────────────

    #[test]
    fn sessions_to_entries_empty() {
        assert!(sessions_to_entries(vec![], &[]).is_empty());
    }

    #[test]
    fn sessions_to_entries_sets_kind_and_name() {
        let entries = sessions_to_entries(vec![session("proj", "/home/user/proj")], &[]);
        assert_eq!(entries.len(), 1);
        assert!(matches!(entries[0].kind, ListEntryKind::Session));
        assert_eq!(entries[0].session_name.as_deref(), Some("proj"));
        assert_eq!(entries[0].path, "/home/user/proj");
    }

    #[test]
    fn sessions_to_entries_applies_shortening() {
        let r = rules(&[("/home/user", "~")]);
        let entries = sessions_to_entries(vec![session("proj", "/home/user/proj")], &r);
        assert_eq!(entries[0].short_path, "~/proj");
    }

    // ── merge_entries ───────────────────────────────────────────────────────

    #[test]
    fn merge_empty_paths_returns_empty() {
        assert!(merge_entries(vec![], &[], &[]).is_empty());
    }

    #[test]
    fn merge_no_sessions_all_dir() {
        let paths = vec!["/a".to_string(), "/b".to_string()];
        let entries = merge_entries(paths, &[], &[]);
        assert!(entries.iter().all(|e| matches!(e.kind, ListEntryKind::Dir)));
        assert!(entries.iter().all(|e| e.session_name.is_none()));
    }

    #[test]
    fn merge_matching_session_promotes_to_session() {
        let paths = vec!["/home/user/proj".to_string()];
        let sessions = vec![session("proj", "/home/user/proj")];
        let entries = merge_entries(paths, &sessions, &[]);
        assert_eq!(entries.len(), 1);
        assert!(matches!(entries[0].kind, ListEntryKind::Session));
        assert_eq!(entries[0].session_name.as_deref(), Some("proj"));
    }

    #[test]
    fn merge_matching_session_no_dir_duplicate() {
        let paths = vec![
            "/home/user/proj".to_string(),
            "/home/user/other".to_string(),
        ];
        let sessions = vec![session("proj", "/home/user/proj")];
        let entries = merge_entries(paths, &sessions, &[]);
        assert_eq!(entries.len(), 2);
        let proj_entries: Vec<_> = entries
            .iter()
            .filter(|e| e.path == "/home/user/proj")
            .collect();
        assert_eq!(proj_entries.len(), 1);
        assert!(matches!(proj_entries[0].kind, ListEntryKind::Session));
    }

    #[test]
    fn merge_unrelated_session_does_not_appear() {
        let paths = vec!["/home/user/a".to_string()];
        let sessions = vec![session("other", "/home/user/other")];
        let entries = merge_entries(paths, &sessions, &[]);
        assert_eq!(entries.len(), 2);
        assert!(matches!(entries[1].kind, ListEntryKind::Dir));
        assert!(entries[1].session_name.is_none());
    }

    #[test]
    fn merge_preserves_full_path_and_shortens() {
        let paths = vec!["/home/user/a".to_string()];
        let r = rules(&[("/home/user", "~")]);
        let entries = merge_entries(paths, &[], &r);
        assert_eq!(entries[0].path, "/home/user/a");
        assert_eq!(entries[0].short_path, "~/a");
    }

    #[test]
    fn merge_multiple_paths_only_matching_promoted() {
        let paths = vec![
            "/home/user/active".to_string(),
            "/home/user/idle".to_string(),
        ];
        let sessions = vec![session("active", "/home/user/active")];
        let entries = merge_entries(paths, &sessions, &[]);
        assert!(matches!(entries[0].kind, ListEntryKind::Session));
        assert!(matches!(entries[1].kind, ListEntryKind::Dir));
    }
}
