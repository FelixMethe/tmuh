use crate::infrastructure::git::error::GitRootError;

pub fn get_root(path: &str) -> Result<String, GitRootError> {
    let output = std::process::Command::new("git")
        .args(["-C", path, "rev-parse", "--show-toplevel"])
        .output()
        .map_err(GitRootError::CommandNotFound)?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
        return Err(GitRootError::CommandFailed(stderr));
    }

    let stdout = String::from_utf8(output.stdout).map_err(GitRootError::InvalidUtf8)?;

    let root = stdout.trim_end_matches('\n').to_owned();

    log::info!("git root for {path:?} is {root:?}");

    Ok(root)
}
