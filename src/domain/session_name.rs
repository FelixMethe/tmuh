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
