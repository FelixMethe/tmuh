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

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<PaneConfig, A::Error> {
                #[derive(Deserialize)]
                struct PaneBody {
                    #[serde(default)]
                    commands: Vec<String>,
                }

                let first_key: Option<String> = map.next_key()?;
                match first_key {
                    None => Ok(PaneConfig { commands: vec![] }),
                    Some(key) if key == "commands" => {
                        let commands: Vec<String> = map.next_value()?;
                        while map.next_key::<String>()?.is_some() {}
                        Ok(PaneConfig { commands })
                    }
                    Some(_name) => {
                        // Named pane: value holds the pane body
                        let body: PaneBody = map.next_value()?;
                        Ok(PaneConfig { commands: body.commands })
                    }
                }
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
    fn named_pane_with_commands() {
        let pane = parse("otherPane:\n  commands:\n    - echo first\n    - echo second\n");
        assert_eq!(pane.commands, vec!["echo first", "echo second"]);
    }

    #[test]
    fn named_pane_with_empty_commands() {
        let pane = parse("somePane:\n  commands: []\n");
        assert!(pane.commands.is_empty());
    }
}
