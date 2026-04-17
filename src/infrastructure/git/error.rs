use std::fmt;

#[derive(Debug)]
pub enum GitRootError {
    CommandNotFound(std::io::Error),
    CommandFailed(String),
    InvalidUtf8(std::string::FromUtf8Error),
}

impl fmt::Display for GitRootError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GitRootError::CommandNotFound(e) => write!(f, "git not found: {e}"),
            GitRootError::CommandFailed(stderr) => write!(f, "git rev-parse failed: {stderr}"),
            GitRootError::InvalidUtf8(e) => write!(f, "git output is not valid UTF-8: {e}"),
        }
    }
}

impl std::error::Error for GitRootError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            GitRootError::CommandNotFound(e) => Some(e),
            GitRootError::InvalidUtf8(e) => Some(e),
            GitRootError::CommandFailed(_) => None,
        }
    }
}
