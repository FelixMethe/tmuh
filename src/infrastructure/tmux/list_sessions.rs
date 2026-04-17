use crate::infrastructure::tmux::{session::TmuxSession, TmuxListSessionsError};

pub fn list_sessions() -> Result<Vec<TmuxSession>, TmuxListSessionsError> {
    let output = std::process::Command::new("tmux")
        .args(["list-sessions", "-F", "#{session_name}\t#{session_path}"])
        .output()
        .map_err(TmuxListSessionsError::CommandNotFound)?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
        return Err(TmuxListSessionsError::CommandFailed(stderr));
    }

    let stdout = String::from_utf8(output.stdout).map_err(TmuxListSessionsError::InvalidUtf8)?;
    let sessions = parse_output(&stdout)?;

    log::debug!("tmux list-sessions returned {} sessions", sessions.len());

    Ok(sessions)
}

fn parse_output(stdout: &str) -> Result<Vec<TmuxSession>, TmuxListSessionsError> {
    stdout
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| {
            let (name, path) = line
                .split_once('\t')
                .ok_or_else(|| TmuxListSessionsError::InvalidFormat(line.to_owned()))?;
            Ok(TmuxSession {
                name: name.to_owned(),
                path: path.to_owned(),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_empty_string() {
        let sessions = parse_output("").unwrap();
        assert!(sessions.is_empty());
    }

    #[test]
    fn parse_blank_lines_ignored() {
        let sessions = parse_output("\n\n").unwrap();
        assert!(sessions.is_empty());
    }

    #[test]
    fn parse_single_session() {
        let sessions = parse_output("myproj\t/home/user/myproj").unwrap();
        assert_eq!(sessions.len(), 1);
        assert_eq!(sessions[0].name, "myproj");
        assert_eq!(sessions[0].path, "/home/user/myproj");
    }

    #[test]
    fn parse_multiple_sessions() {
        let input = "alpha\t/projects/alpha\nbeta\t/projects/beta\n";
        let sessions = parse_output(input).unwrap();
        assert_eq!(sessions.len(), 2);
        assert_eq!(sessions[0].name, "alpha");
        assert_eq!(sessions[1].name, "beta");
    }

    #[test]
    fn parse_invalid_format_returns_error() {
        let err = parse_output("no-tab-here").unwrap_err();
        assert!(matches!(err, TmuxListSessionsError::InvalidFormat(_)));
    }

    #[test]
    fn parse_path_with_spaces() {
        let sessions = parse_output("proj\t/home/user/my project").unwrap();
        assert_eq!(sessions[0].path, "/home/user/my project");
    }
}
