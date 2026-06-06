use super::error::TmuxSetSessionOptionError;
use std::process::Command;

pub fn set_session_option(
    session: &str,
    key: &str,
    value: &str,
) -> Result<(), TmuxSetSessionOptionError> {
    let status = Command::new("tmux")
        .args(["set-option", "-t", session, key, value])
        .status()
        .map_err(TmuxSetSessionOptionError::CommandNotFound)?;

    if !status.success() {
        return Err(TmuxSetSessionOptionError::CommandFailed(format!(
            "exited with status: {status}"
        )));
    }

    Ok(())
}
