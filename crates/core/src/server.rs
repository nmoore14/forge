//! HTTP and WebSocket transport for live Forge events.

use crate::{
    event_bus::EventBus,
    events::{
        AiEvent, ContentEvent, ForgeEvent, ProgressEvent, RunStatus, RunnerEvent, SystemEvent,
        WatcherEvent, WorkspaceEvent,
    },
    workspace::WorkspaceService,
};
use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        Path, Query, State,
    },
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use forge_ai::{
    AiProviderConnection, AiProviderKind, AiRequest, AiResponse, ConfiguredLocalMentorProvider,
    MentorService, MockMentorProvider,
};
use forge_analytics::{
    build_report, AnalyticsReport, ContentInventoryItem, ContentType, LearningActivity,
    ProgressStatus,
};
use forge_content::{
    CodeBlock, Exercise, ExerciseLoader, GuidedProject, Lesson, LessonLoader, LessonSection,
    ProjectLoader, ProjectMilestone, StarterFile,
};
use forge_database::Database;
use forge_watcher::{
    watcher_event_path, Debouncer, WatcherConfig, WatcherEvent as RawWatcherEvent, WorkspaceWatcher,
};
use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use std::{
    collections::hash_map::DefaultHasher,
    fs,
    hash::{Hash, Hasher},
    io,
    net::SocketAddr,
    path::{Component, Path as FsPath, PathBuf},
    process::Command,
    sync::{mpsc, Arc, Mutex},
    thread,
    time::Instant,
};
use tokio::net::TcpListener;
use tower_http::cors::CorsLayer;

pub const LOCAL_USER_ID: &str = "local-user";
pub const LOCAL_USER_DISPLAY_NAME: &str = "Local Learner";

#[derive(Clone)]
pub struct BackendState {
    pub event_bus: EventBus,
    pub database: Option<Database>,
    active_watcher: Arc<Mutex<Option<WorkspaceWatchSession>>>,
}

impl Default for BackendState {
    fn default() -> Self {
        Self {
            event_bus: EventBus::default(),
            database: None,
            active_watcher: Arc::new(Mutex::new(None)),
        }
    }
}

impl BackendState {
    pub fn with_database(database: Database) -> Self {
        Self {
            event_bus: EventBus::default(),
            database: Some(database),
            active_watcher: Arc::new(Mutex::new(None)),
        }
    }
}

struct WorkspaceWatchSession {
    root_path: String,
    _watcher: WorkspaceWatcher,
}

#[derive(Debug, Deserialize)]
pub struct OpenWorkspaceRequest {
    pub path: PathBuf,
}

#[derive(Debug, Serialize)]
pub struct WorkspaceResponse {
    pub root_path: String,
    pub detected_languages: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct HealthResponse {
    pub status: &'static str,
}

#[derive(Debug, Deserialize)]
pub struct WorkspaceFilesRequest {
    pub root_path: PathBuf,
}

#[derive(Debug, Serialize)]
pub struct WorkspaceFileEntry {
    pub path: String,
    pub name: String,
    pub kind: String,
    pub language: String,
    pub size_bytes: Option<u64>,
}

#[derive(Debug, Serialize)]
pub struct WorkspaceFilesResponse {
    pub root_path: String,
    pub entries: Vec<WorkspaceFileEntry>,
}

#[derive(Debug, Deserialize)]
pub struct ReadWorkspaceFileRequest {
    pub root_path: PathBuf,
    pub path: PathBuf,
}

#[derive(Debug, Serialize)]
pub struct WorkspaceFileResponse {
    pub path: String,
    pub language: String,
    pub contents: String,
    pub size_bytes: u64,
}

#[derive(Debug, Deserialize)]
pub struct WorkspaceCodeContextRequest {
    pub root_path: PathBuf,
    pub focused_path: Option<PathBuf>,
}

#[derive(Debug, Serialize)]
pub struct WorkspaceContextFileResponse {
    pub path: String,
    pub language: String,
    pub size_bytes: u64,
}

#[derive(Debug, Serialize)]
pub struct WorkspaceCodeContextResponse {
    pub root_path: String,
    pub context: String,
    pub files: Vec<WorkspaceContextFileResponse>,
    pub truncated: bool,
}

pub fn router(state: BackendState) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/api/workspaces/open", post(open_workspace))
        .route("/api/workspaces/files", post(list_workspace_files))
        .route("/api/workspaces/files/read", post(read_workspace_file))
        .route("/api/workspaces/context", post(workspace_code_context))
        .route("/api/lessons", get(list_lessons))
        .route("/api/lessons/:id", get(get_lesson))
        .route("/api/exercises", get(list_exercises))
        .route("/api/exercises/:id", get(get_exercise))
        .route("/api/exercises/:id/validate", post(validate_exercise))
        .route("/api/projects", get(list_projects))
        .route("/api/projects/:id", get(get_project))
        .route("/api/projects/:id/acceptance", post(run_acceptance_tests))
        .route("/api/playground/capabilities", get(playground_capabilities))
        .route("/api/playground/run", post(run_playground))
        .route("/api/ai/mentor", post(ai_mentor))
        .route("/api/analytics/report", get(analytics_report))
        .route("/ws/events", get(events_ws))
        .layer(CorsLayer::permissive())
        .with_state(state)
}

pub async fn serve(address: SocketAddr, state: BackendState) -> std::io::Result<()> {
    let listener = TcpListener::bind(address).await?;
    axum::serve(listener, router(state)).await
}

async fn health() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: crate::backend_status(),
    })
}

async fn open_workspace(
    State(state): State<BackendState>,
    Json(request): Json<OpenWorkspaceRequest>,
) -> Result<Json<WorkspaceResponse>, String> {
    let workspace = WorkspaceService::default()
        .open(&request.path)
        .map_err(|error| error.to_string())?;
    start_workspace_watcher(&state, &workspace.root_path)?;

    if let Some(database) = &state.database {
        database
            .users()
            .upsert(LOCAL_USER_ID, LOCAL_USER_DISPLAY_NAME)
            .map_err(|error| error.to_string())?;
        database
            .workspaces()
            .mark_opened(
                &workspace_id_for_path(&workspace.root_path),
                LOCAL_USER_ID,
                &workspace.root_path,
            )
            .map_err(|error| error.to_string())?;
    }

    state
        .event_bus
        .publish(ForgeEvent::Workspace(WorkspaceEvent::Opened {
            path: workspace.root_path.clone(),
        }));

    for language in &workspace.detected_languages {
        state
            .event_bus
            .publish(ForgeEvent::Workspace(WorkspaceEvent::LanguageDetected {
                path: workspace.root_path.clone(),
                language: *language,
            }));
    }

    Ok(Json(WorkspaceResponse {
        root_path: workspace.root_path,
        detected_languages: workspace
            .detected_languages
            .into_iter()
            .map(|language| format!("{language:?}").to_lowercase())
            .collect(),
    }))
}

fn start_workspace_watcher(state: &BackendState, root_path: &str) -> Result<(), String> {
    let root = canonical_workspace_root(FsPath::new(root_path))?;
    let root_label = root.display().to_string();
    let config = WatcherConfig::default();
    let (sender, receiver) = mpsc::channel::<RawWatcherEvent>();
    let watcher = WorkspaceWatcher::watch(&root, config.clone(), sender)
        .map_err(|error| format!("workspace watcher failed: {error}"))?;
    let event_bus = state.event_bus.clone();
    let thread_root = root.clone();

    thread::spawn(move || {
        let mut debouncer = Debouncer::new(config.debounce_duration());

        loop {
            match receiver.recv_timeout(config.debounce_duration()) {
                Ok(event) => {
                    publish_watcher_events(
                        &event_bus,
                        &thread_root,
                        debouncer.push(event, Instant::now()),
                    );
                }
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    publish_watcher_events(
                        &event_bus,
                        &thread_root,
                        debouncer.flush_ready(Instant::now()),
                    );
                }
                Err(mpsc::RecvTimeoutError::Disconnected) => {
                    publish_watcher_events(&event_bus, &thread_root, debouncer.flush_all());
                    break;
                }
            }
        }
    });

    let mut active_watcher = state
        .active_watcher
        .lock()
        .map_err(|_| "workspace watcher state is unavailable".to_string())?;
    if let Some(previous) = active_watcher.replace(WorkspaceWatchSession {
        root_path: root_label.clone(),
        _watcher: watcher,
    }) {
        state
            .event_bus
            .publish(ForgeEvent::Workspace(WorkspaceEvent::Closed {
                path: previous.root_path,
            }));
    }

    Ok(())
}

fn publish_watcher_events(event_bus: &EventBus, root: &FsPath, events: Vec<RawWatcherEvent>) {
    for event in events {
        event_bus.publish(ForgeEvent::Watcher(core_watcher_event(root, event)));
    }
}

fn core_watcher_event(root: &FsPath, event: RawWatcherEvent) -> WatcherEvent {
    let path = relative_watcher_path(root, watcher_event_path(&event));

    match event {
        RawWatcherEvent::FileCreated { .. } => WatcherEvent::FileCreated { path },
        RawWatcherEvent::FileChanged { .. } => WatcherEvent::FileChanged { path },
        RawWatcherEvent::FileDeleted { .. } => WatcherEvent::FileDeleted { path },
    }
}

fn relative_watcher_path(root: &FsPath, path: &str) -> String {
    let path = FsPath::new(path);
    path.strip_prefix(root)
        .unwrap_or(path)
        .display()
        .to_string()
}

async fn list_workspace_files(
    Json(request): Json<WorkspaceFilesRequest>,
) -> Result<Json<WorkspaceFilesResponse>, String> {
    let root = canonical_workspace_root(&request.root_path)?;
    let mut entries = Vec::new();

    collect_workspace_entries(&root, &root, 0, &mut entries).map_err(|error| error.to_string())?;
    entries.sort_by(|left, right| {
        left.kind
            .cmp(&right.kind)
            .then_with(|| left.path.cmp(&right.path))
    });

    Ok(Json(WorkspaceFilesResponse {
        root_path: root.display().to_string(),
        entries,
    }))
}

async fn read_workspace_file(
    Json(request): Json<ReadWorkspaceFileRequest>,
) -> Result<Json<WorkspaceFileResponse>, String> {
    let root = canonical_workspace_root(&request.root_path)?;
    let path = safe_workspace_path(&root, &request.path)?;
    let metadata = fs::metadata(&path).map_err(|error| error.to_string())?;

    if !metadata.is_file() {
        return Err("workspace path is not a file".to_string());
    }
    if metadata.len() > 512 * 1024 {
        return Err("file is larger than the 512 KiB preview limit".to_string());
    }

    let contents = fs::read_to_string(&path)
        .map_err(|_| "file is not valid UTF-8 text and cannot be previewed".to_string())?;
    let relative_path = path
        .strip_prefix(&root)
        .map_err(|error| error.to_string())?
        .display()
        .to_string();

    Ok(Json(WorkspaceFileResponse {
        language: language_for_path(&path).to_string(),
        path: relative_path,
        contents,
        size_bytes: metadata.len(),
    }))
}

async fn workspace_code_context(
    Json(request): Json<WorkspaceCodeContextRequest>,
) -> Result<Json<WorkspaceCodeContextResponse>, String> {
    let root = canonical_workspace_root(&request.root_path)?;
    let focused_path = request
        .focused_path
        .as_ref()
        .map(|path| safe_workspace_path(&root, path))
        .transpose()?;
    let mut candidates = Vec::new();
    collect_context_candidates(&root, &root, 0, focused_path.as_deref(), &mut candidates)
        .map_err(|error| error.to_string())?;
    candidates.sort_by(|left, right| {
        right.priority.cmp(&left.priority).then_with(|| {
            left.relative_path
                .display()
                .to_string()
                .cmp(&right.relative_path.display().to_string())
        })
    });

    let mut context = format!(
        "Workspace root: {}\nIncluded files are bounded to source/config/docs text that fit the context budget.\n",
        root.display()
    );
    let mut files = Vec::new();
    let mut used_bytes = context.len();
    let mut truncated = false;

    for candidate in candidates {
        if files.len() >= 14 || used_bytes >= 96 * 1024 {
            truncated = true;
            break;
        }
        if candidate.size_bytes > 24 * 1024 {
            truncated = true;
            continue;
        }

        let Ok(contents) = fs::read_to_string(&candidate.absolute_path) else {
            truncated = true;
            continue;
        };
        let clipped = clip_context_file(&contents, 16 * 1024);
        let relative_path = candidate.relative_path.display().to_string();
        let language = language_for_path(&candidate.absolute_path);
        let block = format!(
            "\n--- file: {relative_path} ({language}, {} bytes) ---\n```{language}\n{clipped}\n```\n",
            candidate.size_bytes
        );

        if used_bytes + block.len() > 96 * 1024 {
            truncated = true;
            break;
        }

        used_bytes += block.len();
        context.push_str(&block);
        files.push(WorkspaceContextFileResponse {
            path: relative_path,
            language: language.to_string(),
            size_bytes: candidate.size_bytes,
        });
    }

    Ok(Json(WorkspaceCodeContextResponse {
        root_path: root.display().to_string(),
        context,
        files,
        truncated,
    }))
}

#[derive(Debug, Serialize)]
pub struct LessonSummaryResponse {
    pub id: String,
    pub title: String,
    pub language: String,
    pub difficulty: String,
    pub source_path: String,
}

#[derive(Debug, Serialize)]
pub struct LessonSectionResponse {
    pub heading: String,
    pub body: String,
}

#[derive(Debug, Serialize)]
pub struct LessonDetailResponse {
    pub id: String,
    pub title: String,
    pub language: String,
    pub difficulty: String,
    pub tags: Vec<String>,
    pub source_path: String,
    pub sections: Vec<LessonSectionResponse>,
    pub quiz_questions: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct ExerciseSummaryResponse {
    pub id: String,
    pub title: String,
    pub language: String,
    pub difficulty: String,
    pub source_path: String,
}

#[derive(Debug, Serialize)]
pub struct StarterFileResponse {
    pub path: String,
    pub language: String,
    pub contents: String,
}

#[derive(Debug, Serialize)]
pub struct CodeBlockResponse {
    pub language: String,
    pub contents: String,
}

#[derive(Debug, Serialize)]
pub struct ExerciseDetailResponse {
    pub id: String,
    pub title: String,
    pub language: String,
    pub difficulty: String,
    pub tags: Vec<String>,
    pub source_path: String,
    pub prompt: String,
    pub starter_files: Vec<StarterFileResponse>,
    pub tests: Vec<CodeBlockResponse>,
    pub hints: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct ValidateExerciseRequest {
    pub workspace_path: PathBuf,
}

#[derive(Debug, Serialize)]
pub struct ValidationResponse {
    pub exercise_id: String,
    pub command: String,
    pub status: String,
    pub exit_code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

#[derive(Debug, Serialize)]
pub struct ProjectSummaryResponse {
    pub id: String,
    pub title: String,
    pub language: String,
    pub source_path: String,
}

#[derive(Debug, Serialize)]
pub struct MilestoneResponse {
    pub id: String,
    pub title: String,
    pub position: usize,
}

#[derive(Debug, Serialize)]
pub struct ProjectDetailResponse {
    pub id: String,
    pub title: String,
    pub language: String,
    pub difficulty: String,
    pub tags: Vec<String>,
    pub source_path: String,
    pub overview: String,
    pub milestones: Vec<MilestoneResponse>,
    pub acceptance_tests: Vec<String>,
    pub stretch_goals: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct AcceptanceTestRequest {
    pub workspace_path: PathBuf,
    pub language: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct AiMentorRequest {
    pub mode: forge_ai::AiMentorMode,
    pub prompt: String,
    pub workspace_context: Option<String>,
    pub provider: Option<AiProviderKind>,
    pub connection: Option<AiProviderConnection>,
}

#[derive(Debug, Serialize)]
pub struct PlaygroundActionResponse {
    pub id: String,
    pub label: String,
}

#[derive(Debug, Serialize)]
pub struct PlaygroundCapabilityResponse {
    pub language: String,
    pub actions: Vec<PlaygroundActionResponse>,
}

#[derive(Debug, Deserialize)]
pub struct PlaygroundRunRequest {
    pub workspace_path: PathBuf,
    pub language: String,
    pub action: String,
}

#[derive(Debug, Serialize)]
pub struct PlaygroundRunResponse {
    pub language: String,
    pub action: String,
    pub command: String,
    pub status: String,
    pub exit_code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

async fn list_lessons(
    State(state): State<BackendState>,
) -> Result<Json<Vec<LessonSummaryResponse>>, String> {
    let database = state
        .database
        .as_ref()
        .ok_or_else(|| "database is not configured".to_string())?;

    let lessons = database
        .content()
        .list_lessons()
        .map_err(|error| error.to_string())?
        .into_iter()
        .map(|lesson| LessonSummaryResponse {
            id: lesson.id,
            title: lesson.title,
            language: lesson.language,
            difficulty: lesson.difficulty.unwrap_or_else(|| "beginner".to_string()),
            source_path: lesson.source_path,
        })
        .collect();

    Ok(Json(lessons))
}

async fn get_lesson(
    State(state): State<BackendState>,
    Path(id): Path<String>,
) -> Result<Json<LessonDetailResponse>, String> {
    let database = state
        .database
        .as_ref()
        .ok_or_else(|| "database is not configured".to_string())?;
    let lesson_record = database
        .content()
        .lesson_by_id(&id)
        .map_err(|error| error.to_string())?
        .ok_or_else(|| format!("lesson not found: {id}"))?;

    let lesson =
        LessonLoader::load_file(&lesson_record.source_path).map_err(|error| error.to_string())?;

    state
        .event_bus
        .publish(ForgeEvent::Content(ContentEvent::LessonIndexed {
            lesson_id: lesson.metadata.id.clone(),
        }));

    Ok(Json(lesson_detail_response(lesson)))
}

fn lesson_detail_response(lesson: Lesson) -> LessonDetailResponse {
    LessonDetailResponse {
        id: lesson.metadata.id,
        title: lesson.metadata.title,
        language: lesson.metadata.language.as_str().to_string(),
        difficulty: lesson.metadata.difficulty.as_str().to_string(),
        tags: lesson.metadata.tags,
        source_path: lesson.metadata.source_path,
        sections: lesson
            .sections
            .into_iter()
            .map(lesson_section_response)
            .collect(),
        quiz_questions: lesson.quiz_questions,
    }
}

fn lesson_section_response(section: LessonSection) -> LessonSectionResponse {
    LessonSectionResponse {
        heading: section.heading,
        body: section.body,
    }
}

async fn list_exercises(
    State(state): State<BackendState>,
) -> Result<Json<Vec<ExerciseSummaryResponse>>, String> {
    let database = state
        .database
        .as_ref()
        .ok_or_else(|| "database is not configured".to_string())?;

    let exercises = database
        .content()
        .list_exercises()
        .map_err(|error| error.to_string())?
        .into_iter()
        .map(|exercise| ExerciseSummaryResponse {
            id: exercise.id,
            title: exercise.title,
            language: exercise.language,
            difficulty: exercise
                .difficulty
                .unwrap_or_else(|| "beginner".to_string()),
            source_path: exercise.source_path,
        })
        .collect();

    Ok(Json(exercises))
}

async fn get_exercise(
    State(state): State<BackendState>,
    Path(id): Path<String>,
) -> Result<Json<ExerciseDetailResponse>, String> {
    let exercise = load_exercise_from_database(&state, &id)?;

    state
        .event_bus
        .publish(ForgeEvent::Content(ContentEvent::ExerciseIndexed {
            exercise_id: exercise.metadata.id.clone(),
        }));

    Ok(Json(exercise_detail_response(exercise)))
}

async fn validate_exercise(
    State(state): State<BackendState>,
    Path(id): Path<String>,
    Json(request): Json<ValidateExerciseRequest>,
) -> Result<Json<ValidationResponse>, String> {
    let exercise = load_exercise_from_database(&state, &id)?;
    let planned = test_command_for_language(exercise.metadata.language.as_str());
    let command_text = format!("{} {}", planned.program, planned.args.join(" "))
        .trim()
        .to_string();

    state
        .event_bus
        .publish(ForgeEvent::Runner(RunnerEvent::RunStarted {
            command: command_text.clone(),
        }));

    let output = Command::new(planned.program)
        .args(planned.args)
        .current_dir(FsPath::new(&request.workspace_path))
        .output()
        .map_err(|error| error.to_string())?;

    let status = if output.status.success() {
        RunStatus::Passed
    } else {
        RunStatus::Failed {
            exit_code: output.status.code(),
        }
    };

    state
        .event_bus
        .publish(ForgeEvent::Runner(RunnerEvent::RunFinished {
            status: status.clone(),
        }));

    if status == RunStatus::Passed {
        mark_exercise_completed(&state, &exercise.metadata.id)?;
    }

    Ok(Json(ValidationResponse {
        exercise_id: exercise.metadata.id,
        command: command_text,
        status: status_label(&status).to_string(),
        exit_code: output.status.code(),
        stdout: String::from_utf8_lossy(&output.stdout).to_string(),
        stderr: String::from_utf8_lossy(&output.stderr).to_string(),
    }))
}

fn load_exercise_from_database(state: &BackendState, id: &str) -> Result<Exercise, String> {
    let database = state
        .database
        .as_ref()
        .ok_or_else(|| "database is not configured".to_string())?;
    let exercise_record = database
        .content()
        .exercise_by_id(id)
        .map_err(|error| error.to_string())?
        .ok_or_else(|| format!("exercise not found: {id}"))?;

    ExerciseLoader::load_file(&exercise_record.source_path).map_err(|error| error.to_string())
}

fn exercise_detail_response(exercise: Exercise) -> ExerciseDetailResponse {
    ExerciseDetailResponse {
        id: exercise.metadata.id,
        title: exercise.metadata.title,
        language: exercise.metadata.language.as_str().to_string(),
        difficulty: exercise.metadata.difficulty.as_str().to_string(),
        tags: exercise.metadata.tags,
        source_path: exercise.metadata.source_path,
        prompt: exercise.prompt,
        starter_files: exercise
            .starter_files
            .into_iter()
            .map(starter_file_response)
            .collect(),
        tests: exercise
            .tests
            .into_iter()
            .map(code_block_response)
            .collect(),
        hints: exercise.hints,
    }
}

fn starter_file_response(starter: StarterFile) -> StarterFileResponse {
    StarterFileResponse {
        path: starter.path,
        language: starter.language,
        contents: starter.contents,
    }
}

fn code_block_response(block: CodeBlock) -> CodeBlockResponse {
    CodeBlockResponse {
        language: block.language,
        contents: block.contents,
    }
}

struct PlannedValidationCommand {
    program: &'static str,
    args: &'static [&'static str],
}

fn test_command_for_language(language: &str) -> PlannedValidationCommand {
    match language {
        "rust" => PlannedValidationCommand {
            program: "cargo",
            args: &["test"],
        },
        "c" => PlannedValidationCommand {
            program: "make",
            args: &["test"],
        },
        _ => PlannedValidationCommand {
            program: "true",
            args: &[],
        },
    }
}

fn status_label(status: &RunStatus) -> &'static str {
    match status {
        RunStatus::Passed => "passed",
        RunStatus::Failed { .. } => "failed",
        RunStatus::Cancelled => "cancelled",
    }
}

async fn list_projects(
    State(state): State<BackendState>,
) -> Result<Json<Vec<ProjectSummaryResponse>>, String> {
    let database = state
        .database
        .as_ref()
        .ok_or_else(|| "database is not configured".to_string())?;

    let projects = database
        .content()
        .list_projects()
        .map_err(|error| error.to_string())?
        .into_iter()
        .map(|project| ProjectSummaryResponse {
            id: project.id,
            title: project.title,
            language: project.language,
            source_path: project.source_path,
        })
        .collect();

    Ok(Json(projects))
}

async fn get_project(
    State(state): State<BackendState>,
    Path(id): Path<String>,
) -> Result<Json<ProjectDetailResponse>, String> {
    let project = load_project_from_database(&state, &id)?;

    state
        .event_bus
        .publish(ForgeEvent::Content(ContentEvent::ProjectIndexed {
            project_id: project.metadata.id.clone(),
        }));

    Ok(Json(project_detail_response(project)))
}

async fn run_acceptance_tests(
    State(state): State<BackendState>,
    Path(id): Path<String>,
    Json(request): Json<AcceptanceTestRequest>,
) -> Result<Json<ValidationResponse>, String> {
    let project = load_project_from_database(&state, &id)?;
    let language = request
        .language
        .as_deref()
        .unwrap_or(project.metadata.language.as_str());
    let planned = acceptance_command_for_language(language);
    let command_text = format!("{} {}", planned.program, planned.args.join(" "))
        .trim()
        .to_string();

    state
        .event_bus
        .publish(ForgeEvent::Runner(RunnerEvent::RunStarted {
            command: command_text.clone(),
        }));

    let output = Command::new(planned.program)
        .args(planned.args)
        .current_dir(FsPath::new(&request.workspace_path))
        .output()
        .map_err(|error| error.to_string())?;

    let status = if output.status.success() {
        RunStatus::Passed
    } else {
        RunStatus::Failed {
            exit_code: output.status.code(),
        }
    };

    state
        .event_bus
        .publish(ForgeEvent::Runner(RunnerEvent::RunFinished {
            status: status.clone(),
        }));

    if status == RunStatus::Passed {
        mark_project_milestones_completed(&state, &project)?;
    }

    Ok(Json(ValidationResponse {
        exercise_id: project.metadata.id,
        command: command_text,
        status: status_label(&status).to_string(),
        exit_code: output.status.code(),
        stdout: String::from_utf8_lossy(&output.stdout).to_string(),
        stderr: String::from_utf8_lossy(&output.stderr).to_string(),
    }))
}

fn load_project_from_database(state: &BackendState, id: &str) -> Result<GuidedProject, String> {
    let database = state
        .database
        .as_ref()
        .ok_or_else(|| "database is not configured".to_string())?;
    let project_record = database
        .content()
        .project_by_id(id)
        .map_err(|error| error.to_string())?
        .ok_or_else(|| format!("project not found: {id}"))?;

    ProjectLoader::load_file(&project_record.source_path).map_err(|error| error.to_string())
}

fn project_detail_response(project: GuidedProject) -> ProjectDetailResponse {
    ProjectDetailResponse {
        id: project.metadata.id,
        title: project.metadata.title,
        language: project.metadata.language.as_str().to_string(),
        difficulty: project.metadata.difficulty.as_str().to_string(),
        tags: project.metadata.tags,
        source_path: project.metadata.source_path,
        overview: project.overview,
        milestones: project
            .milestones
            .into_iter()
            .map(milestone_response)
            .collect(),
        acceptance_tests: project.acceptance_tests,
        stretch_goals: project.stretch_goals,
    }
}

fn milestone_response(milestone: ProjectMilestone) -> MilestoneResponse {
    MilestoneResponse {
        id: milestone.id,
        title: milestone.title,
        position: milestone.position,
    }
}

fn acceptance_command_for_language(language: &str) -> PlannedValidationCommand {
    match language {
        "rust" => PlannedValidationCommand {
            program: "cargo",
            args: &["test"],
        },
        "c" | "mixed" => PlannedValidationCommand {
            program: "make",
            args: &["test"],
        },
        _ => PlannedValidationCommand {
            program: "true",
            args: &[],
        },
    }
}

async fn playground_capabilities() -> Json<Vec<PlaygroundCapabilityResponse>> {
    let languages = ["c", "rust"];
    Json(
        languages
            .into_iter()
            .map(|language| PlaygroundCapabilityResponse {
                language: language.to_string(),
                actions: playground_actions(),
            })
            .collect(),
    )
}

async fn run_playground(
    State(state): State<BackendState>,
    Json(request): Json<PlaygroundRunRequest>,
) -> Result<Json<PlaygroundRunResponse>, String> {
    let root = canonical_workspace_root(&request.workspace_path)?;
    let language = normalize_playground_language(&request.language)?;
    let action = normalize_playground_action(&request.action)?;
    let planned = playground_command_for(language, action);
    let command_text = format!("{} {}", planned.program, planned.args.join(" "))
        .trim()
        .to_string();

    state
        .event_bus
        .publish(ForgeEvent::Runner(RunnerEvent::RunStarted {
            command: command_text.clone(),
        }));

    let output = Command::new(planned.program)
        .args(planned.args)
        .current_dir(&root)
        .output()
        .map_err(|error| error.to_string())?;

    let status = if output.status.success() {
        RunStatus::Passed
    } else {
        RunStatus::Failed {
            exit_code: output.status.code(),
        }
    };

    state
        .event_bus
        .publish(ForgeEvent::Runner(RunnerEvent::RunFinished {
            status: status.clone(),
        }));

    Ok(Json(PlaygroundRunResponse {
        language: language.to_string(),
        action: action.to_string(),
        command: command_text,
        status: status_label(&status).to_string(),
        exit_code: output.status.code(),
        stdout: String::from_utf8_lossy(&output.stdout).to_string(),
        stderr: String::from_utf8_lossy(&output.stderr).to_string(),
    }))
}

fn playground_actions() -> Vec<PlaygroundActionResponse> {
    [
        ("compile", "Compile"),
        ("run", "Run"),
        ("test", "Test"),
        ("format", "Format"),
    ]
    .into_iter()
    .map(|(id, label)| PlaygroundActionResponse {
        id: id.to_string(),
        label: label.to_string(),
    })
    .collect()
}

fn normalize_playground_language(value: &str) -> Result<&'static str, String> {
    match value.trim().to_lowercase().as_str() {
        "c" => Ok("c"),
        "rust" => Ok("rust"),
        other => Err(format!("unsupported playground language: {other}")),
    }
}

fn normalize_playground_action(value: &str) -> Result<&'static str, String> {
    match value.trim().to_lowercase().as_str() {
        "compile" => Ok("compile"),
        "run" => Ok("run"),
        "test" => Ok("test"),
        "format" => Ok("format"),
        other => Err(format!("unsupported playground action: {other}")),
    }
}

fn playground_command_for(language: &str, action: &str) -> PlannedValidationCommand {
    match (language, action) {
        ("rust", "compile") => command_spec("cargo", &["check"]),
        ("rust", "run") => command_spec("cargo", &["run"]),
        ("rust", "test") => command_spec("cargo", &["test"]),
        ("rust", "format") => command_spec("cargo", &["fmt"]),
        ("c", "compile") => command_spec("make", &["build"]),
        ("c", "run") => command_spec("make", &["run"]),
        ("c", "test") => command_spec("make", &["test"]),
        ("c", "format") => command_spec("clang-format", &["-i"]),
        _ => command_spec("true", &[]),
    }
}

fn command_spec(program: &'static str, args: &'static [&'static str]) -> PlannedValidationCommand {
    PlannedValidationCommand { program, args }
}

async fn ai_mentor(
    State(state): State<BackendState>,
    Json(request): Json<AiMentorRequest>,
) -> Result<Json<AiResponse>, String> {
    if request.prompt.trim().is_empty() {
        return Err("prompt is required".to_string());
    }

    state
        .event_bus
        .publish(ForgeEvent::Ai(AiEvent::HintRequested {
            mode: request.mode.clone(),
        }));

    let provider = request
        .connection
        .as_ref()
        .map(|connection| connection.provider)
        .or(request.provider)
        .unwrap_or(AiProviderKind::Mock);
    validate_ai_connection(provider, request.connection.as_ref())?;

    let ai_request = AiRequest {
        mode: request.mode,
        prompt: request.prompt,
        workspace_context: request.workspace_context,
        provider,
        connection: request.connection,
    };
    let response = match provider {
        AiProviderKind::Ollama | AiProviderKind::LmStudio => {
            MentorService::new(ConfiguredLocalMentorProvider::new(provider))
                .respond(&ai_request)
                .await
                .map_err(|error| error.to_string())?
        }
        AiProviderKind::Mock => MentorService::new(MockMentorProvider)
            .respond(&ai_request)
            .await
            .map_err(|error| error.to_string())?,
        AiProviderKind::OpenAI | AiProviderKind::Anthropic | AiProviderKind::OpenRouter => {
            return Err("cloud AI providers are not configured in this build".to_string());
        }
    };

    state
        .event_bus
        .publish(ForgeEvent::Ai(AiEvent::ExplanationReady {
            topic: response.summary.clone(),
        }));

    Ok(Json(response))
}

fn validate_ai_connection(
    provider: AiProviderKind,
    connection: Option<&AiProviderConnection>,
) -> Result<(), String> {
    match provider {
        AiProviderKind::Mock => Ok(()),
        AiProviderKind::Ollama | AiProviderKind::LmStudio => {
            let connection =
                connection.ok_or_else(|| "local AI provider connection is required".to_string())?;
            if connection.provider != provider {
                return Err("connection provider does not match selected provider".to_string());
            }
            validate_ai_base_url(&connection.base_url)?;
            Ok(())
        }
        AiProviderKind::OpenAI | AiProviderKind::Anthropic | AiProviderKind::OpenRouter => {
            Err("cloud AI providers are not configured in this build".to_string())
        }
    }
}

fn validate_ai_base_url(base_url: &str) -> Result<(), String> {
    let trimmed = base_url.trim();
    let Some(rest) = trimmed
        .strip_prefix("http://")
        .or_else(|| trimmed.strip_prefix("https://"))
    else {
        return Err("AI provider URL must start with http:// or https://".to_string());
    };

    let host = rest.split('/').next().unwrap_or_default();
    if host.trim().is_empty() {
        return Err("AI provider URL must include a host".to_string());
    }
    if host.contains(' ') {
        return Err("AI provider URL host cannot contain spaces".to_string());
    }

    Ok(())
}

async fn analytics_report(
    State(state): State<BackendState>,
) -> Result<Json<AnalyticsReport>, String> {
    let database = state
        .database
        .as_ref()
        .ok_or_else(|| "database is not configured".to_string())?;
    let content = database.content();
    let mut inventory = Vec::new();

    for lesson in content.list_lessons().map_err(|error| error.to_string())? {
        inventory.push(ContentInventoryItem {
            content_id: lesson.id,
            content_type: ContentType::Lesson,
            language: lesson.language,
            title: lesson.title,
        });
    }

    for exercise in content
        .list_exercises()
        .map_err(|error| error.to_string())?
    {
        inventory.push(ContentInventoryItem {
            content_id: exercise.id,
            content_type: ContentType::Exercise,
            language: exercise.language,
            title: exercise.title,
        });
    }

    for project in content.list_projects().map_err(|error| error.to_string())? {
        for milestone in content
            .milestones_for_project(&project.id)
            .map_err(|error| error.to_string())?
        {
            inventory.push(ContentInventoryItem {
                content_id: milestone.id,
                content_type: ContentType::ProjectMilestone,
                language: project.language.clone(),
                title: format!("{}: {}", project.title, milestone.title),
            });
        }
    }

    let activities = database
        .progress()
        .list_for_user(LOCAL_USER_ID)
        .map_err(|error| error.to_string())?
        .into_iter()
        .filter_map(|record| {
            Some(LearningActivity {
                content_id: record.content_id,
                content_type: content_type_from_str(&record.content_type)?,
                status: progress_status_from_str(&record.status),
            })
        })
        .collect::<Vec<_>>();

    Ok(Json(build_report(&inventory, &activities)))
}

fn mark_exercise_completed(state: &BackendState, exercise_id: &str) -> Result<(), String> {
    let Some(database) = &state.database else {
        return Ok(());
    };
    let progress_id = progress_id_for(ContentType::Exercise, exercise_id);

    database
        .progress()
        .set_status(
            &progress_id,
            LOCAL_USER_ID,
            exercise_id,
            ContentType::Exercise.as_str(),
            "completed",
        )
        .map_err(|error| error.to_string())?;
    state
        .event_bus
        .publish(ForgeEvent::Progress(ProgressEvent::ExerciseCompleted {
            exercise_id: exercise_id.to_string(),
        }));

    Ok(())
}

fn mark_project_milestones_completed(
    state: &BackendState,
    project: &GuidedProject,
) -> Result<(), String> {
    let Some(database) = &state.database else {
        return Ok(());
    };

    for milestone in &project.milestones {
        let progress_id = progress_id_for(ContentType::ProjectMilestone, &milestone.id);
        database
            .progress()
            .set_status(
                &progress_id,
                LOCAL_USER_ID,
                &milestone.id,
                ContentType::ProjectMilestone.as_str(),
                "completed",
            )
            .map_err(|error| error.to_string())?;
        state.event_bus.publish(ForgeEvent::Progress(
            ProgressEvent::ProjectMilestoneCompleted {
                project_id: project.metadata.id.clone(),
                milestone_id: milestone.id.clone(),
            },
        ));
    }

    Ok(())
}

fn content_type_from_str(value: &str) -> Option<ContentType> {
    match value {
        "lesson" => Some(ContentType::Lesson),
        "exercise" => Some(ContentType::Exercise),
        "project_milestone" => Some(ContentType::ProjectMilestone),
        _ => None,
    }
}

fn progress_status_from_str(value: &str) -> ProgressStatus {
    match value {
        "completed" => ProgressStatus::Completed,
        "in_progress" => ProgressStatus::InProgress,
        _ => ProgressStatus::NotStarted,
    }
}

fn workspace_id_for_path(path: &str) -> String {
    let mut hasher = DefaultHasher::new();
    path.hash(&mut hasher);
    format!("workspace-{:016x}", hasher.finish())
}

fn progress_id_for(content_type: ContentType, content_id: &str) -> String {
    let mut hasher = DefaultHasher::new();
    content_type.as_str().hash(&mut hasher);
    content_id.hash(&mut hasher);
    format!("progress-{:016x}", hasher.finish())
}

fn canonical_workspace_root(root_path: &FsPath) -> Result<PathBuf, String> {
    let root = root_path
        .canonicalize()
        .map_err(|error| error.to_string())?;
    if !root.is_dir() {
        return Err("workspace root is not a directory".to_string());
    }
    Ok(root)
}

fn safe_workspace_path(root: &FsPath, relative_path: &FsPath) -> Result<PathBuf, String> {
    if relative_path.is_absolute()
        || relative_path
            .components()
            .any(|component| matches!(component, Component::ParentDir | Component::Prefix(_)))
    {
        return Err("workspace path must be relative and stay inside the workspace".to_string());
    }

    let path = root.join(relative_path);
    let canonical = path.canonicalize().map_err(|error| error.to_string())?;
    if !canonical.starts_with(root) {
        return Err("workspace path escapes the workspace root".to_string());
    }

    Ok(canonical)
}

fn collect_workspace_entries(
    root: &FsPath,
    directory: &FsPath,
    depth: usize,
    entries: &mut Vec<WorkspaceFileEntry>,
) -> io::Result<()> {
    if depth > 6 {
        return Ok(());
    }

    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let path = entry.path();
        let metadata = entry.metadata()?;
        let name = entry.file_name().to_string_lossy().to_string();

        if should_skip_workspace_entry(&name) {
            continue;
        }

        let relative_path = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .display()
            .to_string();

        if metadata.is_dir() {
            entries.push(WorkspaceFileEntry {
                path: relative_path,
                name,
                kind: "directory".to_string(),
                language: "unknown".to_string(),
                size_bytes: None,
            });
            collect_workspace_entries(root, &path, depth + 1, entries)?;
        } else if metadata.is_file() {
            entries.push(WorkspaceFileEntry {
                language: language_for_path(&path).to_string(),
                path: relative_path,
                name,
                kind: "file".to_string(),
                size_bytes: Some(metadata.len()),
            });
        }
    }

    Ok(())
}

struct WorkspaceContextCandidate {
    absolute_path: PathBuf,
    relative_path: PathBuf,
    priority: u8,
    size_bytes: u64,
}

fn collect_context_candidates(
    root: &FsPath,
    directory: &FsPath,
    depth: usize,
    focused_path: Option<&FsPath>,
    candidates: &mut Vec<WorkspaceContextCandidate>,
) -> io::Result<()> {
    if depth > 6 {
        return Ok(());
    }

    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let path = entry.path();
        let metadata = entry.metadata()?;
        let name = entry.file_name().to_string_lossy().to_string();

        if should_skip_workspace_entry(&name) {
            continue;
        }

        if metadata.is_dir() {
            collect_context_candidates(root, &path, depth + 1, focused_path, candidates)?;
            continue;
        }
        if !metadata.is_file() || !is_context_file(&path) {
            continue;
        }

        let relative_path = path.strip_prefix(root).unwrap_or(&path).to_path_buf();
        let mut priority = context_file_priority(&path);
        if focused_path.is_some_and(|focused| focused == path) {
            priority = priority.saturating_add(20);
        }

        candidates.push(WorkspaceContextCandidate {
            absolute_path: path,
            relative_path,
            priority,
            size_bytes: metadata.len(),
        });
    }

    Ok(())
}

fn should_skip_workspace_entry(name: &str) -> bool {
    matches!(
        name,
        ".git" | "target" | "node_modules" | ".DS_Store" | "dist" | "build"
    )
}

fn is_context_file(path: &FsPath) -> bool {
    matches!(
        path.extension().and_then(|extension| extension.to_str()),
        Some(
            "c" | "h"
                | "rs"
                | "ts"
                | "js"
                | "vue"
                | "css"
                | "toml"
                | "md"
                | "json"
                | "txt"
                | "yml"
                | "yaml"
        )
    )
}

fn context_file_priority(path: &FsPath) -> u8 {
    match path.extension().and_then(|extension| extension.to_str()) {
        Some("rs" | "c" | "h") => 10,
        Some("ts" | "js" | "vue") => 9,
        Some("css") => 6,
        Some("toml") => 8,
        Some("md") => 5,
        Some("json" | "yml" | "yaml") => 4,
        Some("txt") => 2,
        _ => 0,
    }
}

fn clip_context_file(contents: &str, max_bytes: usize) -> String {
    if contents.len() <= max_bytes {
        return contents.to_string();
    }

    let mut end = max_bytes.min(contents.len());
    while !contents.is_char_boundary(end) {
        end -= 1;
    }
    format!(
        "{}\n\n[truncated: file exceeded {} bytes]",
        &contents[..end],
        max_bytes
    )
}

fn language_for_path(path: &FsPath) -> &'static str {
    match path.extension().and_then(|extension| extension.to_str()) {
        Some("c" | "h") => "c",
        Some("rs") => "rust",
        Some("ts") => "typescript",
        Some("js") => "javascript",
        Some("vue") => "vue",
        Some("css") => "css",
        Some("toml") => "toml",
        Some("md") => "markdown",
        Some("json") => "json",
        Some("txt") => "text",
        Some("yml" | "yaml") => "yaml",
        _ => "text",
    }
}

#[derive(Debug, Deserialize)]
struct EventsQuery {
    replay_ready: Option<bool>,
}

async fn events_ws(
    State(state): State<BackendState>,
    Query(query): Query<EventsQuery>,
    upgrade: WebSocketUpgrade,
) -> impl IntoResponse {
    upgrade.on_upgrade(move |socket| handle_events_socket(socket, state, query.replay_ready))
}

async fn handle_events_socket(socket: WebSocket, state: BackendState, replay_ready: Option<bool>) {
    let (mut sender, mut receiver) = socket.split();
    let mut events = state.event_bus.subscribe();

    if replay_ready.unwrap_or(false) {
        let ready = ForgeEvent::System(SystemEvent::Ready {
            version: env!("CARGO_PKG_VERSION").into(),
        });
        if let Ok(message) = ready.to_ws_message() {
            if sender.send(Message::Text(message)).await.is_err() {
                return;
            }
        }
    }

    loop {
        tokio::select! {
            event = events.recv() => {
                let Ok(event) = event else {
                    break;
                };
                let Ok(message) = event.to_ws_message() else {
                    continue;
                };
                if sender.send(Message::Text(message)).await.is_err() {
                    break;
                }
            }
            message = receiver.next() => {
                match message {
                    Some(Ok(Message::Close(_))) | None => break,
                    Some(Ok(_)) => {}
                    Some(Err(_)) => break,
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_supported_playground_languages() {
        assert_eq!(normalize_playground_language("c"), Ok("c"));
        assert_eq!(normalize_playground_language("Rust"), Ok("rust"));
        assert!(normalize_playground_language("python").is_err());
    }

    #[test]
    fn normalizes_supported_playground_actions() {
        assert_eq!(normalize_playground_action("compile"), Ok("compile"));
        assert_eq!(normalize_playground_action("RUN"), Ok("run"));
        assert_eq!(normalize_playground_action("test"), Ok("test"));
        assert_eq!(normalize_playground_action("format"), Ok("format"));
        assert!(normalize_playground_action("deploy").is_err());
    }

    #[test]
    fn exposes_four_actions_per_language() {
        assert_eq!(playground_actions().len(), 4);
    }

    #[test]
    fn plans_language_specific_playground_commands() {
        assert_eq!(playground_command_for("rust", "compile").program, "cargo");
        assert_eq!(playground_command_for("rust", "compile").args, &["check"]);
        assert_eq!(playground_command_for("c", "test").program, "make");
        assert_eq!(playground_command_for("c", "format").program, "clang-format");
    }
}
