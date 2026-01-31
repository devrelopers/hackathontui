use crate::models::*;
use serde::{de::DeserializeOwned, Serialize};
use std::fs;
use std::path::PathBuf;
use thiserror::Error;
use uuid::Uuid;

#[derive(Error, Debug)]
pub enum StorageError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("Home directory not found")]
    HomeNotFound,
    #[error("Hackathon not found: {0}")]
    HackathonNotFound(Uuid),
}

pub type Result<T> = std::result::Result<T, StorageError>;

#[derive(Clone)]
pub struct JsonStore {
    base_path: PathBuf,
}

impl JsonStore {
    pub fn new() -> Result<Self> {
        let home = dirs::home_dir().ok_or(StorageError::HomeNotFound)?;
        let base_path = home.join(".hackathontui").join("data");
        fs::create_dir_all(&base_path)?;
        Ok(Self { base_path })
    }

    fn hackathon_dir(&self, hackathon_id: &Uuid) -> PathBuf {
        self.base_path.join("hackathons").join(hackathon_id.to_string())
    }

    fn ensure_hackathon_dir(&self, hackathon_id: &Uuid) -> Result<PathBuf> {
        let dir = self.hackathon_dir(hackathon_id);
        fs::create_dir_all(&dir)?;
        Ok(dir)
    }

    fn load_json<T: DeserializeOwned>(&self, path: &PathBuf) -> Result<T> {
        let content = fs::read_to_string(path)?;
        Ok(serde_json::from_str(&content)?)
    }

    fn save_json<T: Serialize>(&self, path: &PathBuf, data: &T) -> Result<()> {
        let content = serde_json::to_string_pretty(data)?;
        fs::write(path, content)?;
        Ok(())
    }

    fn load_json_or_default<T: DeserializeOwned + Default>(&self, path: &PathBuf) -> T {
        self.load_json(path).unwrap_or_default()
    }

    // Hackathon operations
    pub fn list_hackathons(&self) -> Result<Vec<Hackathon>> {
        let hackathons_dir = self.base_path.join("hackathons");
        if !hackathons_dir.exists() {
            return Ok(Vec::new());
        }

        let mut hackathons = Vec::new();
        for entry in fs::read_dir(&hackathons_dir)? {
            let entry = entry?;
            if entry.file_type()?.is_dir() {
                let hackathon_file = entry.path().join("hackathon.json");
                if hackathon_file.exists() {
                    if let Ok(hackathon) = self.load_json(&hackathon_file) {
                        hackathons.push(hackathon);
                    }
                }
            }
        }
        Ok(hackathons)
    }

    pub fn get_hackathon(&self, id: &Uuid) -> Result<Hackathon> {
        let path = self.hackathon_dir(id).join("hackathon.json");
        if !path.exists() {
            return Err(StorageError::HackathonNotFound(*id));
        }
        self.load_json(&path)
    }

    pub fn save_hackathon(&self, hackathon: &Hackathon) -> Result<()> {
        let dir = self.ensure_hackathon_dir(&hackathon.id)?;
        let path = dir.join("hackathon.json");
        self.save_json(&path, hackathon)
    }

    pub fn delete_hackathon(&self, id: &Uuid) -> Result<()> {
        let dir = self.hackathon_dir(id);
        if dir.exists() {
            fs::remove_dir_all(dir)?;
        }
        Ok(())
    }

    // Participant operations
    pub fn load_participants(&self, hackathon_id: &Uuid) -> Result<Vec<Participant>> {
        let path = self.hackathon_dir(hackathon_id).join("participants.json");
        Ok(self.load_json_or_default(&path))
    }

    pub fn save_participants(&self, hackathon_id: &Uuid, participants: &[Participant]) -> Result<()> {
        let dir = self.ensure_hackathon_dir(hackathon_id)?;
        let path = dir.join("participants.json");
        self.save_json(&path, &participants)
    }

    // Team operations
    pub fn load_teams(&self, hackathon_id: &Uuid) -> Result<Vec<Team>> {
        let path = self.hackathon_dir(hackathon_id).join("teams.json");
        Ok(self.load_json_or_default(&path))
    }

    pub fn save_teams(&self, hackathon_id: &Uuid, teams: &[Team]) -> Result<()> {
        let dir = self.ensure_hackathon_dir(hackathon_id)?;
        let path = dir.join("teams.json");
        self.save_json(&path, &teams)
    }

    // Project operations
    pub fn load_projects(&self, hackathon_id: &Uuid) -> Result<Vec<Project>> {
        let path = self.hackathon_dir(hackathon_id).join("projects.json");
        Ok(self.load_json_or_default(&path))
    }

    pub fn save_projects(&self, hackathon_id: &Uuid, projects: &[Project]) -> Result<()> {
        let dir = self.ensure_hackathon_dir(hackathon_id)?;
        let path = dir.join("projects.json");
        self.save_json(&path, &projects)
    }

    // Judge operations
    pub fn load_judges(&self, hackathon_id: &Uuid) -> Result<Vec<Judge>> {
        let path = self.hackathon_dir(hackathon_id).join("judges.json");
        Ok(self.load_json_or_default(&path))
    }

    pub fn save_judges(&self, hackathon_id: &Uuid, judges: &[Judge]) -> Result<()> {
        let dir = self.ensure_hackathon_dir(hackathon_id)?;
        let path = dir.join("judges.json");
        self.save_json(&path, &judges)
    }

    // Sponsor operations
    pub fn load_sponsors(&self, hackathon_id: &Uuid) -> Result<Vec<Sponsor>> {
        let path = self.hackathon_dir(hackathon_id).join("sponsors.json");
        Ok(self.load_json_or_default(&path))
    }

    pub fn save_sponsors(&self, hackathon_id: &Uuid, sponsors: &[Sponsor]) -> Result<()> {
        let dir = self.ensure_hackathon_dir(hackathon_id)?;
        let path = dir.join("sponsors.json");
        self.save_json(&path, &sponsors)
    }

    // Prize operations
    pub fn load_prizes(&self, hackathon_id: &Uuid) -> Result<Vec<Prize>> {
        let path = self.hackathon_dir(hackathon_id).join("prizes.json");
        Ok(self.load_json_or_default(&path))
    }

    pub fn save_prizes(&self, hackathon_id: &Uuid, prizes: &[Prize]) -> Result<()> {
        let dir = self.ensure_hackathon_dir(hackathon_id)?;
        let path = dir.join("prizes.json");
        self.save_json(&path, &prizes)
    }

    // Schedule operations
    pub fn load_schedule(&self, hackathon_id: &Uuid) -> Result<Vec<ScheduleEvent>> {
        let path = self.hackathon_dir(hackathon_id).join("schedule.json");
        Ok(self.load_json_or_default(&path))
    }

    pub fn save_schedule(&self, hackathon_id: &Uuid, events: &[ScheduleEvent]) -> Result<()> {
        let dir = self.ensure_hackathon_dir(hackathon_id)?;
        let path = dir.join("schedule.json");
        self.save_json(&path, &events)
    }

    // Score operations
    pub fn load_scores(&self, hackathon_id: &Uuid) -> Result<Vec<Score>> {
        let path = self.hackathon_dir(hackathon_id).join("scores.json");
        Ok(self.load_json_or_default(&path))
    }

    pub fn save_scores(&self, hackathon_id: &Uuid, scores: &[Score]) -> Result<()> {
        let dir = self.ensure_hackathon_dir(hackathon_id)?;
        let path = dir.join("scores.json");
        self.save_json(&path, &scores)
    }
}

impl Default for JsonStore {
    fn default() -> Self {
        Self::new().expect("Failed to initialize storage")
    }
}
