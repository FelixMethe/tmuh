use std::{fs, path::Path};

use crate::domain::session_config::SessionConfig;

use super::error::SessionConfigError;

pub fn load(path: &Path) -> Result<SessionConfig, SessionConfigError> {
    let content = fs::read_to_string(path)?;
    let config: SessionConfig = serde_yaml::from_str(&content)?;
    log::debug!("loaded session config from {}", path.display());
    Ok(config)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::session_config::TmuxLayout;
    use std::io::Write;
    use tempfile::NamedTempFile;

    fn parse(yaml: &str) -> SessionConfig {
        let mut f = NamedTempFile::new().unwrap();
        f.write_all(yaml.as_bytes()).unwrap();
        load(f.path()).expect("parse failed")
    }

    #[test]
    fn tmuh_yml_example_parses() {
        let yaml = "\
name: tmuh
root: ~/Documents/GitHub/tmuh

windows:
    - hello:
          panes:
              - echo \"Hello, World\"
    - tmuxinator:
          layout: main-vertical
          panes:
              - echo \"tmuxinator is awesome\"
              - echo \"tmuxinator is great\"
    - tmuxp:
          layout: main-horizontal
          panes:
              - echo \"tmuxp is fantastic\"
              - echo \"tmuxp is amazing\"
";
        // TODO: UPDATE FROM README
        let cfg = parse(yaml);
        assert_eq!(cfg.name.as_deref(), Some("tmuh"));
        assert_eq!(cfg.windows.len(), 3);
        assert_eq!(cfg.windows[0].name, "hello");
        assert_eq!(cfg.windows[0].panes[0].commands, vec!["echo \"Hello, World\""]);
        assert_eq!(cfg.windows[1].name, "tmuxinator");
        assert!(matches!(cfg.windows[1].layout, TmuxLayout::MainVertical));
        assert_eq!(cfg.windows[1].panes.len(), 2);
        assert_eq!(cfg.windows[2].name, "tmuxp");
        assert!(matches!(cfg.windows[2].layout, TmuxLayout::MainHorizontal));
    }
}
