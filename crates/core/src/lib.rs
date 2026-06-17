//! Core domain contracts shared across Forge backend services.

pub mod event_bus;
pub mod events;
pub mod server;
pub mod workspace;

/// Current schema version for Forge's local SQLite database.
pub const DATABASE_SCHEMA_VERSION: u32 = 1;

/// Returns a short readiness message for development tooling.
pub fn backend_status() -> &'static str {
    "Forge backend phase 9 ready"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exposes_backend_status() {
        assert!(backend_status().contains("Forge"));
    }
}
