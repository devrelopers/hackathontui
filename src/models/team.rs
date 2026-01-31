use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Team {
    pub id: Uuid,
    pub name: String,
    pub member_ids: Vec<Uuid>,
    pub project_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
}

impl Team {
    pub fn new(name: String) -> Self {
        Self {
            id: Uuid::new_v4(),
            name,
            member_ids: Vec::new(),
            project_id: None,
            created_at: Utc::now(),
        }
    }

    pub fn add_member(&mut self, participant_id: Uuid) {
        if !self.member_ids.contains(&participant_id) {
            self.member_ids.push(participant_id);
        }
    }

    pub fn remove_member(&mut self, participant_id: &Uuid) {
        self.member_ids.retain(|id| id != participant_id);
    }

    pub fn member_count(&self) -> usize {
        self.member_ids.len()
    }
}
