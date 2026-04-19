use super::WindowConfig;

#[derive(Debug, Clone)]
pub struct SessionConfig {
    pub name: String,
    pub root: String,
    pub windows: Vec<WindowConfig>,
}
