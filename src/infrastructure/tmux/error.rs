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

#[derive(Debug)]
pub enum TmuxNewWindowError {
    CommandNotFound(std::io::Error),
    CommandFailed(String),
}

impl fmt::Display for TmuxNewWindowError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TmuxNewWindowError::CommandNotFound(e) => write!(f, "tmux not found: {e}"),
            TmuxNewWindowError::CommandFailed(msg) => write!(f, "tmux new-window failed: {msg}"),
        }
    }
}

impl std::error::Error for TmuxNewWindowError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            TmuxNewWindowError::CommandNotFound(e) => Some(e),
            TmuxNewWindowError::CommandFailed(_) => None,
        }
    }
}

#[derive(Debug)]
pub enum TmuxRenameWindowError {
    CommandNotFound(std::io::Error),
    CommandFailed(String),
}

impl fmt::Display for TmuxRenameWindowError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TmuxRenameWindowError::CommandNotFound(e) => write!(f, "tmux not found: {e}"),
            TmuxRenameWindowError::CommandFailed(msg) => {
                write!(f, "tmux rename-window failed: {msg}")
            }
        }
    }
}

impl std::error::Error for TmuxRenameWindowError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            TmuxRenameWindowError::CommandNotFound(e) => Some(e),
            TmuxRenameWindowError::CommandFailed(_) => None,
        }
    }
}

#[derive(Debug)]
pub enum TmuxSplitWindowError {
    CommandNotFound(std::io::Error),
    CommandFailed(String),
}

impl fmt::Display for TmuxSplitWindowError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TmuxSplitWindowError::CommandNotFound(e) => write!(f, "tmux not found: {e}"),
            TmuxSplitWindowError::CommandFailed(msg) => {
                write!(f, "tmux split-window failed: {msg}")
            }
        }
    }
}

impl std::error::Error for TmuxSplitWindowError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            TmuxSplitWindowError::CommandNotFound(e) => Some(e),
            TmuxSplitWindowError::CommandFailed(_) => None,
        }
    }
}

#[derive(Debug)]
pub enum TmuxSelectLayoutError {
    CommandNotFound(std::io::Error),
    CommandFailed(String),
}

impl fmt::Display for TmuxSelectLayoutError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TmuxSelectLayoutError::CommandNotFound(e) => write!(f, "tmux not found: {e}"),
            TmuxSelectLayoutError::CommandFailed(msg) => {
                write!(f, "tmux select-layout failed: {msg}")
            }
        }
    }
}

impl std::error::Error for TmuxSelectLayoutError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            TmuxSelectLayoutError::CommandNotFound(e) => Some(e),
            TmuxSelectLayoutError::CommandFailed(_) => None,
        }
    }
}

#[derive(Debug)]
pub enum TmuxGetPaneIdError {
    CommandNotFound(std::io::Error),
    CommandFailed(String),
}

impl fmt::Display for TmuxGetPaneIdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TmuxGetPaneIdError::CommandNotFound(e) => write!(f, "tmux not found: {e}"),
            TmuxGetPaneIdError::CommandFailed(msg) => {
                write!(f, "tmux display-message failed: {msg}")
            }
        }
    }
}

impl std::error::Error for TmuxGetPaneIdError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            TmuxGetPaneIdError::CommandNotFound(e) => Some(e),
            TmuxGetPaneIdError::CommandFailed(_) => None,
        }
    }
}

#[derive(Debug)]
pub enum TmuxSendKeysError {
    CommandNotFound(std::io::Error),
    CommandFailed(String),
}

impl fmt::Display for TmuxSendKeysError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TmuxSendKeysError::CommandNotFound(e) => write!(f, "tmux not found: {e}"),
            TmuxSendKeysError::CommandFailed(msg) => write!(f, "tmux send-keys failed: {msg}"),
        }
    }
}

impl std::error::Error for TmuxSendKeysError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            TmuxSendKeysError::CommandNotFound(e) => Some(e),
            TmuxSendKeysError::CommandFailed(_) => None,
        }
    }
}

#[derive(Debug)]
pub enum TmuxSetSessionOptionError {
    CommandNotFound(std::io::Error),
    CommandFailed(String),
}

impl fmt::Display for TmuxSetSessionOptionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TmuxSetSessionOptionError::CommandNotFound(e) => write!(f, "tmux not found: {e}"),
            TmuxSetSessionOptionError::CommandFailed(msg) => {
                write!(f, "tmux set-option failed: {msg}")
            }
        }
    }
}

impl std::error::Error for TmuxSetSessionOptionError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            TmuxSetSessionOptionError::CommandNotFound(e) => Some(e),
            TmuxSetSessionOptionError::CommandFailed(_) => None,
        }
    }
}
