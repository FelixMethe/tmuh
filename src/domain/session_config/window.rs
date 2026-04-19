use super::{PaneConfig, TmuxLayout};

#[derive(Debug, Clone)]
pub struct WindowConfig {
    pub name: String,
    pub layout: TmuxLayout,
    pub panes: Vec<PaneConfig>,
}
