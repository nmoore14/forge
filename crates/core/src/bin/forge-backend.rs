use forge_content::{ExerciseLoader, LessonLoader, ProjectLoader};
use forge_core::{
    server::{serve, BackendState, LOCAL_USER_DISPLAY_NAME, LOCAL_USER_ID},
    workspace::WorkspaceService,
};
use forge_database::Database;
use std::{env, net::SocketAddr, process};

#[tokio::main]
async fn main() {
    if let Err(error) = run().await {
        eprintln!("{error}");
        process::exit(1);
    }
}

async fn run() -> Result<(), String> {
    let mut args = env::args().skip(1);

    match args.next().as_deref() {
        Some("serve") => {
            let address = args
                .next()
                .unwrap_or_else(|| "127.0.0.1:4848".to_string())
                .parse::<SocketAddr>()
                .map_err(|error| format!("invalid listen address: {error}"))?;
            let database_path = args.next().unwrap_or_else(|| "forge.db".to_string());
            let database = open_and_migrate_database(&database_path)?;
            index_lessons(&database, "content/lessons")?;
            index_exercises(&database, "content/exercises")?;
            index_projects(&database, "content/projects")?;

            println!(
                "{} on http://{address} using {database_path}",
                forge_core::backend_status()
            );
            serve(address, BackendState::with_database(database))
                .await
                .map_err(|error| format!("backend server failed: {error}"))
        }
        Some("open-workspace") => {
            let path = args
                .next()
                .ok_or_else(|| "usage: forge-backend open-workspace <path>".to_string())?;
            let database_path = args.next();
            let workspace = WorkspaceService::default()
                .open(&path)
                .map_err(|error| error.to_string())?;

            if let Some(database_path) = database_path {
                let database = open_and_migrate_database(&database_path)?;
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
                println!("persisted workspace in {database_path}");
            }

            println!("opened {}", workspace.root_path);
            println!("languages: {:?}", workspace.detected_languages);
            Ok(())
        }
        Some("migrate-db") => {
            let database_path = args.next().unwrap_or_else(|| "forge.db".to_string());
            let database = Database::open(&database_path).map_err(|error| error.to_string())?;
            let applied = database.migrate().map_err(|error| error.to_string())?;
            database
                .users()
                .upsert(LOCAL_USER_ID, LOCAL_USER_DISPLAY_NAME)
                .map_err(|error| error.to_string())?;

            if applied.is_empty() {
                println!("database already up to date: {database_path}");
            } else {
                println!("applied {} migration(s) to {database_path}", applied.len());
            }
            Ok(())
        }
        Some("index-content") => {
            let database_path = args.next().unwrap_or_else(|| "forge.db".to_string());
            let lessons_path = args.next().unwrap_or_else(|| "content/lessons".to_string());
            let exercises_path = args
                .next()
                .unwrap_or_else(|| "content/exercises".to_string());
            let projects_path = args
                .next()
                .unwrap_or_else(|| "content/projects".to_string());
            let database = open_and_migrate_database(&database_path)?;
            let indexed_lessons = index_lessons(&database, &lessons_path)?;
            let indexed_exercises = index_exercises(&database, &exercises_path)?;
            let indexed_projects = index_projects(&database, &projects_path)?;
            println!(
                "indexed {indexed_lessons} lesson(s) from {lessons_path}, {indexed_exercises} exercise(s) from {exercises_path}, and {indexed_projects} project(s) from {projects_path}"
            );
            Ok(())
        }
        Some("help" | "--help" | "-h") => {
            print_help();
            Ok(())
        }
        Some(command) => Err(format!("unknown command: {command}\n\n{}", help_text())),
        None => {
            println!("{}", forge_core::backend_status());
            println!("Run `forge-backend serve` to start HTTP and WebSocket services.");
            Ok(())
        }
    }
}

fn print_help() {
    println!("{}", help_text());
}

fn help_text() -> &'static str {
    "usage:
  forge-backend
  forge-backend serve [address] [database_path]
  forge-backend open-workspace <path> [database_path]
  forge-backend migrate-db [database_path]
  forge-backend index-content [database_path] [lessons_path] [exercises_path] [projects_path]

defaults:
  address: 127.0.0.1:4848
  database_path: forge.db"
}

fn open_and_migrate_database(path: &str) -> Result<Database, String> {
    let database = Database::open(path).map_err(|error| error.to_string())?;
    database.migrate().map_err(|error| error.to_string())?;
    database
        .users()
        .upsert(LOCAL_USER_ID, LOCAL_USER_DISPLAY_NAME)
        .map_err(|error| error.to_string())?;
    Ok(database)
}

fn index_lessons(database: &Database, lessons_path: &str) -> Result<usize, String> {
    let lessons = LessonLoader::load_directory(lessons_path).map_err(|error| error.to_string())?;
    let repository = database.content();

    for lesson in &lessons {
        repository
            .upsert_lesson(
                &lesson.metadata.id,
                &lesson.metadata.title,
                lesson.metadata.language.as_str(),
                lesson.metadata.difficulty.as_str(),
                &lesson.metadata.source_path,
            )
            .map_err(|error| error.to_string())?;
    }

    Ok(lessons.len())
}

fn index_exercises(database: &Database, exercises_path: &str) -> Result<usize, String> {
    let exercises =
        ExerciseLoader::load_directory(exercises_path).map_err(|error| error.to_string())?;
    let repository = database.content();

    for exercise in &exercises {
        repository
            .upsert_exercise(
                &exercise.metadata.id,
                &exercise.metadata.title,
                exercise.metadata.language.as_str(),
                exercise.metadata.difficulty.as_str(),
                &exercise.metadata.source_path,
            )
            .map_err(|error| error.to_string())?;
    }

    Ok(exercises.len())
}

fn index_projects(database: &Database, projects_path: &str) -> Result<usize, String> {
    let projects =
        ProjectLoader::load_directory(projects_path).map_err(|error| error.to_string())?;
    let repository = database.content();

    for project in &projects {
        repository
            .upsert_project(
                &project.metadata.id,
                &project.metadata.title,
                project.metadata.language.as_str(),
                &project.metadata.source_path,
            )
            .map_err(|error| error.to_string())?;

        for milestone in &project.milestones {
            repository
                .upsert_milestone(
                    &milestone.id,
                    &project.metadata.id,
                    &milestone.title,
                    milestone.position as i64,
                )
                .map_err(|error| error.to_string())?;
        }
    }

    Ok(projects.len())
}

fn workspace_id_for_path(path: &str) -> String {
    use std::{
        collections::hash_map::DefaultHasher,
        hash::{Hash, Hasher},
    };

    let mut hasher = DefaultHasher::new();
    path.hash(&mut hasher);
    format!("workspace-{:016x}", hasher.finish())
}
