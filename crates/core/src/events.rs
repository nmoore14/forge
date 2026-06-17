//! Shared live-event definitions for WebSocket delivery.

pub use forge_ai::AiMentorMode;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "domain", content = "event", rename_all = "snake_case")]
pub enum ForgeEvent {
    System(SystemEvent),
    Workspace(WorkspaceEvent),
    Watcher(WatcherEvent),
    Runner(RunnerEvent),
    Content(ContentEvent),
    Progress(ProgressEvent),
    Ai(AiEvent),
}

impl ForgeEvent {
    pub fn event_type(&self) -> &'static str {
        match self {
            ForgeEvent::System(SystemEvent::Ready { .. }) => "system.ready",
            ForgeEvent::Workspace(WorkspaceEvent::Opened { .. }) => "workspace.opened",
            ForgeEvent::Workspace(WorkspaceEvent::Closed { .. }) => "workspace.closed",
            ForgeEvent::Workspace(WorkspaceEvent::LanguageDetected { .. }) => {
                "workspace.language_detected"
            }
            ForgeEvent::Watcher(WatcherEvent::FileCreated { .. }) => "watcher.file_created",
            ForgeEvent::Watcher(WatcherEvent::FileChanged { .. }) => "watcher.file_changed",
            ForgeEvent::Watcher(WatcherEvent::FileDeleted { .. }) => "watcher.file_deleted",
            ForgeEvent::Runner(RunnerEvent::RunStarted { .. }) => "runner.started",
            ForgeEvent::Runner(RunnerEvent::RunFinished { .. }) => "runner.finished",
            ForgeEvent::Content(ContentEvent::LessonIndexed { .. }) => "content.lesson_indexed",
            ForgeEvent::Content(ContentEvent::ExerciseIndexed { .. }) => "content.exercise_indexed",
            ForgeEvent::Content(ContentEvent::ProjectIndexed { .. }) => "content.project_indexed",
            ForgeEvent::Progress(ProgressEvent::LessonCompleted { .. }) => {
                "progress.lesson_completed"
            }
            ForgeEvent::Progress(ProgressEvent::ExerciseCompleted { .. }) => {
                "progress.exercise_completed"
            }
            ForgeEvent::Progress(ProgressEvent::ProjectMilestoneCompleted { .. }) => {
                "progress.project_milestone_completed"
            }
            ForgeEvent::Ai(AiEvent::HintRequested { .. }) => "ai.hint_requested",
            ForgeEvent::Ai(AiEvent::ExplanationReady { .. }) => "ai.explanation_ready",
        }
    }

    pub fn to_ws_message(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(&WireEvent::from(self.clone()))
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WireEvent {
    #[serde(rename = "type")]
    pub event_type: String,
    pub payload: Value,
}

impl From<ForgeEvent> for WireEvent {
    fn from(event: ForgeEvent) -> Self {
        let payload = match &event {
            ForgeEvent::System(SystemEvent::Ready { version }) => json!({ "version": version }),
            ForgeEvent::Workspace(WorkspaceEvent::Opened { path })
            | ForgeEvent::Workspace(WorkspaceEvent::Closed { path })
            | ForgeEvent::Watcher(WatcherEvent::FileCreated { path })
            | ForgeEvent::Watcher(WatcherEvent::FileChanged { path })
            | ForgeEvent::Watcher(WatcherEvent::FileDeleted { path }) => json!({ "path": path }),
            ForgeEvent::Workspace(WorkspaceEvent::LanguageDetected { path, language }) => {
                json!({ "path": path, "language": language })
            }
            ForgeEvent::Runner(RunnerEvent::RunStarted { command }) => {
                json!({ "command": command })
            }
            ForgeEvent::Runner(RunnerEvent::RunFinished { status }) => {
                json!({ "status": status })
            }
            ForgeEvent::Content(ContentEvent::LessonIndexed { lesson_id }) => {
                json!({ "id": lesson_id })
            }
            ForgeEvent::Content(ContentEvent::ExerciseIndexed { exercise_id }) => {
                json!({ "id": exercise_id })
            }
            ForgeEvent::Content(ContentEvent::ProjectIndexed { project_id }) => {
                json!({ "id": project_id })
            }
            ForgeEvent::Progress(ProgressEvent::LessonCompleted { lesson_id }) => {
                json!({ "contentId": lesson_id })
            }
            ForgeEvent::Progress(ProgressEvent::ExerciseCompleted { exercise_id }) => {
                json!({ "contentId": exercise_id })
            }
            ForgeEvent::Progress(ProgressEvent::ProjectMilestoneCompleted {
                project_id,
                milestone_id,
            }) => json!({ "projectId": project_id, "milestoneId": milestone_id }),
            ForgeEvent::Ai(AiEvent::HintRequested { mode }) => {
                json!({ "mode": mode })
            }
            ForgeEvent::Ai(AiEvent::ExplanationReady { topic }) => {
                json!({ "topic": topic })
            }
        };

        Self {
            event_type: event.event_type().to_string(),
            payload,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SystemEvent {
    Ready { version: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum WorkspaceEvent {
    Opened { path: String },
    Closed { path: String },
    LanguageDetected { path: String, language: Language },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum WatcherEvent {
    FileCreated { path: String },
    FileChanged { path: String },
    FileDeleted { path: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum RunnerEvent {
    RunStarted { command: String },
    RunFinished { status: RunStatus },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ContentEvent {
    LessonIndexed { lesson_id: String },
    ExerciseIndexed { exercise_id: String },
    ProjectIndexed { project_id: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ProgressEvent {
    LessonCompleted {
        lesson_id: String,
    },
    ExerciseCompleted {
        exercise_id: String,
    },
    ProjectMilestoneCompleted {
        project_id: String,
        milestone_id: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum AiEvent {
    HintRequested { mode: AiMentorMode },
    ExplanationReady { topic: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Language {
    C,
    Rust,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum RunStatus {
    Passed,
    Failed { exit_code: Option<i32> },
    Cancelled,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_wire_event_with_stable_type() {
        let event = ForgeEvent::Workspace(WorkspaceEvent::Opened {
            path: "/tmp/project".into(),
        });

        let encoded = event.to_ws_message().expect("event should serialize");

        assert!(encoded.contains("\"type\":\"workspace.opened\""));
        assert!(encoded.contains("/tmp/project"));
    }
}
