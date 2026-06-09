use serde::Deserialize;

use crate::domain::session_config::{PaneConfig, SessionConfig, TmuxLayout, WindowConfig};

use super::SessionConfigError;

pub fn parse(content: &str) -> Result<SessionConfig, SessionConfigError> {
    let j: JsonSessionConfig = serde_json::from_str(content)?;
    Ok(j.into())
}

#[derive(Deserialize)]
struct JsonSessionConfig {
    name: Option<String>,
    root: Option<String>,
    #[serde(default)]
    global_commands: Vec<String>,
    #[serde(default)]
    windows: Vec<JsonWindowConfig>,
}

#[derive(Deserialize)]
struct JsonWindowConfig {
    name: String,
    #[serde(default)]
    layout: Option<TmuxLayout>,
    #[serde(default)]
    panes: Vec<JsonPaneConfig>,
}

#[derive(Deserialize)]
struct JsonPaneConfig {
    #[serde(default)]
    commands: Vec<String>,
    #[serde(default)]
    skip_global_commands: bool,
}

impl From<JsonSessionConfig> for SessionConfig {
    fn from(j: JsonSessionConfig) -> Self {
        SessionConfig {
            name: j.name,
            root: j.root,
            global_commands: j.global_commands,
            windows: j.windows.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<JsonWindowConfig> for WindowConfig {
    fn from(j: JsonWindowConfig) -> Self {
        WindowConfig {
            name: j.name,
            layout: j.layout.unwrap_or(TmuxLayout::Tiled),
            panes: j.panes.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<JsonPaneConfig> for PaneConfig {
    fn from(j: JsonPaneConfig) -> Self {
        PaneConfig { commands: j.commands, skip_global_commands: j.skip_global_commands }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::session_config::TmuxLayout;

    fn parse_json(json: &str) -> SessionConfig {
        parse(json).expect("parse failed")
    }

    #[test]
    fn tmuh_json_example_parses() {
        let json = r#"{
  "name": "tmuh",
  "windows": [
    {
      "name": "hello",
      "panes": [
        { "commands": ["echo \"Hello, World\""] }
      ]
    },
    {
      "name": "tmuh",
      "layout": "main-vertical",
      "panes": [
        { "commands": [] },
        { "commands": ["echo \"first command\"", "echo \"second command\""] }
      ]
    },
    {
      "name": "third-window",
      "layout": "main-horizontal",
      "panes": [
        { "commands": ["echo \"tmuh is fantastic\""] },
        { "commands": ["echo \"tmuh is amazing\""] }
      ]
    }
  ]
}"#;
        let cfg = parse_json(json);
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

    #[test]
    fn layout_defaults_to_tiled() {
        let json = r#"{ "windows": [{ "name": "w", "panes": [] }] }"#;
        let cfg = parse_json(json);
        assert!(matches!(cfg.windows[0].layout, TmuxLayout::Tiled));
    }
}
