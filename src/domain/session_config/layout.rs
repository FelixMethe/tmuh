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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_variants_parse() {
        for (yaml_val, expected) in [
            ("even-horizontal", TmuxLayout::EvenHorizontal),
            ("even-vertical", TmuxLayout::EvenVertical),
            ("main-horizontal", TmuxLayout::MainHorizontal),
            ("main-vertical", TmuxLayout::MainVertical),
            ("tiled", TmuxLayout::Tiled),
        ] {
            let layout: TmuxLayout = serde_yaml::from_str(yaml_val).unwrap();
            assert_eq!(
                layout.as_tmux_str(),
                expected.as_tmux_str(),
                "layout {yaml_val} did not parse correctly"
            );
        }
    }
}
