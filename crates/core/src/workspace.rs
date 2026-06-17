//! Editor-independent workspace domain types.

use crate::events::Language;
use std::{
    collections::BTreeSet,
    fmt, fs, io,
    path::{Path, PathBuf},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Workspace {
    pub root_path: String,
    pub detected_languages: Vec<Language>,
}

impl Workspace {
    pub fn new(root_path: impl Into<String>) -> Self {
        Self {
            root_path: root_path.into(),
            detected_languages: Vec::new(),
        }
    }
}

#[derive(Debug)]
pub enum WorkspaceError {
    NotFound(PathBuf),
    NotDirectory(PathBuf),
    ReadFailed { path: PathBuf, source: io::Error },
}

impl fmt::Display for WorkspaceError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WorkspaceError::NotFound(path) => {
                write!(formatter, "workspace does not exist: {}", path.display())
            }
            WorkspaceError::NotDirectory(path) => {
                write!(
                    formatter,
                    "workspace is not a directory: {}",
                    path.display()
                )
            }
            WorkspaceError::ReadFailed { path, source } => {
                write!(formatter, "failed to read {}: {source}", path.display())
            }
        }
    }
}

impl std::error::Error for WorkspaceError {}

pub struct WorkspaceService {
    max_scan_depth: usize,
}

impl Default for WorkspaceService {
    fn default() -> Self {
        Self { max_scan_depth: 4 }
    }
}

impl WorkspaceService {
    pub fn new(max_scan_depth: usize) -> Self {
        Self { max_scan_depth }
    }

    pub fn open(&self, root_path: impl AsRef<Path>) -> Result<Workspace, WorkspaceError> {
        let root_path = root_path.as_ref();
        if !root_path.exists() {
            return Err(WorkspaceError::NotFound(root_path.to_path_buf()));
        }
        if !root_path.is_dir() {
            return Err(WorkspaceError::NotDirectory(root_path.to_path_buf()));
        }

        let canonical_root =
            root_path
                .canonicalize()
                .map_err(|source| WorkspaceError::ReadFailed {
                    path: root_path.to_path_buf(),
                    source,
                })?;

        let detected_languages = self.detect_languages(&canonical_root)?;
        Ok(Workspace {
            root_path: canonical_root.display().to_string(),
            detected_languages,
        })
    }

    fn detect_languages(&self, root_path: &Path) -> Result<Vec<Language>, WorkspaceError> {
        let mut languages = BTreeSet::new();
        self.scan_directory(root_path, 0, &mut languages)?;

        if languages.is_empty() {
            return Ok(vec![Language::Unknown]);
        }

        Ok(languages.into_iter().collect())
    }

    fn scan_directory(
        &self,
        directory: &Path,
        depth: usize,
        languages: &mut BTreeSet<Language>,
    ) -> Result<(), WorkspaceError> {
        if depth > self.max_scan_depth {
            return Ok(());
        }

        let entries = fs::read_dir(directory).map_err(|source| WorkspaceError::ReadFailed {
            path: directory.to_path_buf(),
            source,
        })?;

        for entry in entries {
            let entry = entry.map_err(|source| WorkspaceError::ReadFailed {
                path: directory.to_path_buf(),
                source,
            })?;
            let path = entry.path();
            let file_name = entry.file_name();
            let file_name = file_name.to_string_lossy();

            if file_name == ".git" || file_name == "target" || file_name == "node_modules" {
                continue;
            }

            if path.is_dir() {
                self.scan_directory(&path, depth + 1, languages)?;
                continue;
            }

            match path.extension().and_then(|extension| extension.to_str()) {
                Some("c" | "h") => {
                    languages.insert(Language::C);
                }
                Some("rs") => {
                    languages.insert(Language::Rust);
                }
                _ => {}
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn test_workspace_dir(name: &str) -> PathBuf {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock should be after epoch")
            .as_nanos();
        std::env::temp_dir().join(format!("forge-{name}-{unique}"))
    }

    #[test]
    fn detects_c_and_rust_workspaces() {
        let root = test_workspace_dir("mixed");
        fs::create_dir_all(root.join("src")).expect("workspace directory should be created");
        fs::write(root.join("src/main.c"), "int main(void) { return 0; }")
            .expect("c file should be written");
        fs::write(root.join("src/lib.rs"), "pub fn ok() {}").expect("rust file should be written");

        let workspace = WorkspaceService::default()
            .open(&root)
            .expect("workspace should open");

        assert!(workspace.detected_languages.contains(&Language::C));
        assert!(workspace.detected_languages.contains(&Language::Rust));

        fs::remove_dir_all(root).expect("workspace fixture should be removed");
    }

    #[test]
    fn unknown_language_when_no_source_files_exist() {
        let root = test_workspace_dir("unknown");
        fs::create_dir_all(&root).expect("workspace directory should be created");

        let workspace = WorkspaceService::default()
            .open(&root)
            .expect("workspace should open");

        assert_eq!(workspace.detected_languages, vec![Language::Unknown]);

        fs::remove_dir_all(root).expect("workspace fixture should be removed");
    }
}
