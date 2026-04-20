use std::path::Path;

pub fn find(canonical: &str, options: &[String]) -> Option<String> {
    for option in options {
        let candidate = format!("{canonical}/{option}");
        if Path::new(&candidate).exists() {
            return Some(candidate);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_options_returns_none() {
        assert!(find("/some/path", &[]).is_none());
    }

    #[test]
    fn nonexistent_files_returns_none() {
        let options = vec![".tmuxinator.yml".to_string()];
        assert!(find("/nonexistent/path/xyz", &options).is_none());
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
        assert_eq!(find(p, &options), Some(format!("{p}/.tmuxinator.yml")));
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
        assert_eq!(find(p, &options), Some(format!("{p}/.tmuxinator.conf")));
    }
}
