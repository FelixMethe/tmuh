use std::fmt;

#[derive(Debug)]
pub enum TmuxinatorParseError {
    Io(std::io::Error),
    Parse(serde_yaml::Error),
}

impl fmt::Display for TmuxinatorParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TmuxinatorParseError::Io(e) => write!(f, "failed to read tmuxinator config: {e}"),
            TmuxinatorParseError::Parse(e) => write!(f, "failed to parse tmuxinator config: {e}"),
        }
    }
}

impl std::error::Error for TmuxinatorParseError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            TmuxinatorParseError::Io(e) => Some(e),
            TmuxinatorParseError::Parse(e) => Some(e),
        }
    }
}

#[derive(Debug)]
pub enum TmuxinatorStartError {
    CommandNotFound(std::io::Error),
    CommandFailed(String),
}

impl fmt::Display for TmuxinatorStartError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TmuxinatorStartError::CommandNotFound(e) => write!(f, "tmuxinator not found: {e}"),
            TmuxinatorStartError::CommandFailed(stderr) => {
                write!(f, "tmuxinator start failed: {stderr}")
            }
        }
    }
}

impl std::error::Error for TmuxinatorStartError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            TmuxinatorStartError::CommandNotFound(e) => Some(e),
            TmuxinatorStartError::CommandFailed(_) => None,
        }
    }
}
