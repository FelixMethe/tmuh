use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct PaneConfig {
    pub commands: Vec<String>,
    pub cwd: Option<String>,
}
