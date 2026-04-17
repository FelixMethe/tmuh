use std::fmt;

#[derive(Debug)]
pub enum TmuxListSessionsError {
    CommandNotFound(std::io::Error),
    CommandFailed(String),
    InvalidUtf8(std::string::FromUtf8Error),
    InvalidFormat(String),
}

impl fmt::Display for TmuxListSessionsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TmuxListSessionsError::CommandNotFound(e) => write!(f, "tmux not found: {e}"),
            TmuxListSessionsError::CommandFailed(stderr) => {
                write!(f, "tmux list-sessions failed: {stderr}")
            }
            TmuxListSessionsError::InvalidUtf8(e) => {
                write!(f, "tmux output is not valid UTF-8: {e}")
            }
            TmuxListSessionsError::InvalidFormat(line) => {
                write!(f, "unexpected tmux output format: {line:?}")
            }
        }
    }
}

impl std::error::Error for TmuxListSessionsError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            TmuxListSessionsError::CommandNotFound(e) => Some(e),
            TmuxListSessionsError::InvalidUtf8(e) => Some(e),
            TmuxListSessionsError::CommandFailed(_) | TmuxListSessionsError::InvalidFormat(_) => {
                None
            }
        }
    }
}

#[derive(Debug)]
pub enum TmuxCreateSessionError {
    CommandNotFound(std::io::Error),
    CommandFailed(String),
}

impl fmt::Display for TmuxCreateSessionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TmuxCreateSessionError::CommandNotFound(e) => write!(f, "tmux not found: {e}"),
            TmuxCreateSessionError::CommandFailed(stderr) => {
                write!(f, "tmux new-session failed: {stderr}")
            }
        }
    }
}

impl std::error::Error for TmuxCreateSessionError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            TmuxCreateSessionError::CommandNotFound(e) => Some(e),
            TmuxCreateSessionError::CommandFailed(_) => None,
        }
    }
}

#[derive(Debug)]
pub enum TmuxAttachSessionError {
    CommandNotFound(std::io::Error),
    CommandFailed(String),
}

impl fmt::Display for TmuxAttachSessionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TmuxAttachSessionError::CommandNotFound(e) => write!(f, "tmux not found: {e}"),
            TmuxAttachSessionError::CommandFailed(msg) => {
                write!(f, "tmux attach failed: {msg}")
            }
        }
    }
}

impl std::error::Error for TmuxAttachSessionError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            TmuxAttachSessionError::CommandNotFound(e) => Some(e),
            TmuxAttachSessionError::CommandFailed(_) => None,
        }
    }
}
