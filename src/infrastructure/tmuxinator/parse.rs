use crate::infrastructure::tmuxinator::TmuxinatorParseError;

pub fn parse_name(config_path: &str) -> Result<Option<String>, TmuxinatorParseError> {
    let content = std::fs::read_to_string(config_path).map_err(TmuxinatorParseError::Io)?;
    parse_name_from_str(&content)
}

fn parse_name_from_str(content: &str) -> Result<Option<String>, TmuxinatorParseError> {
    let value: serde_yaml::Value =
        serde_yaml::from_str(content).map_err(TmuxinatorParseError::Parse)?;
    let name = value
        .get("name")
        .and_then(|v| v.as_str())
        .map(|s| s.to_owned());
    Ok(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn name_present() {
        let yaml = "name: myproject\nwindows:\n  - editor: vim\n";
        assert_eq!(parse_name_from_str(yaml).unwrap(), Some("myproject".to_owned()));
    }

    #[test]
    fn name_absent() {
        let yaml = "root: /some/path\nwindows:\n  - editor: vim\n";
        assert_eq!(parse_name_from_str(yaml).unwrap(), None);
    }

    #[test]
    fn invalid_yaml() {
        let yaml = "name: [unclosed";
        assert!(matches!(
            parse_name_from_str(yaml).unwrap_err(),
            TmuxinatorParseError::Parse(_)
        ));
    }

    #[test]
    fn name_not_string() {
        let yaml = "name:\n  - a\n  - b\n";
        assert_eq!(parse_name_from_str(yaml).unwrap(), None);
    }
}
