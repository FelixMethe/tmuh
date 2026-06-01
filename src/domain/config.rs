use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Config {
    /// Session config paths (relative to the project folder)
    #[serde(rename = "session_config_paths")]
    pub session_config_paths: Vec<String>,

    #[serde(rename = "path-shortening-rules")]
    pub path_shortening_rules: Vec<(String, String)>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            session_config_paths: vec![
                ".tmuh.json".into(),
                ".tmuh.yml".into(),
                ".local/tmuh.json".into(),
                ".local/tmuh.yml".into(),
            ],
            path_shortening_rules: vec![("$HOME".into(), "~".into())],
        }
    }
}
