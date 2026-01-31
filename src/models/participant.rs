use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Participant {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    pub phone: Option<String>,
    pub skills: Vec<String>,
    pub dietary_restrictions: Option<String>,
    pub t_shirt_size: Option<String>,
    pub team_id: Option<Uuid>,
    pub checked_in: bool,
    pub check_in_time: Option<DateTime<Utc>>,
    pub registration_date: DateTime<Utc>,
}

impl Participant {
    pub fn new(name: String, email: String) -> Self {
        Self {
            id: Uuid::new_v4(),
            name,
            email,
            phone: None,
            skills: Vec::new(),
            dietary_restrictions: None,
            t_shirt_size: None,
            team_id: None,
            checked_in: false,
            check_in_time: None,
            registration_date: Utc::now(),
        }
    }

    pub fn check_in(&mut self) {
        self.checked_in = true;
        self.check_in_time = Some(Utc::now());
    }
}
