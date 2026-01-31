use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Score {
    pub id: Uuid,
    pub judge_id: Uuid,
    pub project_id: Uuid,
    pub criteria_scores: HashMap<Uuid, u32>,
    pub comments: String,
    pub submitted_at: DateTime<Utc>,
}

impl Score {
    pub fn new(judge_id: Uuid, project_id: Uuid) -> Self {
        Self {
            id: Uuid::new_v4(),
            judge_id,
            project_id,
            criteria_scores: HashMap::new(),
            comments: String::new(),
            submitted_at: Utc::now(),
        }
    }

    pub fn set_criteria_score(&mut self, criteria_id: Uuid, score: u32) {
        self.criteria_scores.insert(criteria_id, score);
    }

    pub fn total_score(&self) -> u32 {
        self.criteria_scores.values().sum()
    }
}
