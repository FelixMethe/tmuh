use serde::de::{self, MapAccess, Visitor};
use serde::{Deserialize, Deserializer};
use std::fmt;

#[derive(Debug, Clone)]
pub struct PaneConfig {
    pub commands: Vec<String>,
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
                })
            }

            fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<PaneConfig, A::Error> {
                #[derive(Deserialize)]
                struct PaneBody {
                    #[serde(default)]
                    commands: Vec<String>,
                }
                let body =
                    PaneBody::deserialize(de::value::MapAccessDeserializer::new(map))?;
                Ok(PaneConfig {
                    commands: body.commands,
                })
            }
        }

        deserializer.deserialize_any(PaneVisitor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(yaml: &str) -> PaneConfig {
        serde_yaml::from_str(yaml).expect("parse failed")
    }

    #[test]
    fn pane_as_plain_string() {
        let pane = parse("echo hello");
        assert_eq!(pane.commands, vec!["echo hello"]);
    }

    #[test]
    fn pane_as_map_with_commands() {
        let pane = parse("commands: [cmd1, cmd2]");
        assert_eq!(pane.commands, vec!["cmd1", "cmd2"]);
    }

    #[test]
    fn pane_with_no_commands() {
        let pane = parse("commands: []");
        assert!(pane.commands.is_empty());
    }
}
