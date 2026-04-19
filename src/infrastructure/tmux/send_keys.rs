use super::error::TmuxSendKeysError;
use std::process::Command;

pub fn send_keys(target: &str, command: &str) -> Result<(), TmuxSendKeysError> {
    let status = Command::new("tmux")
        .args(["send-keys", "-t", target, command, "Enter"])
        .status()
        .map_err(TmuxSendKeysError::CommandNotFound)?;

    if !status.success() {
        return Err(TmuxSendKeysError::CommandFailed(format!(
            "exited with status: {status}"
        )));
    }

    Ok(())
}
