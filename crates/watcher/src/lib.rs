//! Workspace watching boundary.

use notify::{
    event::{CreateKind, ModifyKind, RemoveKind},
    Config, Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher,
};
use std::{
    collections::BTreeMap,
    path::Path,
    sync::mpsc::Sender,
    time::{Duration, Instant},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WatcherEvent {
    FileCreated { path: String },
    FileChanged { path: String },
    FileDeleted { path: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WatcherConfig {
    pub debounce_ms: u64,
    pub ignore_directories: Vec<String>,
}

impl Default for WatcherConfig {
    fn default() -> Self {
        Self {
            debounce_ms: 250,
            ignore_directories: vec![".git".into(), "target".into(), "node_modules".into()],
        }
    }
}

impl WatcherConfig {
    pub fn debounce_duration(&self) -> Duration {
        Duration::from_millis(self.debounce_ms)
    }

    pub fn should_ignore(&self, path: impl AsRef<Path>) -> bool {
        path.as_ref().components().any(|component| {
            let component = component.as_os_str().to_string_lossy();
            self.ignore_directories
                .iter()
                .any(|ignored| ignored == component.as_ref())
        })
    }
}

#[derive(Debug)]
pub struct WorkspaceWatcher {
    _watcher: RecommendedWatcher,
}

impl WorkspaceWatcher {
    pub fn watch(
        root_path: impl AsRef<Path>,
        config: WatcherConfig,
        sender: Sender<WatcherEvent>,
    ) -> notify::Result<Self> {
        let root_path = root_path.as_ref().to_path_buf();
        let callback_config = config.clone();

        let mut watcher = RecommendedWatcher::new(
            move |result: notify::Result<Event>| {
                let Ok(event) = result else {
                    return;
                };

                for watcher_event in normalize_notify_event(&event) {
                    let path = watcher_event_path(&watcher_event);
                    if callback_config.should_ignore(path) {
                        continue;
                    }
                    let _ = sender.send(watcher_event);
                }
            },
            Config::default(),
        )?;

        watcher.watch(&root_path, RecursiveMode::Recursive)?;

        Ok(Self { _watcher: watcher })
    }
}

#[derive(Debug)]
pub struct Debouncer {
    window: Duration,
    pending: BTreeMap<String, (WatcherEvent, Instant)>,
}

impl Debouncer {
    pub fn new(window: Duration) -> Self {
        Self {
            window,
            pending: BTreeMap::new(),
        }
    }

    pub fn push(&mut self, event: WatcherEvent, now: Instant) -> Vec<WatcherEvent> {
        let ready = self.flush_ready(now);
        self.pending
            .insert(watcher_event_path(&event).to_string(), (event, now));
        ready
    }

    pub fn flush_ready(&mut self, now: Instant) -> Vec<WatcherEvent> {
        let ready_paths: Vec<String> = self
            .pending
            .iter()
            .filter_map(|(path, (_, last_seen))| {
                if now.duration_since(*last_seen) >= self.window {
                    Some(path.clone())
                } else {
                    None
                }
            })
            .collect();

        ready_paths
            .into_iter()
            .filter_map(|path| self.pending.remove(&path).map(|(event, _)| event))
            .collect()
    }

    pub fn flush_all(&mut self) -> Vec<WatcherEvent> {
        let pending = std::mem::take(&mut self.pending);
        pending.into_values().map(|(event, _)| event).collect()
    }
}

pub fn normalize_notify_event(event: &Event) -> Vec<WatcherEvent> {
    event
        .paths
        .iter()
        .filter_map(|path| {
            let path = path.display().to_string();
            match event.kind {
                EventKind::Create(CreateKind::Any | CreateKind::File) => {
                    Some(WatcherEvent::FileCreated { path })
                }
                EventKind::Modify(ModifyKind::Any | ModifyKind::Data(_) | ModifyKind::Name(_)) => {
                    Some(WatcherEvent::FileChanged { path })
                }
                EventKind::Remove(RemoveKind::Any | RemoveKind::File) => {
                    Some(WatcherEvent::FileDeleted { path })
                }
                _ => None,
            }
        })
        .collect()
}

pub fn watcher_event_path(event: &WatcherEvent) -> &str {
    match event {
        WatcherEvent::FileCreated { path }
        | WatcherEvent::FileChanged { path }
        | WatcherEvent::FileDeleted { path } => path,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn default_config_ignores_build_outputs() {
        let config = WatcherConfig::default();
        assert!(config.ignore_directories.contains(&"target".to_string()));
    }

    #[test]
    fn ignores_nested_build_directories() {
        let config = WatcherConfig::default();
        assert!(config.should_ignore(PathBuf::from("/tmp/app/target/debug/app")));
        assert!(!config.should_ignore(PathBuf::from("/tmp/app/src/main.rs")));
    }

    #[test]
    fn debounces_multiple_events_for_same_path() {
        let mut debouncer = Debouncer::new(Duration::from_millis(100));
        let start = Instant::now();

        let first_ready = debouncer.push(
            WatcherEvent::FileChanged {
                path: "src/main.rs".into(),
            },
            start,
        );
        let second_ready = debouncer.push(
            WatcherEvent::FileChanged {
                path: "src/main.rs".into(),
            },
            start + Duration::from_millis(50),
        );
        let final_ready = debouncer.flush_ready(start + Duration::from_millis(151));

        assert!(first_ready.is_empty());
        assert!(second_ready.is_empty());
        assert_eq!(final_ready.len(), 1);
    }
}
