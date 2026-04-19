use serde::de::{self, MapAccess, Visitor};
use serde::{Deserialize, Deserializer};
use std::fmt;

#[derive(Debug, Clone)]
pub struct PaneConfig {
    pub commands: Vec<String>,
    pub cwd: Option<String>,
}

impl<'de> Deserialize<'de> for PaneConfig {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct PaneVisitor;

        impl<'de> Visitor<'de> for PaneVisitor {
            type Value = PaneConfig;

            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                write!(f, "a command string or a pane config map")
            }

            fn visit_str<E: de::Error>(self, v: &str) -> Result<PaneConfig, E> {
                Ok(PaneConfig {
                    commands: vec![v.to_string()],
                    cwd: None,
                })
            }

            fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<PaneConfig, A::Error> {
                #[derive(Deserialize)]
                struct PaneBody {
                    #[serde(default)]
                    commands: Vec<String>,
                    cwd: Option<String>,
                }
                let body =
                    PaneBody::deserialize(de::value::MapAccessDeserializer::new(map))?;
                Ok(PaneConfig {
                    commands: body.commands,
                    cwd: body.cwd,
                })
            }
        }

        deserializer.deserialize_any(PaneVisitor)
    }
}
