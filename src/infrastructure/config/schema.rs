use std::{fs, path::PathBuf};

const SCHEMA: &str = include_str!("../../../docs/schema/session-config.json");

pub fn ensure_written() {
    let Some(path) = schema_path() else {
        log::warn!("HOME not set, cannot write session config schema");
        return;
    };

    let needs_write = match fs::read_to_string(&path) {
        Ok(existing) => existing != SCHEMA,
        Err(_) => true,
    };

    if !needs_write {
        return;
    }

    if let Some(dir) = path.parent() {
        if let Err(e) = fs::create_dir_all(dir) {
            log::warn!("could not create config directory for schema: {e}");
            return;
        }
    }

    match fs::write(&path, SCHEMA) {
        Ok(()) => log::debug!("wrote session config schema to {}", path.display()),
        Err(e) => log::warn!("could not write session config schema: {e}"),
    }
}

fn schema_path() -> Option<PathBuf> {
    let home = std::env::var("HOME").ok()?;
    Some(PathBuf::from(home).join(".config").join("tmuh").join("session-config.schema.json"))
}
