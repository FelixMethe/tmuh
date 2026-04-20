use super::error::TmuxGetPaneIdError;
use std::process::Command;

pub fn get_pane_id(target: &str) -> Result<String, TmuxGetPaneIdError> {
    let output = Command::new("tmux")
        .args(["display-message", "-t", target, "-p", "#{pane_id}"])
        .output()
        .map_err(TmuxGetPaneIdError::CommandNotFound)?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(TmuxGetPaneIdError::CommandFailed(stderr));
    }

    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}
