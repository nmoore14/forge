//! Command-line workflows for Forge.

use futures_util::StreamExt;
use reqwest::{Client, Method, StatusCode};
use serde_json::{json, Value};
use std::{fmt, fs, path::Path, process, time::Duration};
use tokio_tungstenite::connect_async;
use url::Url;

const DEFAULT_BACKEND: &str = "http://127.0.0.1:4848";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CliOptions {
    backend: String,
    format: OutputFormat,
    command: Command,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OutputFormat {
    Human,
    Json,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Command {
    Health,
    WorkspaceOpen {
        path: String,
    },
    WorkspaceFiles {
        root_path: String,
    },
    WorkspaceRead {
        root_path: String,
        path: String,
    },
    WorkspaceContext {
        root_path: String,
        focused_path: Option<String>,
    },
    ContentList {
        kind: ContentKind,
    },
    ContentGet {
        kind: ContentKind,
        id: String,
    },
    ValidateExercise {
        id: String,
        workspace_path: String,
    },
    AcceptProject {
        id: String,
        workspace_path: String,
        language: Option<String>,
    },
    PlaygroundCapabilities,
    PlaygroundRun {
        workspace_path: String,
        language: String,
        action: String,
    },
    AiMentor {
        mode: String,
        prompt: String,
        workspace_path: Option<String>,
        focused_path: Option<String>,
        provider: String,
        connection: Option<AiConnectionInput>,
        watch: bool,
        git_diff: bool,
    },
    AnalyticsReport,
    EditorInsert {
        adapter: EditorAdapter,
        request: EditorInsertRequest,
    },
    Trace {
        replay_ready: bool,
    },
    Help,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ContentKind {
    Lessons,
    Exercises,
    Projects,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct AiConnectionInput {
    name: String,
    provider: String,
    base_url: String,
    model: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EditorAdapter {
    Neovim,
    Zed,
    VsCode,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct EditorInsertRequest {
    kind: EditorInsertKind,
    target: EditorInsertTarget,
    comment_style: CommentStyle,
    text: String,
    server: Option<String>,
    apply: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EditorInsertKind {
    Hint,
    Todo,
    Explanation,
    Review,
    Lesson,
    Note,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EditorInsertTarget {
    Cursor,
    Selection,
    Header,
    Footer,
    Scratch,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CommentStyle {
    Auto,
    C,
    Rust,
    Shell,
    Plain,
}

#[derive(Debug)]
pub enum CliError {
    Usage(String),
    Http(String),
    Backend { status: StatusCode, body: String },
    Json(serde_json::Error),
    WebSocket(String),
    Editor(String),
}

impl fmt::Display for CliError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CliError::Usage(message) => write!(formatter, "{message}\n\n{}", help_text()),
            CliError::Http(message) => write!(formatter, "{message}"),
            CliError::Backend { status, body } => {
                write!(formatter, "backend returned {status}: {body}")
            }
            CliError::Json(error) => write!(formatter, "invalid JSON response: {error}"),
            CliError::WebSocket(message) => write!(formatter, "{message}"),
            CliError::Editor(message) => write!(formatter, "{message}"),
        }
    }
}

impl std::error::Error for CliError {}

impl From<serde_json::Error> for CliError {
    fn from(error: serde_json::Error) -> Self {
        CliError::Json(error)
    }
}

pub async fn run(args: impl IntoIterator<Item = String>) -> Result<(), CliError> {
    let options = parse_args(args)?;
    if options.command == Command::Help {
        println!("{}", help_text());
        return Ok(());
    }

    let response = if is_local_command(&options.command) {
        execute_local(&options.command)?
    } else {
        let client = ApiClient::new(options.backend.clone())?;
        execute(&client, &options.command, options.format).await?
    };
    if is_streaming_command(&options.command) {
        Ok(())
    } else {
        print_response(options.format, &options.command, &response)
    }
}

fn parse_args(args: impl IntoIterator<Item = String>) -> Result<CliOptions, CliError> {
    let mut args: Vec<String> = args.into_iter().collect();
    let mut backend = std::env::var("FORGE_BACKEND_URL").unwrap_or_else(|_| DEFAULT_BACKEND.into());
    let mut format = OutputFormat::Human;
    let mut index = 0;

    while index < args.len() {
        match args[index].as_str() {
            "--backend" => {
                backend = take_value(&args, &mut index, "--backend")?;
            }
            "--format" => {
                let value = take_value(&args, &mut index, "--format")?;
                format = parse_format(&value)?;
            }
            "--json" => {
                format = OutputFormat::Json;
                args.remove(index);
                continue;
            }
            "--help" | "-h" => {
                return Ok(CliOptions {
                    backend,
                    format,
                    command: Command::Help,
                });
            }
            _ => {
                break;
            }
        }
        args.remove(index);
        args.remove(index);
    }

    let command = parse_command(&args[index..])?;
    Ok(CliOptions {
        backend,
        format,
        command,
    })
}

fn parse_command(args: &[String]) -> Result<Command, CliError> {
    let Some(root) = args.first().map(String::as_str) else {
        return Ok(Command::Help);
    };

    match root {
        "health" => expect_no_extra(args, Command::Health),
        "workspace" => parse_workspace(&args[1..]),
        "content" => parse_content(&args[1..]),
        "validate" => parse_validate(&args[1..]),
        "accept" => parse_accept(&args[1..]),
        "playground" => parse_playground(&args[1..]),
        "ai" => parse_ai(&args[1..]),
        "analytics" => parse_analytics(&args[1..]),
        "editor" => parse_editor(&args[1..]),
        "trace" => parse_trace(&args[1..]),
        "help" => Ok(Command::Help),
        other => Err(CliError::Usage(format!("unknown command: {other}"))),
    }
}

fn parse_workspace(args: &[String]) -> Result<Command, CliError> {
    match args.first().map(String::as_str) {
        Some("open") => Ok(Command::WorkspaceOpen {
            path: required_arg(args, 1, "workspace open <path>")?,
        }),
        Some("files") => Ok(Command::WorkspaceFiles {
            root_path: required_arg(args, 1, "workspace files <root_path>")?,
        }),
        Some("read") => Ok(Command::WorkspaceRead {
            root_path: required_arg(args, 1, "workspace read <root_path> <path>")?,
            path: required_arg(args, 2, "workspace read <root_path> <path>")?,
        }),
        Some("context") => {
            let root_path =
                required_arg(args, 1, "workspace context <root_path> [--focused <path>]")?;
            let mut focused_path = None;
            let mut index = 2;
            while index < args.len() {
                match args[index].as_str() {
                    "--focused" => focused_path = Some(take_value(args, &mut index, "--focused")?),
                    other => {
                        return Err(CliError::Usage(format!(
                            "unknown workspace context option: {other}"
                        )))
                    }
                }
                index += 2;
            }
            Ok(Command::WorkspaceContext {
                root_path,
                focused_path,
            })
        }
        _ => Err(CliError::Usage(
            "usage: forge workspace <open|files|read|context> ...".to_string(),
        )),
    }
}

fn parse_content(args: &[String]) -> Result<Command, CliError> {
    match args.first().map(String::as_str) {
        Some("lessons") => Ok(Command::ContentList {
            kind: ContentKind::Lessons,
        }),
        Some("lesson") => Ok(Command::ContentGet {
            kind: ContentKind::Lessons,
            id: required_arg(args, 1, "content lesson <id>")?,
        }),
        Some("exercises") => Ok(Command::ContentList {
            kind: ContentKind::Exercises,
        }),
        Some("exercise") => Ok(Command::ContentGet {
            kind: ContentKind::Exercises,
            id: required_arg(args, 1, "content exercise <id>")?,
        }),
        Some("projects") => Ok(Command::ContentList {
            kind: ContentKind::Projects,
        }),
        Some("project") => Ok(Command::ContentGet {
            kind: ContentKind::Projects,
            id: required_arg(args, 1, "content project <id>")?,
        }),
        _ => Err(CliError::Usage(
            "usage: forge content <lessons|lesson|exercises|exercise|projects|project> ..."
                .to_string(),
        )),
    }
}

fn parse_validate(args: &[String]) -> Result<Command, CliError> {
    match args.first().map(String::as_str) {
        Some("exercise") => Ok(Command::ValidateExercise {
            id: required_arg(args, 1, "validate exercise <id> <workspace_path>")?,
            workspace_path: required_arg(args, 2, "validate exercise <id> <workspace_path>")?,
        }),
        _ => Err(CliError::Usage(
            "usage: forge validate exercise <id> <workspace_path>".to_string(),
        )),
    }
}

fn parse_accept(args: &[String]) -> Result<Command, CliError> {
    match args.first().map(String::as_str) {
        Some("project") => {
            let id = required_arg(args, 1, "accept project <id> <workspace_path>")?;
            let workspace_path = required_arg(args, 2, "accept project <id> <workspace_path>")?;
            let mut language = None;
            let mut index = 3;
            while index < args.len() {
                match args[index].as_str() {
                    "--language" => language = Some(take_value(args, &mut index, "--language")?),
                    other => {
                        return Err(CliError::Usage(format!(
                            "unknown accept project option: {other}"
                        )))
                    }
                }
                index += 2;
            }
            Ok(Command::AcceptProject {
                id,
                workspace_path,
                language,
            })
        }
        _ => Err(CliError::Usage(
            "usage: forge accept project <id> <workspace_path> [--language <language>]".to_string(),
        )),
    }
}

fn parse_playground(args: &[String]) -> Result<Command, CliError> {
    match args.first().map(String::as_str) {
        Some("capabilities") => Ok(Command::PlaygroundCapabilities),
        Some("run") => Ok(Command::PlaygroundRun {
            workspace_path: required_arg(
                args,
                1,
                "playground run <workspace_path> <language> <action>",
            )?,
            language: required_arg(
                args,
                2,
                "playground run <workspace_path> <language> <action>",
            )?,
            action: required_arg(
                args,
                3,
                "playground run <workspace_path> <language> <action>",
            )?,
        }),
        _ => Err(CliError::Usage(
            "usage: forge playground <capabilities|run> ...".to_string(),
        )),
    }
}

fn parse_ai(args: &[String]) -> Result<Command, CliError> {
    match args.first().map(String::as_str) {
        Some("mentor") => {
            let mode = required_arg(args, 1, "ai mentor <mode> <prompt> [options]")?;
            let mut index = 2;
            let prompt = if args
                .get(index)
                .is_some_and(|value| !value.starts_with("--"))
            {
                let value = args[index].clone();
                index += 1;
                value
            } else {
                default_ai_watch_prompt(&mode).to_string()
            };
            let mut workspace_path = None;
            let mut focused_path = None;
            let mut provider = "mock".to_string();
            let mut connection_name = None;
            let mut base_url = None;
            let mut model = None;
            let mut watch = false;
            let mut git_diff = false;
            while index < args.len() {
                match args[index].as_str() {
                    "--workspace" => {
                        workspace_path = Some(take_value(args, &mut index, "--workspace")?)
                    }
                    "--focused" => focused_path = Some(take_value(args, &mut index, "--focused")?),
                    "--provider" => provider = take_value(args, &mut index, "--provider")?,
                    "--connection-name" => {
                        connection_name = Some(take_value(args, &mut index, "--connection-name")?)
                    }
                    "--base-url" => base_url = Some(take_value(args, &mut index, "--base-url")?),
                    "--model" => model = Some(take_value(args, &mut index, "--model")?),
                    "--watch" => {
                        watch = true;
                        index += 1;
                        continue;
                    }
                    "--git-diff" => {
                        git_diff = true;
                        index += 1;
                        continue;
                    }
                    other => {
                        return Err(CliError::Usage(format!(
                            "unknown ai mentor option: {other}"
                        )))
                    }
                }
                index += 2;
            }
            if (watch || git_diff) && workspace_path.is_none() {
                return Err(CliError::Usage(
                    "ai mentor --watch and --git-diff require --workspace <path>".to_string(),
                ));
            }
            let connection = match (connection_name, base_url) {
                (Some(name), Some(base_url)) => Some(AiConnectionInput {
                    name,
                    provider: provider.clone(),
                    base_url,
                    model,
                }),
                (None, None) => None,
                _ => {
                    return Err(CliError::Usage(
                        "--connection-name and --base-url must be provided together".to_string(),
                    ))
                }
            };
            Ok(Command::AiMentor {
                mode,
                prompt,
                workspace_path,
                focused_path,
                provider,
                connection,
                watch,
                git_diff,
            })
        }
        _ => Err(CliError::Usage(
            "usage: forge ai mentor <mode> <prompt> [options]".to_string(),
        )),
    }
}

fn parse_analytics(args: &[String]) -> Result<Command, CliError> {
    match args.first().map(String::as_str) {
        Some("report") => Ok(Command::AnalyticsReport),
        _ => Err(CliError::Usage("usage: forge analytics report".to_string())),
    }
}

fn parse_editor(args: &[String]) -> Result<Command, CliError> {
    let adapter = match args.first().map(String::as_str) {
        Some("neovim" | "nvim") => EditorAdapter::Neovim,
        Some("zed") => EditorAdapter::Zed,
        Some("vscode" | "vs-code" | "code") => EditorAdapter::VsCode,
        _ => {
            return Err(CliError::Usage(
                "usage: forge editor <neovim|zed|vscode> insert --text <text> [options]"
                    .to_string(),
            ))
        }
    };

    match args.get(1).map(String::as_str) {
        Some("insert") => Ok(Command::EditorInsert {
            adapter,
            request: parse_editor_insert(adapter, &args[2..])?,
        }),
        _ => Err(CliError::Usage(
            "usage: forge editor <neovim|zed|vscode> insert --text <text> [options]".to_string(),
        )),
    }
}

fn parse_editor_insert(
    adapter: EditorAdapter,
    args: &[String],
) -> Result<EditorInsertRequest, CliError> {
    let mut kind = EditorInsertKind::Note;
    let mut target = EditorInsertTarget::Cursor;
    let mut comment_style = CommentStyle::Auto;
    let mut text = None;
    let mut server = None;
    let mut apply = false;
    let mut index = 0;

    while index < args.len() {
        match args[index].as_str() {
            "--kind" => kind = parse_editor_insert_kind(&take_value(args, &mut index, "--kind")?)?,
            "--target" => {
                target = parse_editor_insert_target(&take_value(args, &mut index, "--target")?)?
            }
            "--comment-style" => {
                comment_style =
                    parse_comment_style(&take_value(args, &mut index, "--comment-style")?)?
            }
            "--text" => text = Some(take_value(args, &mut index, "--text")?),
            "--server" => server = Some(take_value(args, &mut index, "--server")?),
            "--apply" => {
                apply = true;
                index += 1;
                continue;
            }
            other => {
                return Err(CliError::Usage(format!(
                    "unknown editor insert option: {other}"
                )))
            }
        }
        index += 2;
    }

    if apply && adapter == EditorAdapter::Neovim && server.is_none() {
        server = std::env::var("NVIM_LISTEN_ADDRESS").ok();
    }

    Ok(EditorInsertRequest {
        kind,
        target,
        comment_style,
        text: text.ok_or_else(|| {
            CliError::Usage(
                "usage: forge editor <neovim|zed|vscode> insert --text <text> [options]"
                    .to_string(),
            )
        })?,
        server,
        apply,
    })
}

fn parse_editor_insert_kind(value: &str) -> Result<EditorInsertKind, CliError> {
    match value {
        "hint" => Ok(EditorInsertKind::Hint),
        "todo" => Ok(EditorInsertKind::Todo),
        "explanation" => Ok(EditorInsertKind::Explanation),
        "review" => Ok(EditorInsertKind::Review),
        "lesson" => Ok(EditorInsertKind::Lesson),
        "note" => Ok(EditorInsertKind::Note),
        other => Err(CliError::Usage(format!(
            "unsupported editor insert kind: {other}"
        ))),
    }
}

fn parse_editor_insert_target(value: &str) -> Result<EditorInsertTarget, CliError> {
    match value {
        "cursor" => Ok(EditorInsertTarget::Cursor),
        "selection" => Ok(EditorInsertTarget::Selection),
        "header" => Ok(EditorInsertTarget::Header),
        "footer" => Ok(EditorInsertTarget::Footer),
        "scratch" => Ok(EditorInsertTarget::Scratch),
        other => Err(CliError::Usage(format!(
            "unsupported editor insert target: {other}"
        ))),
    }
}

fn parse_comment_style(value: &str) -> Result<CommentStyle, CliError> {
    match value {
        "auto" => Ok(CommentStyle::Auto),
        "c" => Ok(CommentStyle::C),
        "rust" => Ok(CommentStyle::Rust),
        "shell" => Ok(CommentStyle::Shell),
        "plain" => Ok(CommentStyle::Plain),
        other => Err(CliError::Usage(format!(
            "unsupported comment style: {other}"
        ))),
    }
}

fn parse_trace(args: &[String]) -> Result<Command, CliError> {
    let mut replay_ready = true;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--no-replay-ready" => replay_ready = false,
            other => return Err(CliError::Usage(format!("unknown trace option: {other}"))),
        }
        index += 1;
    }
    Ok(Command::Trace { replay_ready })
}

fn expect_no_extra(args: &[String], command: Command) -> Result<Command, CliError> {
    if args.len() == 1 {
        Ok(command)
    } else {
        Err(CliError::Usage(format!(
            "unexpected argument for {}: {}",
            args[0], args[1]
        )))
    }
}

fn required_arg(args: &[String], index: usize, usage: &str) -> Result<String, CliError> {
    args.get(index)
        .cloned()
        .ok_or_else(|| CliError::Usage(format!("usage: forge {usage}")))
}

fn take_value(args: &[String], index: &mut usize, flag: &str) -> Result<String, CliError> {
    args.get(*index + 1)
        .cloned()
        .ok_or_else(|| CliError::Usage(format!("{flag} requires a value")))
}

fn parse_format(value: &str) -> Result<OutputFormat, CliError> {
    match value {
        "human" => Ok(OutputFormat::Human),
        "json" => Ok(OutputFormat::Json),
        other => Err(CliError::Usage(format!(
            "unsupported output format: {other}"
        ))),
    }
}

struct ApiClient {
    backend: Url,
    http: Client,
}

impl ApiClient {
    fn new(backend: String) -> Result<Self, CliError> {
        let backend = Url::parse(backend.trim_end_matches('/'))
            .map_err(|error| CliError::Usage(format!("invalid backend URL: {error}")))?;
        let http = Client::builder()
            .timeout(Duration::from_secs(120))
            .build()
            .map_err(|error| CliError::Http(format!("failed to build HTTP client: {error}")))?;
        Ok(Self { backend, http })
    }

    async fn get(&self, path: &str) -> Result<Value, CliError> {
        self.request(Method::GET, path, None).await
    }

    async fn post(&self, path: &str, body: Value) -> Result<Value, CliError> {
        self.request(Method::POST, path, Some(body)).await
    }

    async fn request(
        &self,
        method: Method,
        path: &str,
        body: Option<Value>,
    ) -> Result<Value, CliError> {
        let url = self
            .backend
            .join(path.trim_start_matches('/'))
            .map_err(|error| CliError::Usage(format!("invalid request path: {error}")))?;
        let mut request = self.http.request(method, url);
        if let Some(body) = body {
            request = request.json(&body);
        }
        let response = request
            .send()
            .await
            .map_err(|error| CliError::Http(format!("backend request failed: {error}")))?;
        let status = response.status();
        let body = response
            .text()
            .await
            .map_err(|error| CliError::Http(format!("failed to read backend response: {error}")))?;
        if !status.is_success() {
            return Err(CliError::Backend { status, body });
        }
        if body.trim().is_empty() {
            Ok(Value::Null)
        } else {
            Ok(serde_json::from_str(&body)?)
        }
    }

    fn ws_events_url(&self, replay_ready: bool) -> Result<Url, CliError> {
        let mut url = self
            .backend
            .join("ws/events")
            .map_err(|error| CliError::Usage(format!("invalid trace URL: {error}")))?;
        match url.scheme() {
            "http" => url
                .set_scheme("ws")
                .map_err(|_| CliError::Usage("invalid ws URL scheme".to_string()))?,
            "https" => url
                .set_scheme("wss")
                .map_err(|_| CliError::Usage("invalid wss URL scheme".to_string()))?,
            scheme => {
                return Err(CliError::Usage(format!(
                    "backend URL must use http or https, got {scheme}"
                )))
            }
        }
        if !replay_ready {
            url.query_pairs_mut().append_pair("replay_ready", "false");
        }
        Ok(url)
    }
}

async fn execute(
    client: &ApiClient,
    command: &Command,
    format: OutputFormat,
) -> Result<Value, CliError> {
    match command {
        Command::Health => client.get("/health").await,
        Command::WorkspaceOpen { path } => {
            client
                .post("/api/workspaces/open", json!({ "path": path }))
                .await
        }
        Command::WorkspaceFiles { root_path } => {
            client
                .post("/api/workspaces/files", json!({ "root_path": root_path }))
                .await
        }
        Command::WorkspaceRead { root_path, path } => {
            client
                .post(
                    "/api/workspaces/files/read",
                    json!({ "root_path": root_path, "path": path }),
                )
                .await
        }
        Command::WorkspaceContext {
            root_path,
            focused_path,
        } => {
            client
                .post(
                    "/api/workspaces/context",
                    json!({ "root_path": root_path, "focused_path": focused_path }),
                )
                .await
        }
        Command::ContentList { kind } => client.get(content_list_path(*kind)).await,
        Command::ContentGet { kind, id } => {
            client
                .get(&format!("{}/{}", content_list_path(*kind), id))
                .await
        }
        Command::ValidateExercise { id, workspace_path } => {
            client
                .post(
                    &format!("/api/exercises/{id}/validate"),
                    json!({ "workspace_path": workspace_path }),
                )
                .await
        }
        Command::AcceptProject {
            id,
            workspace_path,
            language,
        } => {
            client
                .post(
                    &format!("/api/projects/{id}/acceptance"),
                    json!({ "workspace_path": workspace_path, "language": language }),
                )
                .await
        }
        Command::PlaygroundCapabilities => client.get("/api/playground/capabilities").await,
        Command::PlaygroundRun {
            workspace_path,
            language,
            action,
        } => {
            client
                .post(
                    "/api/playground/run",
                    json!({
                        "workspace_path": workspace_path,
                        "language": language,
                        "action": action,
                    }),
                )
                .await
        }
        Command::AiMentor {
            mode,
            prompt,
            workspace_path,
            focused_path,
            provider,
            connection,
            watch,
            git_diff,
        } => {
            if *watch {
                return watch_ai_mentor(
                    client,
                    WatchAiRequest {
                        mode,
                        prompt,
                        workspace_path: workspace_path.as_deref().ok_or_else(|| {
                            CliError::Usage(
                                "ai mentor --watch requires --workspace <path>".to_string(),
                            )
                        })?,
                        focused_path: focused_path.as_deref(),
                        provider,
                        connection: connection.as_ref(),
                        format,
                        git_diff: *git_diff,
                    },
                )
                .await;
            }
            let workspace_context = mentor_workspace_context(
                client,
                workspace_path.as_deref(),
                focused_path.as_deref(),
                *git_diff,
            )
            .await?;
            let prompt = mentor_prompt(prompt, *git_diff);
            client
                .post(
                    "/api/ai/mentor",
                    json!({
                        "mode": mode,
                        "prompt": prompt,
                        "workspace_context": workspace_context,
                        "provider": provider,
                        "connection": connection.as_ref().map(connection_payload),
                    }),
                )
                .await
        }
        Command::AnalyticsReport => client.get("/api/analytics/report").await,
        Command::EditorInsert { adapter, request } => execute_editor_insert(*adapter, request),
        Command::Trace { replay_ready } => trace_events(client, *replay_ready).await,
        Command::Help => Ok(Value::Null),
    }
}

fn execute_editor_insert(
    adapter: EditorAdapter,
    request: &EditorInsertRequest,
) -> Result<Value, CliError> {
    let plan = editor_insert_plan(adapter, request);
    if !request.apply {
        return Ok(plan);
    }

    match adapter {
        EditorAdapter::Neovim => apply_neovim_insert(request, &plan),
        EditorAdapter::Zed => Err(CliError::Editor(
            "Zed editor bridge is queued after Neovim and is not implemented yet".to_string(),
        )),
        EditorAdapter::VsCode => Err(CliError::Editor(
            "VS Code editor bridge is queued after Zed and is not implemented yet".to_string(),
        )),
    }
}

fn editor_insert_plan(adapter: EditorAdapter, request: &EditorInsertRequest) -> Value {
    let payload = format_insert_payload(request);
    json!({
        "adapter": editor_adapter_name(adapter),
        "action": "insert",
        "status": if request.apply { "ready_to_apply" } else { "preview" },
        "requires_explicit_apply": true,
        "undo_friendly": true,
        "target": editor_insert_target_name(request.target),
        "kind": editor_insert_kind_name(request.kind),
        "comment_style": comment_style_name(request.comment_style),
        "server": request.server,
        "payload": payload,
        "next_adapters": ["zed", "vscode"],
    })
}

fn format_insert_payload(request: &EditorInsertRequest) -> String {
    let label = match request.kind {
        EditorInsertKind::Hint => "Forge hint",
        EditorInsertKind::Todo => "Forge TODO",
        EditorInsertKind::Explanation => "Forge explanation",
        EditorInsertKind::Review => "Forge review",
        EditorInsertKind::Lesson => "Forge lesson",
        EditorInsertKind::Note => "Forge note",
    };
    let prefix = match request.comment_style {
        CommentStyle::C | CommentStyle::Rust | CommentStyle::Auto => "//",
        CommentStyle::Shell => "#",
        CommentStyle::Plain => "",
    };
    let text = request.text.trim();
    if prefix.is_empty() {
        format!("{label}: {text}")
    } else {
        format!("{prefix} {label}: {text}")
    }
}

fn apply_neovim_insert(request: &EditorInsertRequest, plan: &Value) -> Result<Value, CliError> {
    if request.target != EditorInsertTarget::Cursor {
        return Err(CliError::Editor(
            "Neovim apply currently supports only --target cursor; use preview output for other targets"
                .to_string(),
        ));
    }
    let server = request.server.as_deref().ok_or_else(|| {
        CliError::Editor(
            "Neovim apply requires --server <address> or NVIM_LISTEN_ADDRESS".to_string(),
        )
    })?;
    let payload = string_field(plan, "payload");
    let payload_path = write_temp_payload(payload)?;
    let expression = neovim_insert_expression(&payload_path);
    let output = process::Command::new("nvim")
        .args(["--server", server, "--remote-expr", &expression])
        .output()
        .map_err(|error| CliError::Editor(format!("failed to run nvim: {error}")))?;
    let _ = fs::remove_file(&payload_path);

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(CliError::Editor(format!(
            "Neovim insert failed: {}",
            if stderr.is_empty() {
                output.status.to_string()
            } else {
                stderr
            }
        )));
    }

    let mut applied = plan.clone();
    applied["status"] = json!("applied");
    applied["neovim_response"] = json!(String::from_utf8_lossy(&output.stdout).trim());
    Ok(applied)
}

fn write_temp_payload(payload: &str) -> Result<String, CliError> {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "forge-neovim-insert-{}-{}.txt",
        process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or_default()
    ));
    fs::write(&path, payload)
        .map_err(|error| CliError::Editor(format!("failed to write insert payload: {error}")))?;
    Ok(path.to_string_lossy().into_owned())
}

fn neovim_insert_expression(payload_path: &str) -> String {
    // `luaeval()` accepts a Lua expression, not a top-level statement chunk. Wrap the
    // insertion statements in an immediately invoked function so `local` and `return`
    // are valid in that expression context.
    let lua = "(function() local file=assert(io.open(_A,'r')); local text=file:read('*a'); file:close(); local lines=vim.split(text,'\\n',{plain=true}); if #lines>0 and lines[#lines]=='' then table.remove(lines,#lines) end; vim.api.nvim_put(lines,'l',true,true); return 'ok' end)()";
    format!(
        "luaeval('{}', '{}')",
        vimscript_single_quote(lua),
        vimscript_single_quote(payload_path)
    )
}

fn vimscript_single_quote(value: &str) -> String {
    value.replace('\'', "''")
}

fn is_streaming_command(command: &Command) -> bool {
    matches!(command, Command::Trace { .. })
        || matches!(command, Command::AiMentor { watch: true, .. })
}

fn is_local_command(command: &Command) -> bool {
    matches!(command, Command::EditorInsert { .. })
}

fn execute_local(command: &Command) -> Result<Value, CliError> {
    match command {
        Command::EditorInsert { adapter, request } => execute_editor_insert(*adapter, request),
        _ => Ok(Value::Null),
    }
}

fn content_list_path(kind: ContentKind) -> &'static str {
    match kind {
        ContentKind::Lessons => "/api/lessons",
        ContentKind::Exercises => "/api/exercises",
        ContentKind::Projects => "/api/projects",
    }
}

fn connection_payload(connection: &AiConnectionInput) -> Value {
    json!({
        "name": connection.name,
        "provider": connection.provider,
        "base_url": connection.base_url,
        "model": connection.model,
    })
}

async fn trace_events(client: &ApiClient, replay_ready: bool) -> Result<Value, CliError> {
    let url = client.ws_events_url(replay_ready)?;
    let (socket, _) = connect_async(url.as_str()).await.map_err(|error| {
        CliError::WebSocket(format!("failed to connect to event stream: {error}"))
    })?;
    let (_, mut reader) = socket.split();

    while let Some(message) = reader.next().await {
        let message = message
            .map_err(|error| CliError::WebSocket(format!("event stream failed: {error}")))?;
        if message.is_text() {
            println!("{}", message.into_text().unwrap_or_default());
        }
    }

    Ok(json!({ "status": "closed" }))
}

struct WatchAiRequest<'a> {
    mode: &'a str,
    prompt: &'a str,
    workspace_path: &'a str,
    focused_path: Option<&'a str>,
    provider: &'a str,
    connection: Option<&'a AiConnectionInput>,
    format: OutputFormat,
    git_diff: bool,
}

async fn watch_ai_mentor(
    client: &ApiClient,
    request: WatchAiRequest<'_>,
) -> Result<Value, CliError> {
    client
        .post(
            "/api/workspaces/open",
            json!({ "path": request.workspace_path }),
        )
        .await?;

    let url = client.ws_events_url(false)?;
    let (socket, _) = connect_async(url.as_str()).await.map_err(|error| {
        CliError::WebSocket(format!("failed to connect to event stream: {error}"))
    })?;
    let (_, mut reader) = socket.split();

    if request.format == OutputFormat::Human {
        println!("watching {}", request.workspace_path);
    }

    while let Some(message) = reader.next().await {
        let message = message
            .map_err(|error| CliError::WebSocket(format!("event stream failed: {error}")))?;
        if !message.is_text() {
            continue;
        }

        let event_text = message.into_text().unwrap_or_default();
        let Ok(event) = serde_json::from_str::<Value>(&event_text) else {
            continue;
        };
        let Some(event_type) = event.get("type").and_then(Value::as_str) else {
            continue;
        };
        if !matches!(
            event_type,
            "watcher.file_changed" | "watcher.file_created" | "watcher.file_deleted"
        ) {
            continue;
        }

        let changed_path = event
            .pointer("/payload/path")
            .and_then(Value::as_str)
            .unwrap_or("");
        let focused_path = request.focused_path.or_else(|| {
            if changed_path.is_empty() {
                None
            } else {
                Some(changed_path)
            }
        });
        let response = match run_ai_mentor_once(
            client,
            request.mode,
            request.prompt,
            Some(request.workspace_path),
            focused_path,
            request.provider,
            request.connection,
            request.git_diff,
        )
        .await
        {
            Ok(response) => response,
            Err(CliError::Editor(message))
                if request.git_diff && message.starts_with("no uncommitted Git diff") =>
            {
                // Filesystem watchers can emit metadata, temporary-file, or duplicate events.
                // A diff review has nothing useful to do for an event with no source diff, but
                // the persistent watch worker must remain available for the next real save.
                continue;
            }
            Err(error) => return Err(error),
        };

        print_watch_ai_response(request.format, event_type, changed_path, &response)?;
    }

    Ok(json!({ "status": "closed" }))
}

async fn run_ai_mentor_once(
    client: &ApiClient,
    mode: &str,
    prompt: &str,
    workspace_path: Option<&str>,
    focused_path: Option<&str>,
    provider: &str,
    connection: Option<&AiConnectionInput>,
    git_diff: bool,
) -> Result<Value, CliError> {
    let workspace_context =
        mentor_workspace_context(client, workspace_path, focused_path, git_diff).await?;
    let prompt = mentor_prompt(prompt, git_diff);

    client
        .post(
            "/api/ai/mentor",
            json!({
                "mode": mode,
                "prompt": prompt,
                "workspace_context": workspace_context,
                "provider": provider,
                "connection": connection.map(connection_payload),
            }),
        )
        .await
}

fn mentor_prompt(prompt: &str, git_diff: bool) -> String {
    if !git_diff {
        return prompt.to_string();
    }
    format!(
        "[forge:git-diff-review]\n{prompt}\n\nReview only the added or modified lines in the supplied Git diff. Use unchanged lines only for local context; do not comment on code outside the diff."
    )
}

async fn mentor_workspace_context(
    client: &ApiClient,
    workspace_path: Option<&str>,
    focused_path: Option<&str>,
    git_diff: bool,
) -> Result<Option<String>, CliError> {
    let Some(root_path) = workspace_path else {
        return Ok(None);
    };
    if git_diff {
        let focused_path = focused_path.ok_or_else(|| {
            CliError::Usage("ai mentor --git-diff requires --focused <path>".to_string())
        })?;
        return git_diff_context(root_path, focused_path).map(Some);
    }

    let context = client
        .post(
            "/api/workspaces/context",
            json!({ "root_path": root_path, "focused_path": focused_path }),
        )
        .await?;
    Ok(context
        .get("context")
        .and_then(Value::as_str)
        .map(str::to_string))
}

fn git_diff_context(workspace_path: &str, focused_path: &str) -> Result<String, CliError> {
    let output = process::Command::new("git")
        .args([
            "-C",
            workspace_path,
            "diff",
            "--unified=3",
            "--",
            focused_path,
        ])
        .output()
        .map_err(|error| CliError::Editor(format!("failed to run git diff: {error}")))?;
    if !output.status.success() {
        return Err(CliError::Editor(format!(
            "git diff failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        )));
    }
    let diff = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if !diff.is_empty() {
        return Ok(diff);
    }

    let full_path = Path::new(workspace_path).join(focused_path);
    let tracked = process::Command::new("git")
        .args([
            "-C",
            workspace_path,
            "ls-files",
            "--error-unmatch",
            "--",
            focused_path,
        ])
        .output()
        .map_err(|error| CliError::Editor(format!("failed to inspect Git path: {error}")))?
        .status
        .success();
    if !tracked && full_path.is_file() {
        let output = process::Command::new("git")
            .args(["diff", "--no-index", "--unified=3", "/dev/null"])
            .arg(&full_path)
            .output()
            .map_err(|error| CliError::Editor(format!("failed to diff untracked file: {error}")))?;
        let diff = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if !diff.is_empty() {
            return Ok(diff);
        }
    }

    Err(CliError::Editor(format!(
        "no uncommitted Git diff for {focused_path}; save a changed or untracked file before requesting a diff review"
    )))
}

fn print_watch_ai_response(
    format: OutputFormat,
    event_type: &str,
    changed_path: &str,
    response: &Value,
) -> Result<(), CliError> {
    match format {
        OutputFormat::Json => {
            println!(
                "{}",
                serde_json::to_string(&json!({
                    "event": event_type,
                    "path": changed_path,
                    "response": response,
                }))?
            );
            Ok(())
        }
        OutputFormat::Human => {
            println!("\n{} {}", event_type, changed_path);
            print_human(
                &Command::AiMentor {
                    mode: String::new(),
                    prompt: String::new(),
                    workspace_path: None,
                    focused_path: None,
                    provider: String::new(),
                    connection: None,
                    watch: false,
                    git_diff: false,
                },
                response,
            )
        }
    }
}

fn print_response(
    format: OutputFormat,
    command: &Command,
    response: &Value,
) -> Result<(), CliError> {
    match format {
        OutputFormat::Json => {
            println!("{}", serde_json::to_string_pretty(response)?);
            Ok(())
        }
        OutputFormat::Human => print_human(command, response),
    }
}

fn print_human(command: &Command, response: &Value) -> Result<(), CliError> {
    match command {
        Command::Trace { .. } => Ok(()),
        Command::Health => {
            println!(
                "{}",
                response
                    .get("status")
                    .and_then(Value::as_str)
                    .unwrap_or("backend ready")
            );
            Ok(())
        }
        Command::WorkspaceOpen { .. } => {
            println!("opened {}", string_field(response, "root_path"));
            if let Some(languages) = response.get("detected_languages").and_then(Value::as_array) {
                println!("languages: {}", join_string_values(languages));
            }
            Ok(())
        }
        Command::WorkspaceFiles { .. } => {
            for entry in array_field(response, "entries") {
                println!(
                    "{}\t{}\t{}\t{}",
                    string_field(entry, "kind"),
                    string_field(entry, "language"),
                    entry
                        .get("size_bytes")
                        .and_then(Value::as_u64)
                        .map(|value| value.to_string())
                        .unwrap_or_else(|| "-".to_string()),
                    string_field(entry, "path")
                );
            }
            Ok(())
        }
        Command::WorkspaceRead { .. } => {
            print!("{}", string_field(response, "contents"));
            Ok(())
        }
        Command::WorkspaceContext { .. } => {
            println!("{}", string_field(response, "context"));
            if response
                .get("truncated")
                .and_then(Value::as_bool)
                .unwrap_or(false)
            {
                eprintln!("context was truncated");
            }
            Ok(())
        }
        Command::ContentList { .. } => {
            for item in response.as_array().into_iter().flatten() {
                println!(
                    "{}\t{}\t{}\t{}",
                    string_field(item, "id"),
                    string_field(item, "language"),
                    string_field(item, "difficulty"),
                    string_field(item, "title")
                );
            }
            Ok(())
        }
        Command::ContentGet { kind, .. } => print_content_detail(*kind, response),
        Command::ValidateExercise { .. }
        | Command::AcceptProject { .. }
        | Command::PlaygroundRun { .. } => {
            println!(
                "{}: {}",
                string_field(response, "status"),
                string_field(response, "command")
            );
            if let Some(exit_code) = response.get("exit_code").and_then(Value::as_i64) {
                println!("exit code: {exit_code}");
            }
            let stdout = string_field(response, "stdout");
            let stderr = string_field(response, "stderr");
            if !stdout.trim().is_empty() {
                println!("\nstdout:\n{stdout}");
            }
            if !stderr.trim().is_empty() {
                println!("\nstderr:\n{stderr}");
            }
            Ok(())
        }
        Command::PlaygroundCapabilities => {
            for item in response.as_array().into_iter().flatten() {
                let actions = item
                    .get("actions")
                    .and_then(Value::as_array)
                    .map(|values| {
                        values
                            .iter()
                            .map(|value| string_field(value, "id"))
                            .collect::<Vec<_>>()
                            .join(", ")
                    })
                    .unwrap_or_default();
                println!("{}: {actions}", string_field(item, "language"));
            }
            Ok(())
        }
        Command::AiMentor { .. } => {
            println!("{}", string_field(response, "summary"));
            for guidance in array_field(response, "guidance") {
                if let Some(text) = guidance.as_str() {
                    println!("- {text}");
                }
            }
            let lessons = array_field(response, "recommended_lessons");
            if !lessons.is_empty() {
                println!("recommended lessons: {}", join_string_values(lessons));
            }
            Ok(())
        }
        Command::AnalyticsReport => {
            if let Some(overview) = response.get("overview") {
                println!(
                    "completed lessons: {}",
                    number_field(overview, "completed_lessons")
                );
                println!(
                    "passed exercises: {}",
                    number_field(overview, "passed_exercises")
                );
                println!(
                    "completed project milestones: {}",
                    number_field(overview, "completed_project_milestones")
                );
                println!(
                    "completion rate: {:.1}%",
                    float_field(overview, "completion_rate") * 100.0
                );
            }
            for score in array_field(response, "mastery") {
                println!(
                    "mastery {}: {:.1}%",
                    string_field(score, "language"),
                    float_field(score, "score") * 100.0
                );
            }
            for recommendation in array_field(response, "recommendations") {
                println!(
                    "next: {} ({})",
                    string_field(recommendation, "title"),
                    string_field(recommendation, "reason")
                );
            }
            Ok(())
        }
        Command::EditorInsert { .. } => {
            println!(
                "{} {} {}",
                string_field(response, "adapter"),
                string_field(response, "action"),
                string_field(response, "status")
            );
            println!("target: {}", string_field(response, "target"));
            println!("{}", string_field(response, "payload"));
            if response
                .get("requires_explicit_apply")
                .and_then(Value::as_bool)
                .unwrap_or(false)
            {
                println!("apply with --apply after previewing the payload");
            }
            Ok(())
        }
        Command::Help => Ok(()),
    }
}

fn print_content_detail(kind: ContentKind, response: &Value) -> Result<(), CliError> {
    println!("{}", string_field(response, "title"));
    println!(
        "{} {}",
        string_field(response, "language"),
        string_field(response, "difficulty")
    );
    match kind {
        ContentKind::Lessons => {
            for section in array_field(response, "sections") {
                println!(
                    "\n## {}\n{}",
                    string_field(section, "heading"),
                    string_field(section, "body")
                );
            }
        }
        ContentKind::Exercises => {
            println!("\n{}", string_field(response, "prompt"));
            for hint in array_field(response, "hints") {
                if let Some(text) = hint.as_str() {
                    println!("- {text}");
                }
            }
        }
        ContentKind::Projects => {
            println!("\n{}", string_field(response, "overview"));
            for milestone in array_field(response, "milestones") {
                println!(
                    "{}. {}",
                    number_field(milestone, "position"),
                    string_field(milestone, "title")
                );
            }
        }
    }
    Ok(())
}

fn string_field<'a>(value: &'a Value, field: &str) -> &'a str {
    value.get(field).and_then(Value::as_str).unwrap_or("")
}

fn number_field(value: &Value, field: &str) -> u64 {
    value.get(field).and_then(Value::as_u64).unwrap_or(0)
}

fn float_field(value: &Value, field: &str) -> f64 {
    value.get(field).and_then(Value::as_f64).unwrap_or(0.0)
}

fn array_field<'a>(value: &'a Value, field: &str) -> &'a [Value] {
    value
        .get(field)
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[])
}

fn join_string_values(values: &[Value]) -> String {
    values
        .iter()
        .filter_map(Value::as_str)
        .collect::<Vec<_>>()
        .join(", ")
}

fn editor_adapter_name(adapter: EditorAdapter) -> &'static str {
    match adapter {
        EditorAdapter::Neovim => "neovim",
        EditorAdapter::Zed => "zed",
        EditorAdapter::VsCode => "vscode",
    }
}

fn editor_insert_kind_name(kind: EditorInsertKind) -> &'static str {
    match kind {
        EditorInsertKind::Hint => "hint",
        EditorInsertKind::Todo => "todo",
        EditorInsertKind::Explanation => "explanation",
        EditorInsertKind::Review => "review",
        EditorInsertKind::Lesson => "lesson",
        EditorInsertKind::Note => "note",
    }
}

fn editor_insert_target_name(target: EditorInsertTarget) -> &'static str {
    match target {
        EditorInsertTarget::Cursor => "cursor",
        EditorInsertTarget::Selection => "selection",
        EditorInsertTarget::Header => "header",
        EditorInsertTarget::Footer => "footer",
        EditorInsertTarget::Scratch => "scratch",
    }
}

fn comment_style_name(style: CommentStyle) -> &'static str {
    match style {
        CommentStyle::Auto => "auto",
        CommentStyle::C => "c",
        CommentStyle::Rust => "rust",
        CommentStyle::Shell => "shell",
        CommentStyle::Plain => "plain",
    }
}

fn help_text() -> &'static str {
    "usage:
  forge [--backend <url>] [--format human|json] <command>

commands:
  health
  workspace open <path>
  workspace files <root_path>
  workspace read <root_path> <path>
  workspace context <root_path> [--focused <path>]
  content lessons
  content lesson <id>
  content exercises
  content exercise <id>
  content projects
  content project <id>
  validate exercise <id> <workspace_path>
  accept project <id> <workspace_path> [--language <language>]
  playground capabilities
  playground run <workspace_path> <language> <action>
  ai mentor <tutor|reviewer|debugger|architect> [prompt] [--workspace <path>] [--focused <path>] [--watch] [--git-diff] [--provider <mock|ollama|lm_studio>] [--connection-name <name> --base-url <url> --model <model>]
  analytics report
  editor neovim insert --text <text> [--kind <hint|todo|explanation|review|lesson|note>] [--target <cursor|selection|header|footer|scratch>] [--comment-style <auto|c|rust|shell|plain>] [--server <addr>] [--apply]
  editor zed insert --text <text> [options]
  editor vscode insert --text <text> [options]
  trace [--no-replay-ready]

environment:
  FORGE_BACKEND_URL overrides the default backend URL.

default backend:
  http://127.0.0.1:4848"
}

fn default_ai_watch_prompt(mode: &str) -> &'static str {
    match mode {
        "reviewer" => {
            "React to the latest saved file. Review the changed code for correctness, clarity, and edge cases."
        }
        "debugger" => {
            "React to the latest saved file. Look for likely compiler, runtime, or test failures."
        }
        "architect" => {
            "React to the latest saved file. Comment on design boundaries and maintainability."
        }
        _ => "React to the latest saved file with concise, actionable guidance.",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(values: &[&str]) -> CliOptions {
        parse_args(values.iter().map(|value| value.to_string())).expect("args should parse")
    }

    #[test]
    fn parses_global_options_before_command() {
        let options = parse(&[
            "--backend",
            "http://localhost:9000",
            "--format",
            "json",
            "content",
            "lessons",
        ]);

        assert_eq!(options.backend, "http://localhost:9000");
        assert_eq!(options.format, OutputFormat::Json);
        assert_eq!(
            options.command,
            Command::ContentList {
                kind: ContentKind::Lessons
            }
        );
    }

    #[test]
    fn parses_validation_command() {
        let options = parse(&["validate", "exercise", "rust-sum-even", "/tmp/work"]);

        assert_eq!(
            options.command,
            Command::ValidateExercise {
                id: "rust-sum-even".to_string(),
                workspace_path: "/tmp/work".to_string()
            }
        );
    }

    #[test]
    fn parses_ai_connection() {
        let options = parse(&[
            "ai",
            "mentor",
            "debugger",
            "borrow error",
            "--provider",
            "ollama",
            "--connection-name",
            "local",
            "--base-url",
            "http://127.0.0.1:11434",
            "--model",
            "llama3.1",
        ]);

        let Command::AiMentor {
            provider,
            connection,
            ..
        } = options.command
        else {
            panic!("expected ai mentor command");
        };
        assert_eq!(provider, "ollama");
        assert_eq!(
            connection.expect("connection").model,
            Some("llama3.1".to_string())
        );
    }

    #[test]
    fn parses_ai_watch_without_explicit_prompt() {
        let options = parse(&[
            "ai",
            "mentor",
            "reviewer",
            "--workspace",
            "/tmp/work",
            "--watch",
        ]);

        let Command::AiMentor {
            mode,
            prompt,
            workspace_path,
            watch,
            ..
        } = options.command
        else {
            panic!("expected ai mentor command");
        };
        assert_eq!(mode, "reviewer");
        assert!(prompt.contains("latest saved file"));
        assert_eq!(workspace_path, Some("/tmp/work".to_string()));
        assert!(watch);
    }

    #[test]
    fn parses_ai_git_diff_context() {
        let options = parse(&[
            "ai",
            "mentor",
            "reviewer",
            "--workspace",
            "/tmp/work",
            "--focused",
            "src/main.rs",
            "--git-diff",
        ]);

        let Command::AiMentor { git_diff, .. } = options.command else {
            panic!("expected ai mentor command");
        };
        assert!(git_diff);
    }

    #[test]
    fn parses_neovim_insert_command() {
        let options = parse(&[
            "editor",
            "neovim",
            "insert",
            "--kind",
            "todo",
            "--target",
            "cursor",
            "--comment-style",
            "rust",
            "--text",
            "check the lifetime boundary",
            "--server",
            "/tmp/nvim.sock",
            "--apply",
        ]);

        assert_eq!(
            options.command,
            Command::EditorInsert {
                adapter: EditorAdapter::Neovim,
                request: EditorInsertRequest {
                    kind: EditorInsertKind::Todo,
                    target: EditorInsertTarget::Cursor,
                    comment_style: CommentStyle::Rust,
                    text: "check the lifetime boundary".to_string(),
                    server: Some("/tmp/nvim.sock".to_string()),
                    apply: true,
                }
            }
        );
    }

    #[test]
    fn builds_editor_insert_preview_plan() {
        let request = EditorInsertRequest {
            kind: EditorInsertKind::Hint,
            target: EditorInsertTarget::Selection,
            comment_style: CommentStyle::C,
            text: "prefer the bounds-checked branch".to_string(),
            server: None,
            apply: false,
        };

        let plan = editor_insert_plan(EditorAdapter::Neovim, &request);

        assert_eq!(string_field(&plan, "adapter"), "neovim");
        assert_eq!(string_field(&plan, "status"), "preview");
        assert_eq!(string_field(&plan, "target"), "selection");
        assert_eq!(
            string_field(&plan, "payload"),
            "// Forge hint: prefer the bounds-checked branch"
        );
    }

    #[test]
    fn parses_zed_insert_as_queued_adapter() {
        let options = parse(&["editor", "zed", "insert", "--text", "follow up"]);

        let Command::EditorInsert { adapter, request } = options.command else {
            panic!("expected editor insert command");
        };
        assert_eq!(adapter, EditorAdapter::Zed);
        assert_eq!(request.text, "follow up");
        assert!(!request.apply);
    }

    #[test]
    fn escapes_neovim_lua_expression_for_vimscript() {
        let expression = neovim_insert_expression("/tmp/forge-payload.txt");

        assert!(expression.contains("(function() local file"));
        assert!(expression.contains("file:read(''*a'')"));
        assert!(expression.contains("return ''ok''"));
        assert!(expression.contains("'/tmp/forge-payload.txt'"));
    }
}
