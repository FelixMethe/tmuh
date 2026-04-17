use crate::infrastructure::zoxide::error::ZoxideQueryError;

pub fn query() -> Result<Vec<String>, ZoxideQueryError> {
    let mut command = std::process::Command::new("zoxide");

    command.arg("query").arg("--list");

    let output = command
        .output()
        .map_err(ZoxideQueryError::CommandNotFound)?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
        return Err(ZoxideQueryError::CommandFailed(stderr));
    }

    let stdout = String::from_utf8(output.stdout).map_err(ZoxideQueryError::InvalidUtf8)?;

    let paths: Vec<String> = stdout.lines().map(str::to_owned).collect();

    log::info!("zoxide query returned {} paths", paths.len());

    Ok(paths)
}
