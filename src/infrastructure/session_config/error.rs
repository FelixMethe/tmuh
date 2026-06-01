use std::fmt;

#[derive(Debug)]
pub enum SessionConfigError {
    IoError(std::io::Error),
    YamlParseError(serde_yaml::Error),
    JsonParseError(serde_json::Error),
    UnsupportedExtension(String),
}

impl fmt::Display for SessionConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::IoError(e) => write!(f, "session config I/O error: {e}"),
            Self::YamlParseError(e) => write!(f, "session config YAML parse error: {e}"),
            Self::JsonParseError(e) => write!(f, "session config JSON parse error: {e}"),
            Self::UnsupportedExtension(ext) => {
                write!(f, "session config has unsupported extension: {ext:?}")
            }
        }
    }
}

impl std::error::Error for SessionConfigError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::IoError(e) => Some(e),
            Self::YamlParseError(e) => Some(e),
            Self::JsonParseError(e) => Some(e),
            Self::UnsupportedExtension(_) => None,
        }
    }
}

impl From<std::io::Error> for SessionConfigError {
    fn from(e: std::io::Error) -> Self {
        Self::IoError(e)
    }
}

impl From<serde_yaml::Error> for SessionConfigError {
    fn from(e: serde_yaml::Error) -> Self {
        Self::YamlParseError(e)
    }
}

impl From<serde_json::Error> for SessionConfigError {
    fn from(e: serde_json::Error) -> Self {
        Self::JsonParseError(e)
    }
}
