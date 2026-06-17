//! Content loading, indexing, and schema boundary.

use std::{
    collections::BTreeMap,
    fmt, fs, io,
    path::{Path, PathBuf},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LessonMetadata {
    pub id: String,
    pub title: String,
    pub language: ContentLanguage,
    pub difficulty: Difficulty,
    pub tags: Vec<String>,
    pub source_path: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExerciseMetadata {
    pub id: String,
    pub title: String,
    pub language: ContentLanguage,
    pub difficulty: Difficulty,
    pub tags: Vec<String>,
    pub source_path: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectMetadata {
    pub id: String,
    pub title: String,
    pub language: ProjectLanguage,
    pub difficulty: Difficulty,
    pub tags: Vec<String>,
    pub source_path: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lesson {
    pub metadata: LessonMetadata,
    pub sections: Vec<LessonSection>,
    pub quiz_questions: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Exercise {
    pub metadata: ExerciseMetadata,
    pub prompt: String,
    pub starter_files: Vec<StarterFile>,
    pub tests: Vec<CodeBlock>,
    pub hints: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuidedProject {
    pub metadata: ProjectMetadata,
    pub overview: String,
    pub milestones: Vec<ProjectMilestone>,
    pub acceptance_tests: Vec<String>,
    pub stretch_goals: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectMilestone {
    pub id: String,
    pub title: String,
    pub position: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LessonSection {
    pub heading: String,
    pub body: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StarterFile {
    pub path: String,
    pub language: String,
    pub contents: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeBlock {
    pub language: String,
    pub contents: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContentLanguage {
    C,
    Rust,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectLanguage {
    C,
    Rust,
    Mixed,
}

impl ProjectLanguage {
    pub fn as_str(self) -> &'static str {
        match self {
            ProjectLanguage::C => "c",
            ProjectLanguage::Rust => "rust",
            ProjectLanguage::Mixed => "mixed",
        }
    }
}

impl ContentLanguage {
    pub fn as_str(self) -> &'static str {
        match self {
            ContentLanguage::C => "c",
            ContentLanguage::Rust => "rust",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Difficulty {
    Beginner,
    Intermediate,
    Advanced,
}

impl Difficulty {
    pub fn as_str(self) -> &'static str {
        match self {
            Difficulty::Beginner => "beginner",
            Difficulty::Intermediate => "intermediate",
            Difficulty::Advanced => "advanced",
        }
    }
}

#[derive(Debug)]
pub enum ContentError {
    Io { path: PathBuf, source: io::Error },
    MissingFrontmatter(PathBuf),
    InvalidFrontmatter(String),
    MissingField(&'static str),
    InvalidLanguage(String),
    InvalidDifficulty(String),
    MissingRequiredSection { lesson_id: String, section: String },
}

impl fmt::Display for ContentError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ContentError::Io { path, source } => {
                write!(formatter, "failed to read {}: {source}", path.display())
            }
            ContentError::MissingFrontmatter(path) => {
                write!(formatter, "missing frontmatter in {}", path.display())
            }
            ContentError::InvalidFrontmatter(message) => write!(formatter, "{message}"),
            ContentError::MissingField(field) => {
                write!(formatter, "missing content field: {field}")
            }
            ContentError::InvalidLanguage(language) => {
                write!(formatter, "invalid content language: {language}")
            }
            ContentError::InvalidDifficulty(difficulty) => {
                write!(formatter, "invalid content difficulty: {difficulty}")
            }
            ContentError::MissingRequiredSection { lesson_id, section } => {
                write!(formatter, "lesson {lesson_id} is missing section {section}")
            }
        }
    }
}

impl std::error::Error for ContentError {}

pub struct LessonLoader;

impl LessonLoader {
    pub fn load_file(path: impl AsRef<Path>) -> Result<Lesson, ContentError> {
        let path = path.as_ref();
        let source = fs::read_to_string(path).map_err(|source| ContentError::Io {
            path: path.to_path_buf(),
            source,
        })?;
        Self::load_str(&source, path)
    }

    pub fn load_directory(path: impl AsRef<Path>) -> Result<Vec<Lesson>, ContentError> {
        let path = path.as_ref();
        let mut lessons = Vec::new();

        let entries = fs::read_dir(path).map_err(|source| ContentError::Io {
            path: path.to_path_buf(),
            source,
        })?;

        for entry in entries {
            let entry = entry.map_err(|source| ContentError::Io {
                path: path.to_path_buf(),
                source,
            })?;
            let entry_path = entry.path();
            if entry_path
                .extension()
                .and_then(|extension| extension.to_str())
                != Some("md")
            {
                continue;
            }

            lessons.push(Self::load_file(entry_path)?);
        }

        lessons.sort_by(|left, right| left.metadata.title.cmp(&right.metadata.title));
        Ok(lessons)
    }

    pub fn load_str(source: &str, path: impl AsRef<Path>) -> Result<Lesson, ContentError> {
        let path = path.as_ref();
        let (frontmatter, markdown) = split_frontmatter(source, path)?;
        let fields = parse_frontmatter(frontmatter)?;

        let id = field(&fields, "id")?.to_string();
        let title = field(&fields, "title")?.to_string();
        let language = parse_language(field(&fields, "language")?)?;
        let difficulty = parse_difficulty(field(&fields, "difficulty")?)?;
        let tags = fields.get("tags").cloned().unwrap_or_default();
        let sections = parse_sections(markdown);
        let quiz_questions = extract_quiz_questions(&sections);

        for section in required_lesson_sections() {
            if !sections
                .iter()
                .any(|candidate| candidate.heading == section)
            {
                return Err(ContentError::MissingRequiredSection {
                    lesson_id: id,
                    section: section.to_string(),
                });
            }
        }

        Ok(Lesson {
            metadata: LessonMetadata {
                id,
                title,
                language,
                difficulty,
                tags,
                source_path: path.display().to_string(),
            },
            sections,
            quiz_questions,
        })
    }
}

pub struct ExerciseLoader;

impl ExerciseLoader {
    pub fn load_file(path: impl AsRef<Path>) -> Result<Exercise, ContentError> {
        let path = path.as_ref();
        let source = fs::read_to_string(path).map_err(|source| ContentError::Io {
            path: path.to_path_buf(),
            source,
        })?;
        Self::load_str(&source, path)
    }

    pub fn load_directory(path: impl AsRef<Path>) -> Result<Vec<Exercise>, ContentError> {
        let path = path.as_ref();
        let mut exercises = Vec::new();
        let entries = fs::read_dir(path).map_err(|source| ContentError::Io {
            path: path.to_path_buf(),
            source,
        })?;

        for entry in entries {
            let entry = entry.map_err(|source| ContentError::Io {
                path: path.to_path_buf(),
                source,
            })?;
            let entry_path = entry.path();
            if entry_path
                .extension()
                .and_then(|extension| extension.to_str())
                != Some("md")
            {
                continue;
            }

            exercises.push(Self::load_file(entry_path)?);
        }

        exercises.sort_by(|left, right| left.metadata.title.cmp(&right.metadata.title));
        Ok(exercises)
    }

    pub fn load_str(source: &str, path: impl AsRef<Path>) -> Result<Exercise, ContentError> {
        let path = path.as_ref();
        let (frontmatter, markdown) = split_frontmatter(source, path)?;
        let fields = parse_frontmatter(frontmatter)?;

        let id = field(&fields, "id")?.to_string();
        let title = field(&fields, "title")?.to_string();
        let language = parse_language(field(&fields, "language")?)?;
        let difficulty = parse_difficulty(field(&fields, "difficulty")?)?;
        let tags = fields.get("tags").cloned().unwrap_or_default();
        let sections = parse_sections(markdown);

        for section in required_exercise_sections() {
            if !sections
                .iter()
                .any(|candidate| candidate.heading == section)
            {
                return Err(ContentError::MissingRequiredSection {
                    lesson_id: id,
                    section: section.to_string(),
                });
            }
        }

        let prompt = section_body(&sections, "Prompt").unwrap_or_default();
        let starter_body = section_body(&sections, "Starter Files").unwrap_or_default();
        let tests_body = section_body(&sections, "Tests").unwrap_or_default();
        let hints_body = section_body(&sections, "Hints").unwrap_or_default();

        Ok(Exercise {
            metadata: ExerciseMetadata {
                id,
                title,
                language,
                difficulty,
                tags,
                source_path: path.display().to_string(),
            },
            prompt,
            starter_files: parse_starter_files(&starter_body),
            tests: parse_code_blocks(&tests_body),
            hints: extract_numbered_items(&hints_body),
        })
    }
}

pub struct ProjectLoader;

impl ProjectLoader {
    pub fn load_file(path: impl AsRef<Path>) -> Result<GuidedProject, ContentError> {
        let path = path.as_ref();
        let source = fs::read_to_string(path).map_err(|source| ContentError::Io {
            path: path.to_path_buf(),
            source,
        })?;
        Self::load_str(&source, path)
    }

    pub fn load_directory(path: impl AsRef<Path>) -> Result<Vec<GuidedProject>, ContentError> {
        let path = path.as_ref();
        let mut projects = Vec::new();
        let entries = fs::read_dir(path).map_err(|source| ContentError::Io {
            path: path.to_path_buf(),
            source,
        })?;

        for entry in entries {
            let entry = entry.map_err(|source| ContentError::Io {
                path: path.to_path_buf(),
                source,
            })?;
            let entry_path = entry.path();
            if entry_path
                .extension()
                .and_then(|extension| extension.to_str())
                != Some("md")
            {
                continue;
            }

            projects.push(Self::load_file(entry_path)?);
        }

        projects.sort_by(|left, right| left.metadata.title.cmp(&right.metadata.title));
        Ok(projects)
    }

    pub fn load_str(source: &str, path: impl AsRef<Path>) -> Result<GuidedProject, ContentError> {
        let path = path.as_ref();
        let (frontmatter, markdown) = split_frontmatter(source, path)?;
        let fields = parse_frontmatter(frontmatter)?;

        let id = field(&fields, "id")?.to_string();
        let title = field(&fields, "title")?.to_string();
        let language = parse_project_language(field(&fields, "language")?)?;
        let difficulty = parse_difficulty(field(&fields, "difficulty")?)?;
        let tags = fields.get("tags").cloned().unwrap_or_default();
        let sections = parse_sections(markdown);

        for section in required_project_sections() {
            if !sections
                .iter()
                .any(|candidate| candidate.heading == section)
            {
                return Err(ContentError::MissingRequiredSection {
                    lesson_id: id,
                    section: section.to_string(),
                });
            }
        }

        let overview = section_body(&sections, "Overview").unwrap_or_default();
        let milestone_items =
            extract_numbered_items(&section_body(&sections, "Milestones").unwrap_or_default());
        let acceptance_tests = extract_numbered_items(
            &section_body(&sections, "Acceptance Tests").unwrap_or_default(),
        );
        let stretch_goals =
            extract_numbered_items(&section_body(&sections, "Stretch Goals").unwrap_or_default());

        let milestones = milestone_items
            .into_iter()
            .enumerate()
            .map(|(index, title)| ProjectMilestone {
                id: format!("{}-milestone-{}", id, index + 1),
                title,
                position: index + 1,
            })
            .collect();

        Ok(GuidedProject {
            metadata: ProjectMetadata {
                id,
                title,
                language,
                difficulty,
                tags,
                source_path: path.display().to_string(),
            },
            overview,
            milestones,
            acceptance_tests,
            stretch_goals,
        })
    }
}

pub fn required_lesson_sections() -> [&'static str; 4] {
    ["Concept", "Examples", "Quiz", "Summary"]
}

pub fn required_exercise_sections() -> [&'static str; 4] {
    ["Prompt", "Starter Files", "Tests", "Hints"]
}

pub fn required_project_sections() -> [&'static str; 4] {
    [
        "Overview",
        "Milestones",
        "Acceptance Tests",
        "Stretch Goals",
    ]
}

fn split_frontmatter<'a>(source: &'a str, path: &Path) -> Result<(&'a str, &'a str), ContentError> {
    let Some(rest) = source.strip_prefix("---\n") else {
        return Err(ContentError::MissingFrontmatter(path.to_path_buf()));
    };
    let Some((frontmatter, markdown)) = rest.split_once("\n---\n") else {
        return Err(ContentError::MissingFrontmatter(path.to_path_buf()));
    };

    Ok((frontmatter, markdown))
}

fn parse_frontmatter(source: &str) -> Result<BTreeMap<String, Vec<String>>, ContentError> {
    let mut fields = BTreeMap::new();
    let mut current_list_key: Option<String> = None;

    for raw_line in source.lines() {
        let line = raw_line.trim_end();
        if line.trim().is_empty() {
            continue;
        }

        if let Some(item) = line.trim_start().strip_prefix("- ") {
            let Some(key) = current_list_key.as_ref() else {
                return Err(ContentError::InvalidFrontmatter(format!(
                    "list item without field: {line}"
                )));
            };
            fields
                .entry(key.clone())
                .or_insert_with(Vec::new)
                .push(item.trim().to_string());
            continue;
        }

        let Some((key, value)) = line.split_once(':') else {
            return Err(ContentError::InvalidFrontmatter(format!(
                "invalid frontmatter line: {line}"
            )));
        };

        let key = key.trim().to_string();
        let value = value.trim();
        if value.is_empty() {
            current_list_key = Some(key.clone());
            fields.entry(key).or_insert_with(Vec::new);
        } else {
            current_list_key = None;
            fields.insert(key, vec![value.trim_matches('"').to_string()]);
        }
    }

    Ok(fields)
}

fn field<'a>(
    fields: &'a BTreeMap<String, Vec<String>>,
    key: &'static str,
) -> Result<&'a str, ContentError> {
    fields
        .get(key)
        .and_then(|values| values.first())
        .map(String::as_str)
        .ok_or(ContentError::MissingField(key))
}

fn parse_language(value: &str) -> Result<ContentLanguage, ContentError> {
    match value {
        "c" => Ok(ContentLanguage::C),
        "rust" => Ok(ContentLanguage::Rust),
        _ => Err(ContentError::InvalidLanguage(value.to_string())),
    }
}

fn parse_project_language(value: &str) -> Result<ProjectLanguage, ContentError> {
    match value {
        "c" => Ok(ProjectLanguage::C),
        "rust" => Ok(ProjectLanguage::Rust),
        "mixed" => Ok(ProjectLanguage::Mixed),
        _ => Err(ContentError::InvalidLanguage(value.to_string())),
    }
}

fn parse_difficulty(value: &str) -> Result<Difficulty, ContentError> {
    match value {
        "beginner" => Ok(Difficulty::Beginner),
        "intermediate" => Ok(Difficulty::Intermediate),
        "advanced" => Ok(Difficulty::Advanced),
        _ => Err(ContentError::InvalidDifficulty(value.to_string())),
    }
}

fn parse_sections(markdown: &str) -> Vec<LessonSection> {
    let mut sections = Vec::new();
    let mut current_heading: Option<String> = None;
    let mut current_body = Vec::new();

    for line in markdown.lines() {
        if let Some(heading) = line.strip_prefix("# ") {
            if let Some(heading) = current_heading.replace(heading.trim().to_string()) {
                sections.push(LessonSection {
                    heading,
                    body: current_body.join("\n").trim().to_string(),
                });
                current_body.clear();
            }
        } else if current_heading.is_some() {
            current_body.push(line);
        }
    }

    if let Some(heading) = current_heading {
        sections.push(LessonSection {
            heading,
            body: current_body.join("\n").trim().to_string(),
        });
    }

    sections
}

fn extract_quiz_questions(sections: &[LessonSection]) -> Vec<String> {
    sections
        .iter()
        .find(|section| section.heading == "Quiz")
        .map(|section| {
            section
                .body
                .lines()
                .filter_map(|line| {
                    let trimmed = line.trim();
                    let (_, question) = trimmed.split_once(". ")?;
                    Some(question.trim().to_string())
                })
                .collect()
        })
        .unwrap_or_default()
}

fn section_body(sections: &[LessonSection], heading: &str) -> Option<String> {
    sections
        .iter()
        .find(|section| section.heading == heading)
        .map(|section| section.body.clone())
}

fn parse_starter_files(source: &str) -> Vec<StarterFile> {
    let paths = source
        .lines()
        .filter_map(|line| {
            let trimmed = line.trim();
            if trimmed.starts_with('`') && trimmed.ends_with('`') && !trimmed.starts_with("```") {
                Some(trimmed.trim_matches('`').to_string())
            } else {
                None
            }
        })
        .collect::<Vec<_>>();

    let blocks = parse_code_blocks(source);
    blocks
        .into_iter()
        .enumerate()
        .map(|(index, block)| StarterFile {
            path: paths
                .get(index)
                .cloned()
                .unwrap_or_else(|| format!("starter-{}.txt", index + 1)),
            language: block.language,
            contents: block.contents,
        })
        .collect()
}

fn parse_code_blocks(source: &str) -> Vec<CodeBlock> {
    let mut blocks = Vec::new();
    let mut in_code = false;
    let mut language = String::new();
    let mut contents = Vec::new();

    for line in source.lines() {
        if let Some(fence_language) = line.strip_prefix("```") {
            if in_code {
                blocks.push(CodeBlock {
                    language: language.clone(),
                    contents: contents.join("\n"),
                });
                language.clear();
                contents.clear();
                in_code = false;
            } else {
                language = fence_language.trim().to_string();
                in_code = true;
            }
            continue;
        }

        if in_code {
            contents.push(line);
        }
    }

    blocks
}

fn extract_numbered_items(source: &str) -> Vec<String> {
    source
        .lines()
        .filter_map(|line| {
            let trimmed = line.trim();
            let (_, item) = trimmed.split_once(". ")?;
            Some(item.trim().to_string())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const LESSON: &str = r#"---
id: c-basics-hello-memory
title: Hello, Memory
language: c
difficulty: beginner
tags:
  - c
  - memory
---

# Concept

Concept body.

# Examples

```c
int main(void) { return 0; }
```

# Quiz

1. What is `main`?
2. Why return an integer?

# Summary

Summary body.
"#;

    const EXERCISE: &str = r#"---
id: rust-sum-even
title: Sum Even Numbers
language: rust
difficulty: beginner
tags:
  - rust
  - iterators
---

# Prompt

Implement `sum_even`.

# Starter Files

`src/lib.rs`

```rust
pub fn sum_even(values: &[i32]) -> i32 {
    0
}
```

# Tests

```rust
assert_eq!(sum_even(&[1, 2]), 2);
```

# Hints

1. Borrow the slice.
2. Filter even values.
"#;

    const PROJECT: &str = r#"---
id: cli-task-tracker
title: CLI Task Tracker
language: mixed
difficulty: beginner
tags:
  - cli
---

# Overview

Build a small command-line task tracker.

# Milestones

1. Parse a command and arguments.
2. Persist tasks to a file.

# Acceptance Tests

1. Adding a task writes it to the data file.
2. Listing tasks shows pending tasks.

# Stretch Goals

1. Add due dates.
"#;

    #[test]
    fn lesson_sections_match_content_system() {
        assert_eq!(required_lesson_sections()[0], "Concept");
    }

    #[test]
    fn parses_lesson_metadata_sections_and_quiz() {
        let lesson = LessonLoader::load_str(LESSON, "content/lessons/example.md")
            .expect("lesson should parse");

        assert_eq!(lesson.metadata.id, "c-basics-hello-memory");
        assert_eq!(lesson.metadata.language, ContentLanguage::C);
        assert_eq!(lesson.metadata.tags, vec!["c", "memory"]);
        assert_eq!(lesson.sections.len(), 4);
        assert_eq!(lesson.quiz_questions.len(), 2);
    }

    #[test]
    fn rejects_missing_required_sections() {
        let source = LESSON.replace("# Summary\n\nSummary body.", "");
        let error = LessonLoader::load_str(&source, "content/lessons/example.md")
            .expect_err("missing summary should fail");

        assert!(matches!(error, ContentError::MissingRequiredSection { .. }));
    }

    #[test]
    fn parses_exercise_prompt_starter_tests_and_hints() {
        let exercise = ExerciseLoader::load_str(EXERCISE, "content/exercises/rust-sum-even.md")
            .expect("exercise should parse");

        assert_eq!(exercise.metadata.id, "rust-sum-even");
        assert_eq!(exercise.starter_files[0].path, "src/lib.rs");
        assert_eq!(exercise.tests[0].language, "rust");
        assert_eq!(exercise.hints.len(), 2);
    }

    #[test]
    fn parses_project_milestones_acceptance_tests_and_stretch_goals() {
        let project = ProjectLoader::load_str(PROJECT, "content/projects/cli-task-tracker.md")
            .expect("project should parse");

        assert_eq!(project.metadata.language, ProjectLanguage::Mixed);
        assert_eq!(project.milestones.len(), 2);
        assert_eq!(project.milestones[0].id, "cli-task-tracker-milestone-1");
        assert_eq!(project.acceptance_tests.len(), 2);
        assert_eq!(project.stretch_goals.len(), 1);
    }
}
