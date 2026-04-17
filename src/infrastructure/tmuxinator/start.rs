use crate::infrastructure::tmuxinator::TmuxinatorStartError;

pub fn start_with_config(config_path: &str) -> Result<(), TmuxinatorStartError> {
    let output = std::process::Command::new("tmuxinator")
        .args(["start", "-p", config_path])
        .output()
        .map_err(TmuxinatorStartError::CommandNotFound)?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
        return Err(TmuxinatorStartError::CommandFailed(stderr));
    }

    Ok(())
}
