use super::list_entry::ListEntryKind;

#[derive(Debug)]
pub struct PreviewInfo {
    pub kind: ListEntryKind,
    pub path: String,
    pub session_name: String,
    pub git_root: Option<String>,
    pub tmuxinator_config: Option<String>,
}
