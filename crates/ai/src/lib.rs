//! AI mentor provider abstraction and local-safe mentor workflows.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{error::Error, fmt, time::Duration};

const LOCAL_PROVIDER_TIMEOUT: Duration = Duration::from_secs(45);
const MAX_PROVIDER_ERROR_BODY_CHARS: usize = 600;
const GIT_DIFF_REVIEW_TAG: &str = "[forge:git-diff-review]";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AiRequest {
    pub mode: AiMentorMode,
    pub prompt: String,
    pub workspace_context: Option<String>,
    pub provider: AiProviderKind,
    pub connection: Option<AiProviderConnection>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AiResponse {
    pub provider: AiProviderKind,
    pub mode: AiMentorMode,
    pub summary: String,
    pub guidance: Vec<String>,
    pub recommended_lessons: Vec<String>,
    pub connection_name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AiProviderConnection {
    pub name: String,
    pub provider: AiProviderKind,
    pub base_url: String,
    pub model: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AiProviderKind {
    OpenAI,
    Anthropic,
    OpenRouter,
    Ollama,
    LmStudio,
    Mock,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AiMentorMode {
    Tutor,
    Reviewer,
    Debugger,
    Architect,
}

#[async_trait]
pub trait AiProvider {
    fn kind(&self) -> AiProviderKind;
    async fn respond(&self, request: &AiRequest) -> Result<AiResponse, AiProviderError>;
}

pub struct MentorService<P> {
    provider: P,
}

impl<P: AiProvider> MentorService<P> {
    pub fn new(provider: P) -> Self {
        Self { provider }
    }

    pub async fn respond(&self, request: &AiRequest) -> Result<AiResponse, AiProviderError> {
        self.provider.respond(request).await
    }
}

pub struct MockMentorProvider;

#[async_trait]
impl AiProvider for MockMentorProvider {
    fn kind(&self) -> AiProviderKind {
        AiProviderKind::Mock
    }

    async fn respond(&self, request: &AiRequest) -> Result<AiResponse, AiProviderError> {
        let summary = match request.mode {
            AiMentorMode::Tutor => "Focus on the concept before changing code.",
            AiMentorMode::Reviewer => "Review the change in terms of correctness and clarity.",
            AiMentorMode::Debugger => "Start from the first concrete compiler or test failure.",
            AiMentorMode::Architect => "Separate the design choice from the implementation detail.",
        }
        .to_string();

        let mut guidance = guidance_for_mode(&request.mode, &request.prompt);
        if request.mode == AiMentorMode::Reviewer && request.prompt.contains(GIT_DIFF_REVIEW_TAG) {
            guidance.insert(
                0,
                "INLINE: L1 | Inspect the added code's ownership and error paths before relying on it."
                    .to_string(),
            );
        }
        if request
            .workspace_context
            .as_deref()
            .is_some_and(|context| !context.trim().is_empty())
        {
            guidance.push(
                "Workspace code context is attached; anchor the answer to the included files."
                    .to_string(),
            );
        }

        Ok(AiResponse {
            provider: self.kind(),
            mode: request.mode.clone(),
            summary,
            guidance,
            recommended_lessons: recommend_lessons(&request.prompt),
            connection_name: request
                .connection
                .as_ref()
                .map(|connection| connection.name.clone()),
        })
    }
}

pub struct ConfiguredLocalMentorProvider {
    kind: AiProviderKind,
    client: reqwest::Client,
}

impl ConfiguredLocalMentorProvider {
    pub fn new(kind: AiProviderKind) -> Self {
        Self {
            kind,
            client: reqwest::Client::builder()
                .timeout(LOCAL_PROVIDER_TIMEOUT)
                .build()
                .expect("local AI provider HTTP client should build"),
        }
    }
}

#[async_trait]
impl AiProvider for ConfiguredLocalMentorProvider {
    fn kind(&self) -> AiProviderKind {
        self.kind
    }

    async fn respond(&self, request: &AiRequest) -> Result<AiResponse, AiProviderError> {
        let connection = request
            .connection
            .as_ref()
            .ok_or(AiProviderError::MissingConnection)?;
        let model = connection
            .model
            .as_deref()
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| default_model_for(self.kind));
        let prompt = mentor_prompt(request);

        let content = match self.kind {
            AiProviderKind::Ollama => self.ask_ollama(connection, model, &prompt).await?,
            AiProviderKind::LmStudio => {
                self.ask_openai_compatible(connection, model, &prompt)
                    .await?
            }
            AiProviderKind::OpenAI
            | AiProviderKind::Anthropic
            | AiProviderKind::OpenRouter
            | AiProviderKind::Mock => {
                return Err(AiProviderError::UnsupportedProvider(self.kind));
            }
        };
        let normalized =
            normalize_model_response(self.kind, request, Some(connection.name.clone()), &content);

        Ok(normalized)
    }
}

impl ConfiguredLocalMentorProvider {
    async fn ask_ollama(
        &self,
        connection: &AiProviderConnection,
        model: &str,
        prompt: &str,
    ) -> Result<String, AiProviderError> {
        let endpoint = format!("{}/api/chat", connection.base_url.trim_end_matches('/'));
        let response = self
            .client
            .post(endpoint)
            .json(&json!({
                "model": model,
                "stream": false,
                "messages": [
                    {
                        "role": "system",
                        "content": mentor_system_prompt()
                    },
                    {
                        "role": "user",
                        "content": prompt
                    }
                ]
            }))
            .send()
            .await
            .map_err(AiProviderError::Request)?;

        let status = response.status();
        let body = response.text().await.map_err(AiProviderError::Request)?;
        if !status.is_success() {
            return Err(AiProviderError::ProviderStatus {
                status: status.as_u16(),
                body,
            });
        }

        let value: Value = serde_json::from_str(&body).map_err(AiProviderError::Json)?;
        value
            .pointer("/message/content")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string)
            .ok_or(AiProviderError::MissingContent)
    }

    async fn ask_openai_compatible(
        &self,
        connection: &AiProviderConnection,
        model: &str,
        prompt: &str,
    ) -> Result<String, AiProviderError> {
        let endpoint = format!(
            "{}/v1/chat/completions",
            connection.base_url.trim_end_matches('/')
        );
        let response = self
            .client
            .post(endpoint)
            .json(&json!({
                "model": model,
                "temperature": 0.2,
                "messages": [
                    {
                        "role": "system",
                        "content": mentor_system_prompt()
                    },
                    {
                        "role": "user",
                        "content": prompt
                    }
                ]
            }))
            .send()
            .await
            .map_err(AiProviderError::Request)?;

        let status = response.status();
        let body = response.text().await.map_err(AiProviderError::Request)?;
        if !status.is_success() {
            return Err(AiProviderError::ProviderStatus {
                status: status.as_u16(),
                body,
            });
        }

        let value: Value = serde_json::from_str(&body).map_err(AiProviderError::Json)?;
        value
            .pointer("/choices/0/message/content")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string)
            .ok_or(AiProviderError::MissingContent)
    }
}

#[derive(Debug)]
pub enum AiProviderError {
    Json(serde_json::Error),
    MissingConnection,
    MissingContent,
    ProviderStatus { status: u16, body: String },
    Request(reqwest::Error),
    UnsupportedProvider(AiProviderKind),
}

impl fmt::Display for AiProviderError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AiProviderError::Json(error) => {
                write!(formatter, "AI provider returned invalid JSON: {error}")
            }
            AiProviderError::MissingConnection => {
                write!(formatter, "AI provider connection is required")
            }
            AiProviderError::MissingContent => write!(
                formatter,
                "AI provider response did not include message content"
            ),
            AiProviderError::ProviderStatus { status, body } => {
                let detail = truncate_provider_error_body(body.trim());
                if detail.is_empty() {
                    write!(formatter, "AI provider request failed with HTTP {status}")
                } else {
                    write!(
                        formatter,
                        "AI provider request failed with HTTP {status}: {detail}"
                    )
                }
            }
            AiProviderError::Request(error) => {
                if error.is_timeout() {
                    write!(
                        formatter,
                        "AI provider request timed out after {} seconds",
                        LOCAL_PROVIDER_TIMEOUT.as_secs()
                    )
                } else if error.is_connect() {
                    write!(
                        formatter,
                        "AI provider is unreachable; check that the local model server is running and the base URL is correct"
                    )
                } else {
                    write!(formatter, "AI provider request failed: {error}")
                }
            }
            AiProviderError::UnsupportedProvider(provider) => {
                write!(
                    formatter,
                    "AI provider {provider:?} is not supported by this client"
                )
            }
        }
    }
}

impl Error for AiProviderError {}

fn mentor_system_prompt() -> &'static str {
    "You are Forge's AI mentor for systems programming. Be concise, practical, and focused on helping the learner take the next step. Return one short summary line, then 2-5 short actionable bullets. Do not include markdown headings."
}

fn mentor_prompt(request: &AiRequest) -> String {
    let mode_instruction = match request.mode {
        AiMentorMode::Tutor => {
            "Teach from the submitted code. Explain the concept, then point to the smallest relevant code detail."
        }
        AiMentorMode::Reviewer => {
            "Review the submitted code for correctness, edge cases, maintainability, and systems-programming risks."
        }
        AiMentorMode::Debugger => {
            "Use the submitted code and error text to identify the most likely failure path and the next diagnostic step."
        }
        AiMentorMode::Architect => {
            "Use the submitted code to reason about boundaries, module ownership, data flow, and simpler interfaces."
        }
    };
    let mut prompt = format!(
        "Mode: {:?}\nMode instruction: {mode_instruction}\nQuestion or compiler output:\n{}",
        request.mode, request.prompt
    );
    if let Some(context) = request
        .workspace_context
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        prompt.push_str("\n\nWorkspace context:\n");
        prompt.push_str(context);
    }
    if request.mode == AiMentorMode::Reviewer && request.prompt.contains(GIT_DIFF_REVIEW_TAG) {
        prompt.push_str(
            "\n\nRespond with one short summary line followed by 2-5 actionable guidance bullets. The first bullet must begin exactly with `INLINE: L<new-file-line-number> | ` and be the single most relevant comment for an added or modified line in the diff. Use the new-file line number from the diff hunk. The remaining bullets may cover other findings.",
        );
    } else {
        prompt.push_str(
            "\n\nRespond with one short summary line followed by 2-5 actionable guidance bullets.",
        );
    }
    prompt
}

fn normalize_model_response(
    provider: AiProviderKind,
    request: &AiRequest,
    connection_name: Option<String>,
    content: &str,
) -> AiResponse {
    let lines = content
        .lines()
        .map(clean_response_line)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>();

    let summary = lines
        .first()
        .cloned()
        .unwrap_or_else(|| "Model response received.".to_string());
    let mut guidance = lines.into_iter().skip(1).collect::<Vec<_>>();
    if guidance.is_empty() {
        guidance = split_guidance_sentences(content);
    }
    if guidance.is_empty() {
        guidance = guidance_for_mode(&request.mode, &request.prompt);
    }

    AiResponse {
        provider,
        mode: request.mode.clone(),
        summary,
        guidance,
        recommended_lessons: recommend_lessons(&request.prompt),
        connection_name,
    }
}

fn clean_response_line(line: &str) -> String {
    line.trim()
        .trim_start_matches(['-', '*', '•'])
        .trim_start_matches(|character: char| {
            character.is_ascii_digit() || character == '.' || character == ')'
        })
        .trim()
        .to_string()
}

fn split_guidance_sentences(content: &str) -> Vec<String> {
    content
        .split(['.', '!', '?'])
        .map(str::trim)
        .filter(|sentence| sentence.len() > 24)
        .skip(1)
        .take(4)
        .map(|sentence| format!("{sentence}."))
        .collect()
}

fn default_model_for(provider: AiProviderKind) -> &'static str {
    match provider {
        AiProviderKind::Ollama => "llama3.1",
        AiProviderKind::LmStudio => "local-model",
        AiProviderKind::OpenAI
        | AiProviderKind::Anthropic
        | AiProviderKind::OpenRouter
        | AiProviderKind::Mock => "local-model",
    }
}

pub fn supported_provider_kinds() -> Vec<AiProviderKind> {
    vec![
        AiProviderKind::OpenAI,
        AiProviderKind::Anthropic,
        AiProviderKind::OpenRouter,
        AiProviderKind::Ollama,
        AiProviderKind::LmStudio,
        AiProviderKind::Mock,
    ]
}

fn guidance_for_mode(mode: &AiMentorMode, prompt: &str) -> Vec<String> {
    let lowered = prompt.to_lowercase();
    let mut guidance = match mode {
        AiMentorMode::Tutor => vec![
            "Restate the problem in one sentence.".to_string(),
            "Identify the smallest concept involved before editing.".to_string(),
        ],
        AiMentorMode::Reviewer => vec![
            "Check edge cases before style concerns.".to_string(),
            "Look for ownership, lifetime, pointer, or allocation assumptions.".to_string(),
        ],
        AiMentorMode::Debugger => vec![
            "Read the first error completely before following later errors.".to_string(),
            "Map the error location back to the value or type being moved, borrowed, or mutated."
                .to_string(),
        ],
        AiMentorMode::Architect => vec![
            "Name the boundary that owns the decision.".to_string(),
            "Prefer a small interface that can be tested without the UI.".to_string(),
        ],
    };

    if lowered.contains("borrow") || lowered.contains("ownership") {
        guidance.push(
            "For Rust, ask whether this code needs ownership or only temporary access.".to_string(),
        );
    }
    if lowered.contains("pointer") || lowered.contains("segmentation") || lowered.contains("null") {
        guidance.push("For C, check pointer validity before checking the algorithm.".to_string());
    }

    guidance
}

fn recommend_lessons(prompt: &str) -> Vec<String> {
    let lowered = prompt.to_lowercase();
    let mut lessons = Vec::new();

    if lowered.contains("lifetime")
        || lowered.contains("borrowed value does not live long enough")
        || lowered.contains("borrow checker")
    {
        lessons.push("rust-lifetimes-in-practice".to_string());
    }
    if lowered.contains("trait")
        || lowered.contains("impl")
        || lowered.contains("dyn")
        || lowered.contains("boundary")
    {
        lessons.push("rust-traits-for-boundaries".to_string());
    }
    if lowered.contains("borrow") || lowered.contains("ownership") || lowered.contains("move") {
        lessons.push("rust-basics-ownership".to_string());
    }
    if lowered.contains("result")
        || lowered.contains("parse")
        || lowered.contains("error")
        || lowered.contains("err(")
    {
        lessons.push("rust-error-handling-results".to_string());
    }
    if lowered.contains("malloc")
        || lowered.contains("free")
        || lowered.contains("leak")
        || lowered.contains("allocation")
    {
        lessons.push("c-dynamic-allocation-cleanup".to_string());
    }
    if lowered.contains("struct")
        || lowered.contains("invariant")
        || lowered.contains("capacity")
        || lowered.contains("length")
    {
        lessons.push("c-structs-and-invariants".to_string());
    }
    if lowered.contains("pointer")
        || lowered.contains("memory")
        || lowered.contains("segmentation")
        || lowered.contains("null")
    {
        lessons.push("c-pointers-and-bounds".to_string());
    }

    lessons.dedup();
    lessons
}

fn truncate_provider_error_body(body: &str) -> String {
    let mut value = body.chars().take(MAX_PROVIDER_ERROR_BODY_CHARS).collect::<String>();
    if body.chars().count() > MAX_PROVIDER_ERROR_BODY_CHARS {
        value.push_str("...");
    }
    value
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn includes_cloud_local_and_mock_providers() {
        assert_eq!(supported_provider_kinds().len(), 6);
    }

    #[tokio::test]
    async fn mock_provider_recommends_ownership_lesson() {
        let service = MentorService::new(MockMentorProvider);
        let response = service
            .respond(&AiRequest {
                mode: AiMentorMode::Debugger,
                prompt: "borrow of moved value".into(),
                workspace_context: None,
                provider: AiProviderKind::Mock,
                connection: None,
            })
            .await
            .expect("mock mentor should respond");

        assert!(response
            .recommended_lessons
            .contains(&"rust-basics-ownership".to_string()));
    }

    #[test]
    fn model_response_is_normalized_for_existing_ui() {
        let response = normalize_model_response(
            AiProviderKind::Ollama,
            &AiRequest {
                mode: AiMentorMode::Tutor,
                prompt: "explain ownership".into(),
                workspace_context: None,
                provider: AiProviderKind::Ollama,
                connection: None,
            },
            Some("Workshop Ollama".into()),
            "Ownership means one value controls cleanup.\n- Borrow when you only need temporary access.\n- Move when the callee should own the value.",
        );

        assert_eq!(response.provider, AiProviderKind::Ollama);
        assert_eq!(response.connection_name, Some("Workshop Ollama".into()));
        assert_eq!(
            response.summary,
            "Ownership means one value controls cleanup."
        );
        assert_eq!(response.guidance.len(), 2);
    }

    #[test]
    fn numbered_model_response_is_cleaned() {
        let response = normalize_model_response(
            AiProviderKind::LmStudio,
            &AiRequest {
                mode: AiMentorMode::Reviewer,
                prompt: "review trait boundary".into(),
                workspace_context: None,
                provider: AiProviderKind::LmStudio,
                connection: None,
            },
            None,
            "Keep the trait small.\n1) Move filesystem work behind the trait.\n2. Test with an in-memory implementation.",
        );

        assert_eq!(response.guidance[0], "Move filesystem work behind the trait.");
        assert_eq!(
            response.guidance[1],
            "Test with an in-memory implementation."
        );
    }

    #[test]
    fn recommendations_include_expanded_curriculum() {
        let lessons = recommend_lessons("malloc leak in struct capacity invariant");

        assert!(lessons.contains(&"c-dynamic-allocation-cleanup".to_string()));
        assert!(lessons.contains(&"c-structs-and-invariants".to_string()));
    }

    #[tokio::test]
    async fn local_provider_requires_connection() {
        let service =
            MentorService::new(ConfiguredLocalMentorProvider::new(AiProviderKind::Ollama));
        let error = service
            .respond(&AiRequest {
                mode: AiMentorMode::Tutor,
                prompt: "explain ownership".into(),
                workspace_context: None,
                provider: AiProviderKind::Ollama,
                connection: None,
            })
            .await
            .expect_err("local providers need connection details");

        assert!(matches!(error, AiProviderError::MissingConnection));
    }
}
