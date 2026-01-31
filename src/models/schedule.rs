use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EventType {
    Workshop,
    Meal,
    Ceremony,
    Networking,
    Hacking,
}

impl std::fmt::Display for EventType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EventType::Workshop => write!(f, "Workshop"),
            EventType::Meal => write!(f, "Meal"),
            EventType::Ceremony => write!(f, "Ceremony"),
            EventType::Networking => write!(f, "Networking"),
            EventType::Hacking => write!(f, "Hacking"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScheduleEvent {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub event_type: EventType,
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
    pub location: String,
    pub speaker: Option<String>,
}

impl ScheduleEvent {
    pub fn new(
        name: String,
        description: String,
        event_type: EventType,
        start_time: DateTime<Utc>,
        end_time: DateTime<Utc>,
        location: String,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            name,
            description,
            event_type,
            start_time,
            end_time,
            location,
            speaker: None,
        }
    }
}
