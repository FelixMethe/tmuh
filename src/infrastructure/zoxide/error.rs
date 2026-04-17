use std::fmt;

#[derive(Debug)]
pub enum ZoxideQueryError {
    CommandNotFound(std::io::Error),
    CommandFailed(String),
    InvalidUtf8(std::string::FromUtf8Error),
}

impl fmt::Display for ZoxideQueryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ZoxideQueryError::CommandNotFound(e) => write!(f, "zoxide not found: {e}"),
            ZoxideQueryError::CommandFailed(stderr) => write!(f, "zoxide query failed: {stderr}"),
            ZoxideQueryError::InvalidUtf8(e) => write!(f, "zoxide output is not valid UTF-8: {e}"),
        }
    }
}

impl std::error::Error for ZoxideQueryError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ZoxideQueryError::CommandNotFound(e) => Some(e),
            ZoxideQueryError::InvalidUtf8(e) => Some(e),
            ZoxideQueryError::CommandFailed(_) => None,
        }
    }
}
