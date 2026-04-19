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
    fn minimal_config_no_windows() {
        let cfg = parse("name: myproj\nroot: /tmp\nwindows: []\n");
        assert_eq!(cfg.name.as_deref(), Some("myproj"));
        assert_eq!(cfg.root.as_deref(), Some("/tmp"));
        assert!(cfg.windows.is_empty());
    }

    #[test]
    fn window_name_from_key() {
        let cfg = parse("windows:\n  - editor:\n      panes: []\n");
        assert_eq!(cfg.windows[0].name, "editor");
    }

    #[test]
    fn pane_as_plain_string() {
        let cfg = parse("windows:\n  - w:\n      panes:\n        - echo hello\n");
        assert_eq!(cfg.windows[0].panes[0].commands, vec!["echo hello"]);
        assert!(cfg.windows[0].panes[0].cwd.is_none());
    }

    #[test]
    fn pane_as_map_with_commands() {
        let yaml = "windows:\n  - w:\n      panes:\n        - commands: [cmd1, cmd2]\n          cwd: /tmp\n";
        let cfg = parse(yaml);
        assert_eq!(cfg.windows[0].panes[0].commands, vec!["cmd1", "cmd2"]);
        assert_eq!(cfg.windows[0].panes[0].cwd.as_deref(), Some("/tmp"));
    }

    #[test]
    fn layout_defaults_to_tiled_when_omitted() {
        let cfg = parse("windows:\n  - w:\n      panes: []\n");
        assert!(matches!(cfg.windows[0].layout, TmuxLayout::Tiled));
    }

    #[test]
    fn layout_variants_parse() {
        for (yaml_val, expected) in [
            ("even-horizontal", TmuxLayout::EvenHorizontal),
            ("even-vertical", TmuxLayout::EvenVertical),
            ("main-horizontal", TmuxLayout::MainHorizontal),
            ("main-vertical", TmuxLayout::MainVertical),
            ("tiled", TmuxLayout::Tiled),
        ] {
            let yaml = format!("windows:\n  - w:\n      layout: {yaml_val}\n      panes: []\n");
            let cfg = parse(&yaml);
            assert!(
                matches!(&cfg.windows[0].layout, l if l.as_tmux_str() == expected.as_tmux_str()),
                "layout {yaml_val} did not parse correctly"
            );
        }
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
