#[derive(Debug, Clone)]
pub enum ListEntryKind {
    Dir,
    Session,
}

/// Represents an entry in the list of sessions and directories.
#[derive(Debug, Clone)]
pub struct ListEntry {
    pub kind: ListEntryKind,
    pub path: String,
    pub session_name: Option<String>,
    pub short_path: String,
}
