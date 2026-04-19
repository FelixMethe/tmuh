use serde::Deserialize;

use super::{PaneConfig, TmuxLayout};

#[derive(Debug, Clone, Deserialize)]
pub struct WindowConfig {
    pub name: String,
    pub layout: TmuxLayout,
    pub panes: Vec<PaneConfig>,
}
