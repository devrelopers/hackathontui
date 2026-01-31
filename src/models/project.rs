use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ProjectStatus {
    Draft,
    Submitted,
    Disqualified,
}

impl std::fmt::Display for ProjectStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ProjectStatus::Draft => write!(f, "Draft"),
            ProjectStatus::Submitted => write!(f, "Submitted"),
            ProjectStatus::Disqualified => write!(f, "Disqualified"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub team_id: Uuid,
    pub repository_url: Option<String>,
    pub demo_url: Option<String>,
    pub video_url: Option<String>,
    pub track: Option<String>,
    pub technologies: Vec<String>,
    pub submission_time: Option<DateTime<Utc>>,
    pub status: ProjectStatus,
    pub created_at: DateTime<Utc>,
}

impl Project {
    pub fn new(name: String, description: String, team_id: Uuid) -> Self {
        Self {
            id: Uuid::new_v4(),
            name,
            description,
            team_id,
            repository_url: None,
            demo_url: None,
            video_url: None,
            track: None,
            technologies: Vec::new(),
            submission_time: None,
            status: ProjectStatus::Draft,
            created_at: Utc::now(),
        }
    }

    pub fn submit(&mut self) {
        self.status = ProjectStatus::Submitted;
        self.submission_time = Some(Utc::now());
    }
}
