use super::error::TmuxNewWindowError;
use std::process::Command;

pub fn new_window(session: &str, name: &str, path: &str) -> Result<(), TmuxNewWindowError> {
    let status = Command::new("tmux")
        .args(["new-window", "-t", session, "-n", name, "-c", path])
        .status()
        .map_err(TmuxNewWindowError::CommandNotFound)?;

    if !status.success() {
        return Err(TmuxNewWindowError::CommandFailed(format!(
            "exited with status: {status}"
        )));
    }

    Ok(())
}
