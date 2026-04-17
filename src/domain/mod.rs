use serde::{Deserialize, Serialize};

#[derive(Debug, Clone)]
pub enum EntryKind {
    Dir,
    Session,
}

#[derive(Debug, Clone)]
pub struct Entry {
    pub kind: EntryKind,
    pub path: String,
    pub session_name: Option<String>,
    pub short_path: String,
}

#[derive(Debug)]
pub struct PreviewInfo {
    pub kind: EntryKind,
    pub path: String,
    pub session_name: String,
    pub git_root: Option<String>,
    pub tmuxinator_config: Option<String>,
}

pub fn generate_session_name(path: &str) -> String {
    let last = path
        .split('/')
        .filter(|s| !s.is_empty())
        .last()
        .unwrap_or(path);
    let mut name = last.to_string();
    if name.starts_with('.') {
        name.replace_range(0..1, "_");
    }
    let name: String = name
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    name.chars().take(40).collect()
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Config {
    #[serde(rename = "project-tmuxinator-file-options")]
    pub project_tmuxinator_file_options: Vec<String>,

    /// A list of shortened paths to display in the UI. Each entry is a tuple of (prefix, replacement).
    ///
    /// $HOME is a special variable that will be replaced with the actual home directory path at runtime, allowing for dynamic path shortening based on the user's environment.
    ///
    /// For example, [("$HOME/projects", "proj")] would replace any path starting with "~/projects" with "proj" in the UI.
    #[serde(rename = "path-shortening-rules")]
    pub path_shortening_rules: Vec<(String, String)>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            project_tmuxinator_file_options: vec![
                ".tmuxinator.yml".into(),
                ".local/tmuxinator.yml".into(),
                ".tmuxinator.conf".into(),
            ],
            path_shortening_rules: vec![("$HOME".into(), "~".into())],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_name_simple_path() {
        assert_eq!(generate_session_name("/home/user/myproject"), "myproject");
    }

    #[test]
    fn session_name_leading_dot_replaced() {
        assert_eq!(generate_session_name("/home/user/.dotfiles"), "_dotfiles");
    }

    #[test]
    fn session_name_special_chars_replaced() {
        assert_eq!(generate_session_name("/home/user/my.project"), "my_project");
    }

    #[test]
    fn session_name_hyphens_and_underscores_kept() {
        assert_eq!(generate_session_name("/home/user/my-proj_v2"), "my-proj_v2");
    }

    #[test]
    fn session_name_truncated_to_40_chars() {
        let long = format!("/home/user/{}", "a".repeat(60));
        let result = generate_session_name(&long);
        assert_eq!(result.len(), 40);
        assert!(result.chars().all(|c| c == 'a'));
    }

    #[test]
    fn session_name_trailing_slash_ignored() {
        assert_eq!(generate_session_name("/home/user/myproject/"), "myproject");
    }

    #[test]
    fn session_name_bare_name_no_slashes() {
        assert_eq!(generate_session_name("myproject"), "myproject");
    }

    #[test]
    fn session_name_with_dot() {
        assert_eq!(generate_session_name("/home/user/.dotfiles"), "_dotfiles");
    }

    #[test]
    fn session_name_dot_only_component() {
        assert_eq!(generate_session_name("/home/user/."), "_");
    }

    #[test]
    fn session_name_alphanumeric_only_stays_clean() {
        assert_eq!(generate_session_name("/x/abc123"), "abc123");
    }
}
