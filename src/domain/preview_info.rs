#[derive(Debug)]
pub enum PreviewInfoKind {
    Dir,
    Session,
}

#[derive(Debug)]
pub struct PreviewInfo {
    pub kind: PreviewInfoKind,
    pub path: String,
    pub session_name: String,
    pub git_root: Option<String>,
    pub session_config: Option<String>,
}
