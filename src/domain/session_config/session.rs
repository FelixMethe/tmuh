use serde::Deserialize;

use super::WindowConfig;

#[derive(Debug, Clone, Deserialize)]
pub struct SessionConfig {
    pub name: Option<String>,
    pub root: Option<String>,
    #[serde(default)]
    pub global_commands: Vec<String>,
    pub windows: Vec<WindowConfig>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn minimal_config_no_windows() {
        let cfg: SessionConfig =
            serde_yaml::from_str("name: myproj\nroot: /tmp\nwindows: []\n").unwrap();
        assert_eq!(cfg.name.as_deref(), Some("myproj"));
        assert_eq!(cfg.root.as_deref(), Some("/tmp"));
        assert!(cfg.windows.is_empty());
    }
}
