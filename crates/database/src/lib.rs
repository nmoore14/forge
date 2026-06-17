//! SQLite persistence layer for Forge.

pub mod migrations;
pub mod models;
pub mod repositories;

use rusqlite::Connection;
use std::{
    path::Path,
    sync::{Arc, Mutex, MutexGuard},
};

pub use migrations::{run_migrations, AppliedMigration};
pub use models::*;
pub use repositories::*;

#[derive(Clone)]
pub struct Database {
    connection: Arc<Mutex<Connection>>,
}

impl Database {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, DatabaseError> {
        let connection = Connection::open(path)?;
        connection.pragma_update(None, "foreign_keys", "ON")?;

        Ok(Self {
            connection: Arc::new(Mutex::new(connection)),
        })
    }

    pub fn in_memory() -> Result<Self, DatabaseError> {
        let connection = Connection::open_in_memory()?;
        connection.pragma_update(None, "foreign_keys", "ON")?;

        Ok(Self {
            connection: Arc::new(Mutex::new(connection)),
        })
    }

    pub fn migrate(&self) -> Result<Vec<AppliedMigration>, DatabaseError> {
        let mut connection = self.connection()?;
        run_migrations(&mut connection)
    }

    pub fn users(&self) -> UserRepository {
        UserRepository::new(self.clone())
    }

    pub fn workspaces(&self) -> WorkspaceRepository {
        WorkspaceRepository::new(self.clone())
    }

    pub fn content(&self) -> ContentRepository {
        ContentRepository::new(self.clone())
    }

    pub fn progress(&self) -> ProgressRepository {
        ProgressRepository::new(self.clone())
    }

    pub fn ai_sessions(&self) -> AiSessionRepository {
        AiSessionRepository::new(self.clone())
    }

    pub(crate) fn connection(&self) -> Result<MutexGuard<'_, Connection>, DatabaseError> {
        self.connection
            .lock()
            .map_err(|_| DatabaseError::ConnectionPoisoned)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum DatabaseError {
    #[error("sqlite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("database connection mutex is poisoned")]
    ConnectionPoisoned,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrates_in_memory_database() {
        let database = Database::in_memory().expect("database should open");
        let applied = database.migrate().expect("migrations should run");

        assert_eq!(applied.len(), 1);
        assert_eq!(applied[0].version, 1);
    }
}
