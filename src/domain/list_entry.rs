#[derive(Debug, Clone)]
pub struct ActiveSession {
    pub name: String,
    pub root: String,
}

#[derive(Debug, Clone)]
pub struct Directory {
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

    pub fn to_display_string(&self) -> String {
        let (kind_str, kind_icon, path, display) = match &self {
            ListEntry::Session(s) => ("session", "\u{ebc8}", s.root.as_str(), s.name.as_str()),
            ListEntry::Directory(d) => ("dir", "\u{f114}", d.path.as_str(), d.short_path.as_str()),
        };
        return format!(
            "{}\t{}\t{}\t{}",
            kind_str,
            path,
            display,
            format!("\x1b[38;5;33m{}\x1b[0m {}", kind_icon, display),
        );
    }

    pub fn from_display_string(s: &str) -> Option<ListEntry> {
        let mut parts = s.splitn(4, "\t");
        let kind_str = parts.next()?;
        let path = parts.next()?;
        let display_clean = parts.next()?;

        match kind_str {
            "session" => Some(ListEntry::Session(ActiveSession {
                name: display_clean.to_string(),
                root: path.to_string(),
            })),
            "dir" => Some(ListEntry::Directory(Directory {
                path: path.to_string(),
                short_path: display_clean.to_string(),
            })),
            _ => None,
        }
    }
}
