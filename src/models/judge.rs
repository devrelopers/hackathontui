use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Judge {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    pub expertise: Vec<String>,
    pub assigned_project_ids: Vec<Uuid>,
}

impl Judge {
    pub fn new(name: String, email: String) -> Self {
        Self {
            id: Uuid::new_v4(),
            name,
            email,
            expertise: Vec::new(),
            assigned_project_ids: Vec::new(),
        }
    }

    pub fn assign_project(&mut self, project_id: Uuid) {
        if !self.assigned_project_ids.contains(&project_id) {
            self.assigned_project_ids.push(project_id);
        }
    }

    pub fn unassign_project(&mut self, project_id: &Uuid) {
        self.assigned_project_ids.retain(|id| id != project_id);
    }
}
