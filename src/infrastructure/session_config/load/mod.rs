use std::{fs, path::Path};

use crate::domain::session_config::SessionConfig;

use super::error::SessionConfigError;

mod json;
mod yaml;

pub fn load(path: &Path) -> Result<SessionConfig, SessionConfigError> {
    let content = fs::read_to_string(path)?;
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
    let config = match ext {
        "yml" | "yaml" => yaml::parse(&content)?,
        "json" => json::parse(&content)?,
        other => return Err(SessionConfigError::UnsupportedExtension(other.to_string())),
    };
    log::debug!("loaded session config from {}", path.display());
    Ok(config)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[test]
    fn unsupported_extension_errors() {
        let mut f = NamedTempFile::with_suffix(".toml").unwrap();
        f.write_all(b"name = 'x'").unwrap();
        let err = load(f.path()).unwrap_err();
        assert!(matches!(err, SessionConfigError::UnsupportedExtension(_)));
    }
}
