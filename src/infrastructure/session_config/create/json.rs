use std::{fs, path::Path};

use serde::Serialize;

use crate::domain::session_config::{SessionConfig, TmuxLayout};

pub fn write(config: &SessionConfig, schema_url: Option<&str>, path: &Path) -> std::io::Result<()> {
    let out = JsonOutput::new(config, schema_url);
    let content = serde_json::to_string_pretty(&out)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
    fs::write(path, content + "\n")
}

#[derive(Serialize)]
struct JsonOutput {
    #[serde(rename = "$schema", skip_serializing_if = "Option::is_none")]
    schema: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    root: Option<String>,
    windows: Vec<JsonWindowOutput>,
}

#[derive(Serialize)]
struct JsonWindowOutput {
    name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    layout: Option<String>,
    panes: Vec<JsonPaneOutput>,
}

#[derive(Serialize)]
struct JsonPaneOutput {
    commands: Vec<String>,
}

impl JsonOutput {
    fn new(config: &SessionConfig, schema_url: Option<&str>) -> Self {
        JsonOutput {
            schema: schema_url.map(String::from),
            name: config.name.clone(),
            root: config.root.clone(),
            windows: config.windows.iter().map(|w| JsonWindowOutput {
                name: w.name.clone(),
                layout: match w.layout {
                    TmuxLayout::Tiled => None,
                    ref l => Some(l.as_tmux_str().to_string()),
                },
                panes: w.panes.iter().map(|p| JsonPaneOutput {
                    commands: p.commands.clone(),
                }).collect(),
            }).collect(),
        }
    }
}
