//! Local-first analytics boundary for learning metrics.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContentInventoryItem {
    pub content_id: String,
    pub content_type: ContentType,
    pub language: String,
    pub title: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LearningActivity {
    pub content_id: String,
    pub content_type: ContentType,
    pub status: ProgressStatus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContentType {
    Lesson,
    Exercise,
    ProjectMilestone,
}

impl ContentType {
    pub fn as_str(self) -> &'static str {
        match self {
            ContentType::Lesson => "lesson",
            ContentType::Exercise => "exercise",
            ContentType::ProjectMilestone => "project_milestone",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProgressStatus {
    NotStarted,
    InProgress,
    Completed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnalyticsReport {
    pub overview: AnalyticsOverview,
    pub mastery: Vec<MasteryScore>,
    pub recommendations: Vec<LearningRecommendation>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnalyticsOverview {
    pub total_items: u32,
    pub completed_items: u32,
    pub completion_rate: u32,
    pub exercise_pass_rate: u32,
    pub project_completion_rate: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MasteryScore {
    pub language: String,
    pub total_items: u32,
    pub completed_items: u32,
    pub score: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LearningRecommendation {
    pub content_id: String,
    pub content_type: ContentType,
    pub title: String,
    pub reason: String,
}

pub fn build_report(
    inventory: &[ContentInventoryItem],
    activities: &[LearningActivity],
) -> AnalyticsReport {
    let completed = completed_keys(activities);
    let total_items = inventory.len() as u32;
    let completed_items = inventory
        .iter()
        .filter(|item| completed.contains(&item_key(item.content_type, &item.content_id)))
        .count() as u32;

    AnalyticsReport {
        overview: AnalyticsOverview {
            total_items,
            completed_items,
            completion_rate: percentage(completed_items, total_items),
            exercise_pass_rate: type_completion_rate(inventory, &completed, ContentType::Exercise),
            project_completion_rate: type_completion_rate(
                inventory,
                &completed,
                ContentType::ProjectMilestone,
            ),
        },
        mastery: mastery_scores(inventory, &completed),
        recommendations: recommendations(inventory, &completed),
    }
}

pub fn phase_one_metrics() -> Vec<&'static str> {
    vec![
        "completion_rate",
        "exercise_pass_rate",
        "project_completion",
        "time_to_mastery",
    ]
}

fn completed_keys(activities: &[LearningActivity]) -> BTreeSet<(ContentType, String)> {
    activities
        .iter()
        .filter(|activity| activity.status == ProgressStatus::Completed)
        .map(|activity| item_key(activity.content_type, &activity.content_id))
        .collect()
}

fn item_key(content_type: ContentType, content_id: &str) -> (ContentType, String) {
    (content_type, content_id.to_string())
}

fn type_completion_rate(
    inventory: &[ContentInventoryItem],
    completed: &BTreeSet<(ContentType, String)>,
    content_type: ContentType,
) -> u32 {
    let total = inventory
        .iter()
        .filter(|item| item.content_type == content_type)
        .count() as u32;
    let completed_count = inventory
        .iter()
        .filter(|item| item.content_type == content_type)
        .filter(|item| completed.contains(&item_key(item.content_type, &item.content_id)))
        .count() as u32;

    percentage(completed_count, total)
}

fn mastery_scores(
    inventory: &[ContentInventoryItem],
    completed: &BTreeSet<(ContentType, String)>,
) -> Vec<MasteryScore> {
    let mut totals: BTreeMap<String, (u32, u32)> = BTreeMap::new();

    for item in inventory {
        let entry = totals.entry(item.language.clone()).or_insert((0, 0));
        entry.0 += 1;
        if completed.contains(&item_key(item.content_type, &item.content_id)) {
            entry.1 += 1;
        }
    }

    totals
        .into_iter()
        .map(|(language, (total_items, completed_items))| MasteryScore {
            language,
            total_items,
            completed_items,
            score: percentage(completed_items, total_items),
        })
        .collect()
}

fn recommendations(
    inventory: &[ContentInventoryItem],
    completed: &BTreeSet<(ContentType, String)>,
) -> Vec<LearningRecommendation> {
    let preferred_order = [
        ContentType::Lesson,
        ContentType::Exercise,
        ContentType::ProjectMilestone,
    ];
    let mut recommendations = Vec::new();

    for content_type in preferred_order {
        if let Some(item) = inventory.iter().find(|item| {
            item.content_type == content_type
                && !completed.contains(&item_key(item.content_type, &item.content_id))
        }) {
            recommendations.push(LearningRecommendation {
                content_id: item.content_id.clone(),
                content_type: item.content_type,
                title: item.title.clone(),
                reason: recommendation_reason(item.content_type).to_string(),
            });
        }
    }

    recommendations
}

fn recommendation_reason(content_type: ContentType) -> &'static str {
    match content_type {
        ContentType::Lesson => "Build concept coverage before the next validation run.",
        ContentType::Exercise => "Practice with compiler feedback to convert knowledge into skill.",
        ContentType::ProjectMilestone => {
            "Finish a project milestone to connect concepts into a workflow."
        }
    }
}

fn percentage(completed: u32, total: u32) -> u32 {
    if total == 0 {
        return 0;
    }

    completed.saturating_mul(100) / total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracks_success_metrics_from_spec() {
        assert!(phase_one_metrics().contains(&"exercise_pass_rate"));
    }

    #[test]
    fn computes_mastery_and_recommendations_from_local_progress() {
        let inventory = vec![
            item("rust-basics-ownership", ContentType::Lesson, "rust"),
            item("rust-sum-even", ContentType::Exercise, "rust"),
            item("task-parse", ContentType::ProjectMilestone, "mixed"),
        ];
        let activities = vec![LearningActivity {
            content_id: "rust-sum-even".into(),
            content_type: ContentType::Exercise,
            status: ProgressStatus::Completed,
        }];

        let report = build_report(&inventory, &activities);

        assert_eq!(report.overview.total_items, 3);
        assert_eq!(report.overview.completed_items, 1);
        assert_eq!(report.overview.exercise_pass_rate, 100);
        assert_eq!(report.mastery[1].language, "rust");
        assert_eq!(report.mastery[1].score, 50);
        assert_eq!(
            report.recommendations[0].content_id,
            "rust-basics-ownership"
        );
    }

    fn item(content_id: &str, content_type: ContentType, language: &str) -> ContentInventoryItem {
        ContentInventoryItem {
            content_id: content_id.into(),
            content_type,
            language: language.into(),
            title: content_id.into(),
        }
    }
}
