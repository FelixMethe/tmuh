use super::error::TmuxRenameWindowError;
use std::process::Command;

pub fn rename_window(target: &str, name: &str) -> Result<(), TmuxRenameWindowError> {
    let status = Command::new("tmux")
        .args(["rename-window", "-t", target, name])
        .status()
        .map_err(TmuxRenameWindowError::CommandNotFound)?;

    if !status.success() {
        return Err(TmuxRenameWindowError::CommandFailed(format!(
            "exited with status: {status}"
        )));
    }

    Ok(())
}
