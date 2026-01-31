use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum HackathonStatus {
    Planning,
    Registration,
    Active,
    Judging,
    Completed,
}

impl std::fmt::Display for HackathonStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            HackathonStatus::Planning => write!(f, "Planning"),
            HackathonStatus::Registration => write!(f, "Registration"),
            HackathonStatus::Active => write!(f, "Active"),
            HackathonStatus::Judging => write!(f, "Judging"),
            HackathonStatus::Completed => write!(f, "Completed"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LocationType {
    Physical,
    Virtual,
    Hybrid,
}

impl std::fmt::Display for LocationType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LocationType::Physical => write!(f, "Physical"),
            LocationType::Virtual => write!(f, "Virtual"),
            LocationType::Hybrid => write!(f, "Hybrid"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Location {
    pub location_type: LocationType,
    pub details: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JudgingCriteria {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub weight: f32,
    pub max_score: u32,
}

impl JudgingCriteria {
    pub fn default_criteria() -> Vec<JudgingCriteria> {
        vec![
            JudgingCriteria {
                id: Uuid::new_v4(),
                name: "Innovation".to_string(),
                description: "Originality and creativity of the solution".to_string(),
                weight: 0.20,
                max_score: 10,
            },
            JudgingCriteria {
                id: Uuid::new_v4(),
                name: "Technical Complexity".to_string(),
                description: "Difficulty and sophistication of implementation".to_string(),
                weight: 0.25,
                max_score: 10,
            },
            JudgingCriteria {
                id: Uuid::new_v4(),
                name: "Design/UX".to_string(),
                description: "User interface and experience quality".to_string(),
                weight: 0.20,
                max_score: 10,
            },
            JudgingCriteria {
                id: Uuid::new_v4(),
                name: "Presentation".to_string(),
                description: "Quality of demo and pitch".to_string(),
                weight: 0.15,
                max_score: 10,
            },
            JudgingCriteria {
                id: Uuid::new_v4(),
                name: "Impact".to_string(),
                description: "Potential real-world value and scalability".to_string(),
                weight: 0.20,
                max_score: 10,
            },
        ]
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Hackathon {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub theme: String,
    pub start_date: DateTime<Utc>,
    pub end_date: DateTime<Utc>,
    pub location: Location,
    pub status: HackathonStatus,
    pub registration_deadline: DateTime<Utc>,
    pub max_team_size: u32,
    pub min_team_size: u32,
    pub judging_criteria: Vec<JudgingCriteria>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Hackathon {
    pub fn new(name: String, description: String, theme: String) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            name,
            description,
            theme,
            start_date: now,
            end_date: now,
            location: Location {
                location_type: LocationType::Virtual,
                details: String::new(),
            },
            status: HackathonStatus::Planning,
            registration_deadline: now,
            max_team_size: 5,
            min_team_size: 1,
            judging_criteria: JudgingCriteria::default_criteria(),
            created_at: now,
            updated_at: now,
        }
    }
}
