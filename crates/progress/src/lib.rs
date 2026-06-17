//! Progress and mastery tracking boundary.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProgressRecord {
    pub user_id: String,
    pub content_id: String,
    pub status: ProgressStatus,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProgressStatus {
    NotStarted,
    InProgress,
    Completed,
}

pub fn completion_percentage(completed: u32, total: u32) -> u32 {
    if total == 0 {
        return 0;
    }

    completed.saturating_mul(100) / total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handles_empty_content_sets() {
        assert_eq!(completion_percentage(0, 0), 0);
    }
}
