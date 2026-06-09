use std::{fs, path::Path};

use crate::domain::session_config::{SessionConfig, TmuxLayout};

pub fn write(config: &SessionConfig, path: &Path) -> std::io::Result<()> {
    fs::write(path, render(config))
}

fn render(config: &SessionConfig) -> String {
    let mut out = String::new();

    // The current schema dosn't really fit the YAML format, lets update it later
    // if let Some(url) = schema_url {
    //     out.push_str(&format!("# yaml-language-server: $schema={url}\n"));
    // }
    if let Some(name) = &config.name {
        out.push_str(&format!("name: {name}\n"));
    }
    if let Some(root) = &config.root {
        out.push_str(&format!("root: {root}\n"));
    }
    if !config.windows.is_empty() {
        out.push_str("windows:\n");
        for window in &config.windows {
            out.push_str(&format!("  - {}:\n", window.name));
            if !matches!(window.layout, TmuxLayout::Tiled) {
                out.push_str(&format!("      layout: {}\n", window.layout.as_tmux_str()));
            }
            if !window.panes.is_empty() {
                out.push_str("      panes:\n");
                for pane in &window.panes {
                    match pane.commands.as_slice() {
                        [] => out.push_str("        - commands: []\n"),
                        [cmd] => out.push_str(&format!("        - {cmd}\n")),
                        cmds => {
                            out.push_str("        - commands:\n");
                            for cmd in cmds {
                                out.push_str(&format!("            - {cmd}\n"));
                            }
                        }
                    }
                }
            }
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::session_config::{PaneConfig, SessionConfig, TmuxLayout, WindowConfig};

    #[test]
    fn renders_single_command_as_plain_string() {
        let config = SessionConfig {
            name: Some("my-session".to_string()),
            root: None,
            global_commands: vec![],
            windows: vec![WindowConfig {
                name: "main".to_string(),
                layout: TmuxLayout::Tiled,
                panes: vec![PaneConfig {
                    commands: vec!["echo 'Hello World'".to_string()],
                    skip_global_commands: false,
                }],
            }],
        };
        let yaml = render(&config);
        assert!(yaml.contains("name: my-session"));
        assert!(yaml.contains("  - main:"));
        assert!(yaml.contains("        - echo 'Hello World'"));
        assert!(!yaml.contains("layout:"));
    }

    #[test]
    fn renders_non_default_layout() {
        let config = SessionConfig {
            name: None,
            root: None,
            global_commands: vec![],
            windows: vec![WindowConfig {
                name: "w".to_string(),
                layout: TmuxLayout::MainVertical,
                panes: vec![],
            }],
        };
        let yaml = render(&config);
        assert!(yaml.contains("      layout: main-vertical"));
    }
}
