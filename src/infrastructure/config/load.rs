use std::{env, fs, path::PathBuf};

use crate::domain::Config;

use super::error::ConfigError;

pub fn load_or_create() -> Result<Config, ConfigError> {
    let path = config_path()?;

    if path.exists() {
        let content = fs::read_to_string(&path)?;
        let config: Config = serde_yaml::from_str(&content)?;
        log::debug!("loaded config from {}", path.display());
        return Ok(config);
    }

    let config = Config::default();
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    fs::write(&path, serde_yaml::to_string(&config)?)?;
    log::debug!("created default config at {}", path.display());
    Ok(config)
}

fn config_path() -> Result<PathBuf, ConfigError> {
    let home = env::var("HOME").map_err(|_| ConfigError::HomeDirNotFound)?;
    Ok(PathBuf::from(home).join(".config").join("tmuh").join("config.yaml"))
}
