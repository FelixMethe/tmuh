#[derive(Debug, Clone)]
pub struct PaneConfig {
    pub commands: Vec<String>,
    pub cwd: Option<String>,
}
