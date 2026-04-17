use super::error::TmuxCreateSessionError;
use std::process::Command;

pub fn create_session(name: &str, path: &str) -> Result<(), TmuxCreateSessionError> {
    let status = Command::new("tmux")
        .args(["new-session", "-d", "-s", name, "-c", path])
        .status()
        .map_err(TmuxCreateSessionError::CommandNotFound)?;

    if !status.success() {
        return Err(TmuxCreateSessionError::CommandFailed(format!(
            "exited with status: {status}"
        )));
    }

    Ok(())
}
