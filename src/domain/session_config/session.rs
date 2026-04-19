use serde::Deserialize;

use super::WindowConfig;

#[derive(Debug, Clone, Deserialize)]
pub struct SessionConfig {
    pub name: Option<String>,
    pub root: Option<String>,
    pub windows: Vec<WindowConfig>,
}
