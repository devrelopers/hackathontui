use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PrizeCategory {
    Grand,
    TrackSpecific,
    Special,
}

impl std::fmt::Display for PrizeCategory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PrizeCategory::Grand => write!(f, "Grand Prize"),
            PrizeCategory::TrackSpecific => write!(f, "Track Prize"),
            PrizeCategory::Special => write!(f, "Special Prize"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Prize {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub category: PrizeCategory,
    pub value: f64,
    pub sponsor_id: Option<Uuid>,
    pub winner_team_id: Option<Uuid>,
}

impl Prize {
    pub fn new(name: String, description: String, category: PrizeCategory, value: f64) -> Self {
        Self {
            id: Uuid::new_v4(),
            name,
            description,
            category,
            value,
            sponsor_id: None,
            winner_team_id: None,
        }
    }

    pub fn assign_winner(&mut self, team_id: Uuid) {
        self.winner_team_id = Some(team_id);
    }
}
