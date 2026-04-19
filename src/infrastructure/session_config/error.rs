use std::fmt;

#[derive(Debug)]
pub enum SessionConfigError {
    IoError(std::io::Error),
    ParseError(serde_yaml::Error),
}

impl fmt::Display for SessionConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::IoError(e) => write!(f, "session config I/O error: {e}"),
            Self::ParseError(e) => write!(f, "session config parse error: {e}"),
        }
    }
}

impl std::error::Error for SessionConfigError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::IoError(e) => Some(e),
            Self::ParseError(e) => Some(e),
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
        Self::ParseError(e)
    }
}
