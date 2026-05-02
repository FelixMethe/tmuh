use crate::domain::session_config::SessionConfig;

use super::SessionConfigError;

pub fn parse(content: &str) -> Result<SessionConfig, SessionConfigError> {
    Ok(serde_yaml::from_str(content)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::session_config::TmuxLayout;

    fn parse_yaml(yaml: &str) -> SessionConfig {
        parse(yaml).expect("parse failed")
    }

    #[test]
    fn tmuh_yml_example_parses() {
        let yaml = "\
name: tmuh # optional name

windows:
  - hello:
      panes:
        - echo \"Hello, World\"
  - tmuh:
      layout: main-vertical # optional layout
      panes:
        - somePane:
            commands: [] # pane without commands
        - otherPane:
            commands: # pane with multiple commands
              - echo \"first command\"
              - echo \"second command\"
  - third-window:
      layout: main-horizontal
      panes:
        - echo \"tmuh is fantastic\" # pane that is only defined by its command
        - echo \"tmuh is amazing\"
";
        // TODO: UPDATE FROM README
        let cfg = parse_yaml(yaml);
        assert_eq!(cfg.name.as_deref(), Some("tmuh"));
        assert_eq!(cfg.windows.len(), 3);
        assert_eq!(cfg.windows[0].name, "hello");
        assert_eq!(cfg.windows[0].panes[0].commands, vec!["echo \"Hello, World\""]);
        assert_eq!(cfg.windows[1].name, "tmuh");
        assert!(matches!(cfg.windows[1].layout, TmuxLayout::MainVertical));
        assert_eq!(cfg.windows[1].panes.len(), 2);
        assert_eq!(cfg.windows[2].name, "third-window");
        assert!(matches!(cfg.windows[2].layout, TmuxLayout::MainHorizontal));
    }
}
