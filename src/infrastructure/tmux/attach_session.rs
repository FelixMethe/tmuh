use super::error::TmuxAttachSessionError;
use std::process::Command;

pub fn attach_session(name: &str) -> Result<(), TmuxAttachSessionError> {
    let inside_tmux = std::env::var("TMUX").is_ok();

    let args: &[&str] = if inside_tmux {
        &["switch-client", "-t", name]
    } else {
        &["attach-session", "-t", name]
    };

    let status = Command::new("tmux")
        .args(args)
        .status()
        .map_err(TmuxAttachSessionError::CommandNotFound)?;

    if !status.success() {
        return Err(TmuxAttachSessionError::CommandFailed(format!(
            "exited with status: {status}"
        )));
    }

    Ok(())
}
