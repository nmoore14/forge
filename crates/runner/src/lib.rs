//! Compiler, test, and command runner boundary.

use forge_core::events::{Language, RunStatus};
use std::{
    fmt, io,
    path::Path,
    process::{Command, ExitStatus},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunRequest {
    pub workspace_path: String,
    pub language: Language,
    pub command: RunnerCommand,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunnerCommand {
    Compile,
    Run,
    Test,
    Format,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Toolchain {
    pub language: Language,
    pub preferred_tools: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedCommand {
    pub program: String,
    pub args: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunOutput {
    pub status: RunStatus,
    pub stdout: String,
    pub stderr: String,
}

#[derive(Debug)]
pub enum RunnerError {
    UnsupportedLanguage(Language),
    UnsupportedCommand {
        language: Language,
        command: RunnerCommand,
    },
    Io(io::Error),
}

impl fmt::Display for RunnerError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RunnerError::UnsupportedLanguage(language) => {
                write!(formatter, "unsupported language: {language:?}")
            }
            RunnerError::UnsupportedCommand { language, command } => {
                write!(
                    formatter,
                    "unsupported command {command:?} for {language:?}"
                )
            }
            RunnerError::Io(error) => write!(formatter, "{error}"),
        }
    }
}

impl std::error::Error for RunnerError {}

impl From<io::Error> for RunnerError {
    fn from(error: io::Error) -> Self {
        RunnerError::Io(error)
    }
}

pub fn default_toolchains() -> Vec<Toolchain> {
    vec![
        Toolchain {
            language: Language::C,
            preferred_tools: vec!["clang".into(), "gcc".into(), "make".into()],
        },
        Toolchain {
            language: Language::Rust,
            preferred_tools: vec!["cargo".into(), "rustc".into()],
        },
    ]
}

pub trait CommandRunner {
    fn run(&self, request: &RunRequest) -> Result<RunOutput, RunnerError>;
}

pub struct ProcessCommandRunner;

impl CommandRunner for ProcessCommandRunner {
    fn run(&self, request: &RunRequest) -> Result<RunOutput, RunnerError> {
        let planned = plan_command(request)?;
        let output = Command::new(&planned.program)
            .args(&planned.args)
            .current_dir(Path::new(&request.workspace_path))
            .output()?;

        Ok(RunOutput {
            status: status_from_exit(output.status),
            stdout: String::from_utf8_lossy(&output.stdout).to_string(),
            stderr: String::from_utf8_lossy(&output.stderr).to_string(),
        })
    }
}

pub fn plan_command(request: &RunRequest) -> Result<PlannedCommand, RunnerError> {
    match (&request.language, &request.command) {
        (Language::Rust, RunnerCommand::Compile) => Ok(command("cargo", ["check"])),
        (Language::Rust, RunnerCommand::Run) => Ok(command("cargo", ["run"])),
        (Language::Rust, RunnerCommand::Test) => Ok(command("cargo", ["test"])),
        (Language::Rust, RunnerCommand::Format) => Ok(command("cargo", ["fmt"])),
        (Language::C, RunnerCommand::Compile) => Ok(command("make", ["build"])),
        (Language::C, RunnerCommand::Run) => Ok(command("make", ["run"])),
        (Language::C, RunnerCommand::Test) => Ok(command("make", ["test"])),
        (Language::C, RunnerCommand::Format) => Ok(command("clang-format", ["-i"])),
        (Language::Unknown, _) => Err(RunnerError::UnsupportedLanguage(Language::Unknown)),
    }
}

fn command<const N: usize>(program: &str, args: [&str; N]) -> PlannedCommand {
    PlannedCommand {
        program: program.into(),
        args: args.into_iter().map(String::from).collect(),
    }
}

fn status_from_exit(status: ExitStatus) -> RunStatus {
    if status.success() {
        RunStatus::Passed
    } else {
        RunStatus::Failed {
            exit_code: status.code(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn includes_c_and_rust_toolchains() {
        let toolchains = default_toolchains();
        assert_eq!(toolchains.len(), 2);
    }

    #[test]
    fn plans_rust_test_command() {
        let request = RunRequest {
            workspace_path: "/tmp/project".into(),
            language: Language::Rust,
            command: RunnerCommand::Test,
        };

        let planned = plan_command(&request).expect("rust test should be supported");

        assert_eq!(planned.program, "cargo");
        assert_eq!(planned.args, vec!["test"]);
    }

    #[test]
    fn rejects_unknown_language() {
        let request = RunRequest {
            workspace_path: "/tmp/project".into(),
            language: Language::Unknown,
            command: RunnerCommand::Test,
        };

        assert!(matches!(
            plan_command(&request),
            Err(RunnerError::UnsupportedLanguage(Language::Unknown))
        ));
    }
}
