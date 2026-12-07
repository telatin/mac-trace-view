use std::path::{Path, PathBuf};

pub const MAX_RECENT_FILES: usize = 10;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RecentFiles {
    entries: Vec<PathBuf>,
    storage_path: Option<PathBuf>,
}

impl RecentFiles {
    pub fn load_default() -> Self {
        let storage_path = default_storage_path();
        match storage_path {
            Some(path) => Self::load_from(&path),
            None => Self::default(),
        }
    }

    pub fn load_from(storage_path: &Path) -> Self {
        let mut entries = Vec::new();
        if let Ok(contents) = std::fs::read_to_string(storage_path) {
            for line in contents.lines() {
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    continue;
                }
                let candidate = PathBuf::from(trimmed);
                if !entries.contains(&candidate) {
                    entries.push(candidate);
                    if entries.len() >= MAX_RECENT_FILES {
                        break;
                    }
                }
            }
        }
        Self {
            entries,
            storage_path: Some(storage_path.to_path_buf()),
        }
    }

    #[allow(dead_code)]
    pub fn in_memory() -> Self {
        Self::default()
    }

    pub fn entries(&self) -> &[PathBuf] {
        &self.entries
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn record(&mut self, path: &Path) {
        let normalized = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
        self.entries.retain(|existing| existing != &normalized);
        self.entries.insert(0, normalized);
        self.entries.truncate(MAX_RECENT_FILES);
        self.save();
    }

    pub fn remove(&mut self, path: &Path) {
        let before = self.entries.len();
        self.entries.retain(|existing| existing != path);
        if self.entries.len() != before {
            self.save();
        }
    }

    pub fn clear(&mut self) {
        if !self.entries.is_empty() {
            self.entries.clear();
            self.save();
        }
    }

    fn save(&self) {
        let Some(storage_path) = &self.storage_path else {
            return;
        };
        if let Some(parent) = storage_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let mut text = String::new();
        for entry in &self.entries {
            text.push_str(&entry.to_string_lossy());
            text.push('\n');
        }
        let _ = std::fs::write(storage_path, text);
    }
}

pub fn display_name(path: &Path) -> String {
    path.file_name()
        .and_then(|name| name.to_str())
        .map(ToOwned::to_owned)
        .unwrap_or_else(|| path.to_string_lossy().into_owned())
}

pub fn display_folder(path: &Path) -> String {
    let Some(parent) = path.parent() else {
        return String::new();
    };
    if let Some(home) = std::env::var_os("HOME").map(PathBuf::from) {
        if let Ok(stripped) = parent.strip_prefix(&home) {
            let suffix = stripped.to_string_lossy();
            return if suffix.is_empty() {
                "~".to_owned()
            } else {
                format!("~/{suffix}")
            };
        }
    }
    parent.to_string_lossy().into_owned()
}

fn default_storage_path() -> Option<PathBuf> {
    if cfg!(target_os = "macos") {
        let home = std::env::var_os("HOME").map(PathBuf::from)?;
        Some(
            home.join("Library")
                .join("Application Support")
                .join("org.seqfu.trace-view")
                .join("recent_files.txt"),
        )
    } else if cfg!(target_os = "windows") {
        let appdata = std::env::var_os("APPDATA").map(PathBuf::from)?;
        Some(appdata.join("SeqFu Trace View").join("recent_files.txt"))
    } else {
        let base = std::env::var_os("XDG_STATE_HOME")
            .or_else(|| std::env::var_os("XDG_CONFIG_HOME"))
            .map(PathBuf::from)
            .or_else(|| {
                std::env::var_os("HOME")
                    .map(|home| PathBuf::from(home).join(".local").join("state"))
            })?;
        Some(base.join("seqfu-trace-view").join("recent_files.txt"))
    }
}
