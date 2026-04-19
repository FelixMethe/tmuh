use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Config {
    #[serde(rename = "project-tmuxinator-file-options")]
    pub project_tmuxinator_file_options: Vec<String>,

    #[serde(rename = "path-shortening-rules")]
    pub path_shortening_rules: Vec<(String, String)>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            project_tmuxinator_file_options: vec![
                ".tmuh.yml".into(),
                ".local/tmuh.yml".into(),
                ".tmuxinator.yml".into(),
                ".local/tmuxinator.yml".into(),
                ".tmuxinator.conf".into(),
            ],
            path_shortening_rules: vec![("$HOME".into(), "~".into())],
        }
    }
}
