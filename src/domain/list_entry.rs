#[derive(Debug, Clone)]
pub struct ActiveSession {
    pub name: String,
    pub root: String,
}

#[derive(Debug, Clone)]
pub struct Directory {
    pub name: String,
    pub path: String,
    pub short_path: String,
}

#[derive(Debug, Clone)]
pub enum ListEntry {
    Session(ActiveSession),
    Directory(Directory),
}

impl ListEntry {
    pub fn path(&self) -> &str {
        match self {
            ListEntry::Session(s) => &s.root,
            ListEntry::Directory(d) => &d.path,
        }
    }

    pub fn short_path(&self) -> &str {
        match self {
            ListEntry::Session(s) => &s.name,
            ListEntry::Directory(d) => &d.short_path,
        }
    }
}
