use super::error::TmuxSelectLayoutError;
use std::process::Command;

pub fn select_layout(target: &str, layout: &str) -> Result<(), TmuxSelectLayoutError> {
    let status = Command::new("tmux")
        .args(["select-layout", "-t", target, layout])
        .status()
        .map_err(TmuxSelectLayoutError::CommandNotFound)?;

    if !status.success() {
        return Err(TmuxSelectLayoutError::CommandFailed(format!(
            "exited with status: {status}"
        )));
    }

    Ok(())
}
