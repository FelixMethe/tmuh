use crate::domain::session_config::SessionConfig;
use crate::infrastructure::tmux::{
    get_pane_id, new_window, rename_window, select_layout, send_keys, set_session_option,
    split_window, TmuxGetPaneIdError, TmuxNewWindowError, TmuxRenameWindowError,
    TmuxSelectLayoutError, TmuxSendKeysError, TmuxSetSessionOptionError, TmuxSplitWindowError,
};

#[derive(Debug)]
pub enum ApplySessionConfigError {
    NewWindow(TmuxNewWindowError),
    RenameWindow(TmuxRenameWindowError),
    SplitWindow(TmuxSplitWindowError),
    SelectLayout(TmuxSelectLayoutError),
    SendKeys(TmuxSendKeysError),
    GetPaneId(TmuxGetPaneIdError),
    SetSessionOption(TmuxSetSessionOptionError),
}

impl std::fmt::Display for ApplySessionConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NewWindow(e) => write!(f, "failed to create window: {e}"),
            Self::RenameWindow(e) => write!(f, "failed to rename window: {e}"),
            Self::SplitWindow(e) => write!(f, "failed to split window: {e}"),
            Self::SelectLayout(e) => write!(f, "failed to select layout: {e}"),
            Self::SendKeys(e) => write!(f, "failed to send keys: {e}"),
            Self::GetPaneId(e) => write!(f, "failed to get pane id: {e}"),
            Self::SetSessionOption(e) => write!(f, "failed to set session option: {e}"),
        }
    }
}

impl std::error::Error for ApplySessionConfigError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::NewWindow(e) => Some(e),
            Self::RenameWindow(e) => Some(e),
            Self::SplitWindow(e) => Some(e),
            Self::SelectLayout(e) => Some(e),
            Self::SendKeys(e) => Some(e),
            Self::GetPaneId(e) => Some(e),
            Self::SetSessionOption(e) => Some(e),
        }
    }
}

pub fn apply_session_config(
    session_name: &str,
    session_path: &str,
    config: &SessionConfig,
) -> Result<(), ApplySessionConfigError> {
    for (window_index, window) in config.windows.iter().enumerate() {
        if window_index == 0 {
            // Target session only (no window index) so base-index is irrelevant.
            // After new-session there is exactly one window, so this is unambiguous.
            rename_window(session_name, &window.name)
                .map_err(ApplySessionConfigError::RenameWindow)?;
        } else {
            new_window(session_name, &window.name, session_path)
                .map_err(ApplySessionConfigError::NewWindow)?;
        }

        // Target by name rather than numeric index so base-index is irrelevant.
        let win_target = format!("{session_name}:{}", window.name);

        // Get the ID of the first pane (created implicitly by new-session / new-window),
        // then collect IDs for each additional pane we split. Using pane IDs avoids any
        // dependency on pane-base-index.
        let mut pane_ids =
            vec![get_pane_id(&win_target).map_err(ApplySessionConfigError::GetPaneId)?];

        for _ in window.panes.iter().skip(1) {
            let pane_id = split_window(&win_target, session_path)
                .map_err(ApplySessionConfigError::SplitWindow)?;
            pane_ids.push(pane_id);
        }

        select_layout(&win_target, window.layout.as_tmux_str())
            .map_err(ApplySessionConfigError::SelectLayout)?;

        for (pane, pane_id) in window.panes.iter().zip(pane_ids.iter()) {
            if !pane.skip_global_commands {
                for cmd in &config.global_commands {
                    send_keys(pane_id, cmd).map_err(ApplySessionConfigError::SendKeys)?;
                }
            }
            for cmd in &pane.commands {
                send_keys(pane_id, cmd).map_err(ApplySessionConfigError::SendKeys)?;
            }
        }
    }

    // Set default-command after all setup panes are created to avoid double-execution.
    // This causes tmux to run global_commands automatically in any window opened after
    // this initial setup.
    if !config.global_commands.is_empty() {
        let joined = config.global_commands.join("; ");
        let default_cmd = format!("$SHELL -lc \"{joined}; exec $SHELL\"");
        set_session_option(session_name, "default-command", &default_cmd)
            .map_err(ApplySessionConfigError::SetSessionOption)?;
    }

    Ok(())
}
