use serde::de::{self, MapAccess, Visitor};
use serde::{Deserialize, Deserializer};
use std::fmt;

use super::{PaneConfig, TmuxLayout};

#[derive(Debug, Clone)]
pub struct WindowConfig {
    pub name: String,
    pub layout: TmuxLayout,
    pub panes: Vec<PaneConfig>,
}

impl<'de> Deserialize<'de> for WindowConfig {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct WindowVisitor;

        impl<'de> Visitor<'de> for WindowVisitor {
            type Value = WindowConfig;

            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                write!(f, "a single-key map with the window name as key")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<WindowConfig, A::Error> {
                let name: String = map
                    .next_key()?
                    .ok_or_else(|| de::Error::custom("expected window name key"))?;

                #[derive(Deserialize)]
                struct WindowBody {
                    #[serde(default)]
                    layout: Option<TmuxLayout>,
                    #[serde(default)]
                    panes: Vec<PaneConfig>,
                }

                let body: WindowBody = map.next_value()?;

                if map.next_key::<String>()?.is_some() {
                    return Err(de::Error::custom("expected exactly one key per window entry"));
                }

                Ok(WindowConfig {
                    name,
                    layout: body.layout.unwrap_or(TmuxLayout::Tiled),
                    panes: body.panes,
                })
            }
        }

        deserializer.deserialize_map(WindowVisitor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(yaml: &str) -> WindowConfig {
        serde_yaml::from_str(yaml).expect("parse failed")
    }

    #[test]
    fn window_name_from_key() {
        let w = parse("editor:\n  panes: []\n");
        assert_eq!(w.name, "editor");
    }

    #[test]
    fn layout_defaults_to_tiled_when_omitted() {
        let w = parse("w:\n  panes: []\n");
        assert!(matches!(w.layout, TmuxLayout::Tiled));
    }
}
