mod json;
mod yaml;

use std::path::{Path, PathBuf};

use crate::domain::session_config::{PaneConfig, SessionConfig, TmuxLayout, WindowConfig};

pub enum FileType {
    Json,
    Yaml,
}

pub fn create(file_type: FileType, path: &Path) -> Result<(), CreateError> {
    if path.exists() {
        return Err(CreateError::FileExists(path.to_path_buf()));
    }
    let config = demo_config();
    let schema_url = schema_url();
    match file_type {
        FileType::Json => json::write(&config, schema_url.as_deref(), path)?,
        FileType::Yaml => yaml::write(&config, path)?,
    }
    Ok(())
}

fn demo_config() -> SessionConfig {
    SessionConfig {
        name: Some("my-session".to_string()),
        root: None,
        global_commands: vec![],
        windows: vec![WindowConfig {
            name: "main".to_string(),
            layout: TmuxLayout::Tiled,
            panes: vec![PaneConfig {
                commands: vec!["echo 'Hello World'".to_string()],
                skip_global_commands: false,
            }],
        }],
    }
}

fn schema_url() -> Option<String> {
    let home = std::env::var("HOME").ok()?;
    let path = PathBuf::from(home)
        .join(".config")
        .join("tmuh")
        .join("session-config.schema.json");
    Some(format!("file://{}", path.display()))
}

#[derive(Debug)]
pub enum CreateError {
    FileExists(PathBuf),
    Io(std::io::Error),
}

impl std::fmt::Display for CreateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::FileExists(p) => write!(f, "file already exists: {}", p.display()),
            Self::Io(e) => write!(f, "I/O error: {e}"),
        }
    }
}

impl From<std::io::Error> for CreateError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}
