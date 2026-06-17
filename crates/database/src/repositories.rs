use crate::{models::*, Database, DatabaseError};
use rusqlite::{params, OptionalExtension};

pub struct UserRepository {
    database: Database,
}

impl UserRepository {
    pub(crate) fn new(database: Database) -> Self {
        Self { database }
    }

    pub fn upsert(&self, id: &str, display_name: &str) -> Result<(), DatabaseError> {
        let connection = self.database.connection()?;
        connection.execute(
            "INSERT INTO users (id, display_name)
             VALUES (?1, ?2)
             ON CONFLICT(id) DO UPDATE SET display_name = excluded.display_name",
            params![id, display_name],
        )?;
        Ok(())
    }

    pub fn get(&self, id: &str) -> Result<Option<UserRecord>, DatabaseError> {
        let connection = self.database.connection()?;
        connection
            .query_row(
                "SELECT id, display_name, created_at FROM users WHERE id = ?1",
                params![id],
                |row| {
                    Ok(UserRecord {
                        id: row.get(0)?,
                        display_name: row.get(1)?,
                        created_at: row.get(2)?,
                    })
                },
            )
            .optional()
            .map_err(DatabaseError::from)
    }
}

pub struct WorkspaceRepository {
    database: Database,
}

impl WorkspaceRepository {
    pub(crate) fn new(database: Database) -> Self {
        Self { database }
    }

    pub fn mark_opened(
        &self,
        id: &str,
        user_id: &str,
        root_path: &str,
    ) -> Result<(), DatabaseError> {
        let connection = self.database.connection()?;
        connection.execute(
            "INSERT INTO workspaces (id, user_id, root_path, last_opened_at)
             VALUES (?1, ?2, ?3, CURRENT_TIMESTAMP)
             ON CONFLICT(user_id, root_path) DO UPDATE SET last_opened_at = CURRENT_TIMESTAMP",
            params![id, user_id, root_path],
        )?;
        Ok(())
    }

    pub fn list_for_user(&self, user_id: &str) -> Result<Vec<WorkspaceRecord>, DatabaseError> {
        let connection = self.database.connection()?;
        let mut statement = connection.prepare(
            "SELECT id, user_id, root_path, created_at, last_opened_at
             FROM workspaces
             WHERE user_id = ?1
             ORDER BY COALESCE(last_opened_at, created_at) DESC",
        )?;
        let rows = statement.query_map(params![user_id], |row| {
            Ok(WorkspaceRecord {
                id: row.get(0)?,
                user_id: row.get(1)?,
                root_path: row.get(2)?,
                created_at: row.get(3)?,
                last_opened_at: row.get(4)?,
            })
        })?;

        rows.collect::<Result<Vec<_>, _>>()
            .map_err(DatabaseError::from)
    }
}

pub struct ContentRepository {
    database: Database,
}

impl ContentRepository {
    pub(crate) fn new(database: Database) -> Self {
        Self { database }
    }

    pub fn upsert_lesson(
        &self,
        id: &str,
        title: &str,
        language: &str,
        difficulty: &str,
        source_path: &str,
    ) -> Result<(), DatabaseError> {
        let connection = self.database.connection()?;
        connection.execute(
            "INSERT INTO lessons (id, title, language, difficulty, source_path)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(id) DO UPDATE SET
                title = excluded.title,
                language = excluded.language,
                difficulty = excluded.difficulty,
                source_path = excluded.source_path",
            params![id, title, language, difficulty, source_path],
        )?;
        Ok(())
    }

    pub fn upsert_exercise(
        &self,
        id: &str,
        title: &str,
        language: &str,
        difficulty: &str,
        source_path: &str,
    ) -> Result<(), DatabaseError> {
        let connection = self.database.connection()?;
        connection.execute(
            "INSERT INTO exercises (id, title, language, difficulty, source_path)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(id) DO UPDATE SET
                title = excluded.title,
                language = excluded.language,
                difficulty = excluded.difficulty,
                source_path = excluded.source_path",
            params![id, title, language, difficulty, source_path],
        )?;
        Ok(())
    }

    pub fn list_exercises(&self) -> Result<Vec<ContentRecord>, DatabaseError> {
        let connection = self.database.connection()?;
        let mut statement = connection.prepare(
            "SELECT id, title, language, difficulty, source_path
             FROM exercises
             ORDER BY language, title",
        )?;
        let rows = statement.query_map([], content_row)?;

        rows.collect::<Result<Vec<_>, _>>()
            .map_err(DatabaseError::from)
    }

    pub fn exercise_by_id(&self, id: &str) -> Result<Option<ContentRecord>, DatabaseError> {
        let connection = self.database.connection()?;
        connection
            .query_row(
                "SELECT id, title, language, difficulty, source_path
                 FROM exercises
                 WHERE id = ?1",
                params![id],
                content_row,
            )
            .optional()
            .map_err(DatabaseError::from)
    }

    pub fn upsert_project(
        &self,
        id: &str,
        title: &str,
        language: &str,
        source_path: &str,
    ) -> Result<(), DatabaseError> {
        let connection = self.database.connection()?;
        connection.execute(
            "INSERT INTO projects (id, title, language, source_path)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(id) DO UPDATE SET
                title = excluded.title,
                language = excluded.language,
                source_path = excluded.source_path",
            params![id, title, language, source_path],
        )?;
        Ok(())
    }

    pub fn upsert_milestone(
        &self,
        id: &str,
        project_id: &str,
        title: &str,
        position: i64,
    ) -> Result<(), DatabaseError> {
        let connection = self.database.connection()?;
        connection.execute(
            "INSERT INTO milestones (id, project_id, title, position)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(id) DO UPDATE SET
                project_id = excluded.project_id,
                title = excluded.title,
                position = excluded.position",
            params![id, project_id, title, position],
        )?;
        Ok(())
    }

    pub fn list_projects(&self) -> Result<Vec<ContentRecord>, DatabaseError> {
        let connection = self.database.connection()?;
        let mut statement = connection.prepare(
            "SELECT id, title, language, NULL as difficulty, source_path
             FROM projects
             ORDER BY title",
        )?;
        let rows = statement.query_map([], content_row)?;

        rows.collect::<Result<Vec<_>, _>>()
            .map_err(DatabaseError::from)
    }

    pub fn project_by_id(&self, id: &str) -> Result<Option<ContentRecord>, DatabaseError> {
        let connection = self.database.connection()?;
        connection
            .query_row(
                "SELECT id, title, language, NULL as difficulty, source_path
                 FROM projects
                 WHERE id = ?1",
                params![id],
                content_row,
            )
            .optional()
            .map_err(DatabaseError::from)
    }

    pub fn milestones_for_project(
        &self,
        project_id: &str,
    ) -> Result<Vec<MilestoneRecord>, DatabaseError> {
        let connection = self.database.connection()?;
        let mut statement = connection.prepare(
            "SELECT id, project_id, title, position
             FROM milestones
             WHERE project_id = ?1
             ORDER BY position",
        )?;
        let rows = statement.query_map(params![project_id], |row| {
            Ok(MilestoneRecord {
                id: row.get(0)?,
                project_id: row.get(1)?,
                title: row.get(2)?,
                position: row.get(3)?,
            })
        })?;

        rows.collect::<Result<Vec<_>, _>>()
            .map_err(DatabaseError::from)
    }

    pub fn lessons_by_language(&self, language: &str) -> Result<Vec<ContentRecord>, DatabaseError> {
        let connection = self.database.connection()?;
        let mut statement = connection.prepare(
            "SELECT id, title, language, difficulty, source_path
             FROM lessons
             WHERE language = ?1
             ORDER BY title",
        )?;
        let rows = statement.query_map(params![language], content_row)?;

        rows.collect::<Result<Vec<_>, _>>()
            .map_err(DatabaseError::from)
    }

    pub fn list_lessons(&self) -> Result<Vec<ContentRecord>, DatabaseError> {
        let connection = self.database.connection()?;
        let mut statement = connection.prepare(
            "SELECT id, title, language, difficulty, source_path
             FROM lessons
             ORDER BY language, title",
        )?;
        let rows = statement.query_map([], content_row)?;

        rows.collect::<Result<Vec<_>, _>>()
            .map_err(DatabaseError::from)
    }

    pub fn lesson_by_id(&self, id: &str) -> Result<Option<ContentRecord>, DatabaseError> {
        let connection = self.database.connection()?;
        connection
            .query_row(
                "SELECT id, title, language, difficulty, source_path
                 FROM lessons
                 WHERE id = ?1",
                params![id],
                content_row,
            )
            .optional()
            .map_err(DatabaseError::from)
    }
}

pub struct ProgressRepository {
    database: Database,
}

impl ProgressRepository {
    pub(crate) fn new(database: Database) -> Self {
        Self { database }
    }

    pub fn set_status(
        &self,
        id: &str,
        user_id: &str,
        content_id: &str,
        content_type: &str,
        status: &str,
    ) -> Result<(), DatabaseError> {
        let connection = self.database.connection()?;
        connection.execute(
            "INSERT INTO progress (id, user_id, content_id, content_type, status, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, CURRENT_TIMESTAMP)
             ON CONFLICT(user_id, content_type, content_id) DO UPDATE SET
                status = excluded.status,
                updated_at = CURRENT_TIMESTAMP",
            params![id, user_id, content_id, content_type, status],
        )?;
        Ok(())
    }

    pub fn list_for_user(&self, user_id: &str) -> Result<Vec<ProgressRecord>, DatabaseError> {
        let connection = self.database.connection()?;
        let mut statement = connection.prepare(
            "SELECT id, user_id, content_id, content_type, status, updated_at
             FROM progress
             WHERE user_id = ?1
             ORDER BY updated_at DESC",
        )?;
        let rows = statement.query_map(params![user_id], |row| {
            Ok(ProgressRecord {
                id: row.get(0)?,
                user_id: row.get(1)?,
                content_id: row.get(2)?,
                content_type: row.get(3)?,
                status: row.get(4)?,
                updated_at: row.get(5)?,
            })
        })?;

        rows.collect::<Result<Vec<_>, _>>()
            .map_err(DatabaseError::from)
    }
}

pub struct AiSessionRepository {
    database: Database,
}

impl AiSessionRepository {
    pub(crate) fn new(database: Database) -> Self {
        Self { database }
    }

    pub fn create(
        &self,
        id: &str,
        user_id: &str,
        provider: &str,
        mode: &str,
    ) -> Result<(), DatabaseError> {
        let connection = self.database.connection()?;
        connection.execute(
            "INSERT INTO ai_sessions (id, user_id, provider, mode)
             VALUES (?1, ?2, ?3, ?4)",
            params![id, user_id, provider, mode],
        )?;
        Ok(())
    }

    pub fn list_for_user(&self, user_id: &str) -> Result<Vec<AiSessionRecord>, DatabaseError> {
        let connection = self.database.connection()?;
        let mut statement = connection.prepare(
            "SELECT id, user_id, provider, mode, created_at
             FROM ai_sessions
             WHERE user_id = ?1
             ORDER BY created_at DESC",
        )?;
        let rows = statement.query_map(params![user_id], |row| {
            Ok(AiSessionRecord {
                id: row.get(0)?,
                user_id: row.get(1)?,
                provider: row.get(2)?,
                mode: row.get(3)?,
                created_at: row.get(4)?,
            })
        })?;

        rows.collect::<Result<Vec<_>, _>>()
            .map_err(DatabaseError::from)
    }
}

fn content_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<ContentRecord> {
    Ok(ContentRecord {
        id: row.get(0)?,
        title: row.get(1)?,
        language: row.get(2)?,
        difficulty: row.get(3)?,
        source_path: row.get(4)?,
    })
}

#[cfg(test)]
mod tests {
    use crate::Database;

    #[test]
    fn repositories_store_workspace_and_progress() {
        let database = Database::in_memory().expect("database should open");
        database.migrate().expect("migrations should run");

        database.users().upsert("user-1", "Learner").unwrap();
        database
            .workspaces()
            .mark_opened("workspace-1", "user-1", "/tmp/forge")
            .unwrap();
        database
            .progress()
            .set_status("progress-1", "user-1", "lesson-1", "lesson", "completed")
            .unwrap();

        assert_eq!(
            database.workspaces().list_for_user("user-1").unwrap().len(),
            1
        );
        assert_eq!(
            database.progress().list_for_user("user-1").unwrap().len(),
            1
        );
    }

    #[test]
    fn content_repository_lists_lessons_by_language() {
        let database = Database::in_memory().expect("database should open");
        database.migrate().expect("migrations should run");

        database
            .content()
            .upsert_lesson(
                "rust-basics-ownership",
                "Ownership Before Borrowing",
                "rust",
                "beginner",
                "content/lessons/rust-basics-ownership.md",
            )
            .unwrap();

        let lessons = database.content().lessons_by_language("rust").unwrap();

        assert_eq!(lessons.len(), 1);
        assert_eq!(lessons[0].title, "Ownership Before Borrowing");
        assert_eq!(
            database
                .content()
                .lesson_by_id("rust-basics-ownership")
                .unwrap()
                .expect("lesson should exist")
                .language,
            "rust"
        );
    }

    #[test]
    fn content_repository_lists_exercises() {
        let database = Database::in_memory().expect("database should open");
        database.migrate().expect("migrations should run");

        database
            .content()
            .upsert_exercise(
                "rust-sum-even",
                "Sum Even Numbers",
                "rust",
                "beginner",
                "content/exercises/rust-sum-even.md",
            )
            .unwrap();

        let exercises = database.content().list_exercises().unwrap();

        assert_eq!(exercises.len(), 1);
        assert_eq!(
            database
                .content()
                .exercise_by_id("rust-sum-even")
                .unwrap()
                .expect("exercise should exist")
                .title,
            "Sum Even Numbers"
        );
    }

    #[test]
    fn content_repository_lists_projects_and_milestones() {
        let database = Database::in_memory().expect("database should open");
        database.migrate().expect("migrations should run");

        database
            .content()
            .upsert_project(
                "cli-task-tracker",
                "CLI Task Tracker",
                "mixed",
                "content/projects/cli-task-tracker.md",
            )
            .unwrap();
        database
            .content()
            .upsert_milestone(
                "cli-task-tracker-milestone-1",
                "cli-task-tracker",
                "Parse a command and arguments.",
                1,
            )
            .unwrap();

        assert_eq!(database.content().list_projects().unwrap().len(), 1);
        assert_eq!(
            database
                .content()
                .milestones_for_project("cli-task-tracker")
                .unwrap()
                .len(),
            1
        );
    }
}
