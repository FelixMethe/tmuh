use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TmuxLayout {
    EvenHorizontal,
    EvenVertical,
    MainHorizontal,
    MainVertical,
    Tiled,
}

impl TmuxLayout {
    pub fn as_tmux_str(&self) -> &'static str {
        match self {
            TmuxLayout::EvenHorizontal => "even-horizontal",
            TmuxLayout::EvenVertical => "even-vertical",
            TmuxLayout::MainHorizontal => "main-horizontal",
            TmuxLayout::MainVertical => "main-vertical",
            TmuxLayout::Tiled => "tiled",
        }
    }
}
