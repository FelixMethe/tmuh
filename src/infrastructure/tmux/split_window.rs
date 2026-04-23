use super::error::TmuxSplitWindowError;
use std::process::Command;

pub fn split_window(target: &str, path: &str) -> Result<String, TmuxSplitWindowError> {
    let output = Command::new("tmux")
        .args([
            "split-window",
            "-t",
            target,
            "-P",
            "-F",
            "#{pane_id}",
            "-c",
            path,
        ])
        .output()
        .map_err(TmuxSplitWindowError::CommandNotFound)?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(TmuxSplitWindowError::CommandFailed(stderr));
    }

    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}
