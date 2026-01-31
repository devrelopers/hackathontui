use crate::models::*;
use crate::storage::JsonStore;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Dashboard,
    HackathonList,
    HackathonDetail,
    Participants,
    Teams,
    Projects,
    Judges,
    Judging,
    Sponsors,
    Prizes,
    Schedule,
    Analytics,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HackathonTab {
    Overview,
    Participants,
    Teams,
    Projects,
    Judges,
    Judging,
    Sponsors,
    Prizes,
    Schedule,
    Analytics,
}

impl HackathonTab {
    pub fn all() -> &'static [HackathonTab] {
        &[
            HackathonTab::Overview,
            HackathonTab::Participants,
            HackathonTab::Teams,
            HackathonTab::Projects,
            HackathonTab::Judges,
            HackathonTab::Judging,
            HackathonTab::Sponsors,
            HackathonTab::Prizes,
            HackathonTab::Schedule,
            HackathonTab::Analytics,
        ]
    }

    pub fn name(&self) -> &'static str {
        match self {
            HackathonTab::Overview => "Overview",
            HackathonTab::Participants => "Participants",
            HackathonTab::Teams => "Teams",
            HackathonTab::Projects => "Projects",
            HackathonTab::Judges => "Judges",
            HackathonTab::Judging => "Judging",
            HackathonTab::Sponsors => "Sponsors",
            HackathonTab::Prizes => "Prizes",
            HackathonTab::Schedule => "Schedule",
            HackathonTab::Analytics => "Analytics",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputMode {
    Normal,
    Editing,
    Search,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModalType {
    None,
    CreateHackathon,
    EditHackathon,
    DeleteConfirm,
    CreateParticipant,
    EditParticipant,
    CreateTeam,
    EditTeam,
    CreateProject,
    EditProject,
    CreateJudge,
    EditJudge,
    CreateSponsor,
    EditSponsor,
    CreatePrize,
    EditPrize,
    CreateEvent,
    EditEvent,
    ScoreEntry,
    AssignWinner,
    AssignToTeam,
    AssignProjectToJudge,
    Help,
}

pub struct HackathonData {
    pub hackathon: Hackathon,
    pub participants: Vec<Participant>,
    pub teams: Vec<Team>,
    pub projects: Vec<Project>,
    pub judges: Vec<Judge>,
    pub sponsors: Vec<Sponsor>,
    pub prizes: Vec<Prize>,
    pub schedule: Vec<ScheduleEvent>,
    pub scores: Vec<Score>,
}

impl HackathonData {
    pub fn new(hackathon: Hackathon) -> Self {
        Self {
            hackathon,
            participants: Vec::new(),
            teams: Vec::new(),
            projects: Vec::new(),
            judges: Vec::new(),
            sponsors: Vec::new(),
            prizes: Vec::new(),
            schedule: Vec::new(),
            scores: Vec::new(),
        }
    }

    pub fn load(store: &JsonStore, hackathon: Hackathon) -> Self {
        let id = hackathon.id;
        Self {
            participants: store.load_participants(&id).unwrap_or_default(),
            teams: store.load_teams(&id).unwrap_or_default(),
            projects: store.load_projects(&id).unwrap_or_default(),
            judges: store.load_judges(&id).unwrap_or_default(),
            sponsors: store.load_sponsors(&id).unwrap_or_default(),
            prizes: store.load_prizes(&id).unwrap_or_default(),
            schedule: store.load_schedule(&id).unwrap_or_default(),
            scores: store.load_scores(&id).unwrap_or_default(),
            hackathon,
        }
    }

    pub fn save(&self, store: &JsonStore) -> crate::storage::Result<()> {
        let id = &self.hackathon.id;
        store.save_hackathon(&self.hackathon)?;
        store.save_participants(id, &self.participants)?;
        store.save_teams(id, &self.teams)?;
        store.save_projects(id, &self.projects)?;
        store.save_judges(id, &self.judges)?;
        store.save_sponsors(id, &self.sponsors)?;
        store.save_prizes(id, &self.prizes)?;
        store.save_schedule(id, &self.schedule)?;
        store.save_scores(id, &self.scores)?;
        Ok(())
    }
}

pub struct FormState {
    pub fields: Vec<(String, String)>,
    pub current_field: usize,
    pub cursor_position: usize,
}

impl FormState {
    pub fn new(fields: Vec<(&str, &str)>) -> Self {
        Self {
            fields: fields.into_iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(),
            current_field: 0,
            cursor_position: 0,
        }
    }

    pub fn current_value(&self) -> &str {
        &self.fields[self.current_field].1
    }

    pub fn current_value_mut(&mut self) -> &mut String {
        &mut self.fields[self.current_field].1
    }

    pub fn get_value(&self, key: &str) -> Option<&str> {
        self.fields.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
    }

    pub fn next_field(&mut self) {
        self.current_field = (self.current_field + 1) % self.fields.len();
        self.cursor_position = self.current_value().len();
    }

    pub fn prev_field(&mut self) {
        self.current_field = if self.current_field == 0 {
            self.fields.len() - 1
        } else {
            self.current_field - 1
        };
        self.cursor_position = self.current_value().len();
    }

    pub fn insert_char(&mut self, c: char) {
        let pos = self.cursor_position;
        self.fields[self.current_field].1.insert(pos, c);
        self.cursor_position += 1;
    }

    pub fn delete_char(&mut self) {
        if self.cursor_position > 0 {
            let pos = self.cursor_position - 1;
            self.fields[self.current_field].1.remove(pos);
            self.cursor_position -= 1;
        }
    }

    pub fn move_cursor_left(&mut self) {
        if self.cursor_position > 0 {
            self.cursor_position -= 1;
        }
    }

    pub fn move_cursor_right(&mut self) {
        if self.cursor_position < self.current_value().len() {
            self.cursor_position += 1;
        }
    }
}

pub struct App {
    pub running: bool,
    pub screen: Screen,
    pub active_tab: HackathonTab,
    pub input_mode: InputMode,
    pub modal: ModalType,
    pub store: JsonStore,

    // Data
    pub hackathons: Vec<Hackathon>,
    pub active_hackathon: Option<HackathonData>,

    // UI State
    pub hackathon_list_state: usize,
    pub participant_list_state: usize,
    pub team_list_state: usize,
    pub project_list_state: usize,
    pub judge_list_state: usize,
    pub sponsor_list_state: usize,
    pub prize_list_state: usize,
    pub schedule_list_state: usize,
    pub score_list_state: usize,

    // Search
    pub search_query: String,

    // Form state
    pub form: Option<FormState>,

    // Selected items for operations
    pub selected_project_id: Option<Uuid>,
    pub selected_judge_id: Option<Uuid>,

    // Status message
    pub status_message: Option<(String, std::time::Instant)>,
}

impl App {
    pub fn new() -> Self {
        let store = JsonStore::new().expect("Failed to initialize storage");
        let hackathons = store.list_hackathons().unwrap_or_default();

        Self {
            running: true,
            screen: Screen::Dashboard,
            active_tab: HackathonTab::Overview,
            input_mode: InputMode::Normal,
            modal: ModalType::None,
            store,
            hackathons,
            active_hackathon: None,
            hackathon_list_state: 0,
            participant_list_state: 0,
            team_list_state: 0,
            project_list_state: 0,
            judge_list_state: 0,
            sponsor_list_state: 0,
            prize_list_state: 0,
            schedule_list_state: 0,
            score_list_state: 0,
            search_query: String::new(),
            form: None,
            selected_project_id: None,
            selected_judge_id: None,
            status_message: None,
        }
    }

    pub fn set_status(&mut self, message: &str) {
        self.status_message = Some((message.to_string(), std::time::Instant::now()));
    }

    pub fn clear_old_status(&mut self) {
        if let Some((_, time)) = &self.status_message {
            if time.elapsed().as_secs() > 3 {
                self.status_message = None;
            }
        }
    }

    pub fn refresh_hackathons(&mut self) {
        self.hackathons = self.store.list_hackathons().unwrap_or_default();
    }

    pub fn select_hackathon(&mut self, index: usize) {
        if let Some(hackathon) = self.hackathons.get(index).cloned() {
            self.active_hackathon = Some(HackathonData::load(&self.store, hackathon));
            self.screen = Screen::HackathonDetail;
            self.active_tab = HackathonTab::Overview;
        }
    }

    pub fn save_active_hackathon(&mut self) {
        if let Some(data) = &self.active_hackathon {
            if let Err(e) = data.save(&self.store) {
                self.set_status(&format!("Error saving: {}", e));
            } else {
                self.set_status("Saved successfully");
                self.refresh_hackathons();
            }
        }
    }

    pub fn create_hackathon(&mut self, name: String, description: String, theme: String) {
        let hackathon = Hackathon::new(name, description, theme);
        if let Err(e) = self.store.save_hackathon(&hackathon) {
            self.set_status(&format!("Error creating hackathon: {}", e));
        } else {
            self.set_status("Hackathon created");
            self.refresh_hackathons();
        }
    }

    pub fn delete_hackathon(&mut self, index: usize) {
        if let Some(hackathon) = self.hackathons.get(index) {
            let id = hackathon.id;
            if let Err(e) = self.store.delete_hackathon(&id) {
                self.set_status(&format!("Error deleting: {}", e));
            } else {
                self.set_status("Hackathon deleted");
                self.refresh_hackathons();
                if self.hackathon_list_state >= self.hackathons.len() && self.hackathon_list_state > 0 {
                    self.hackathon_list_state -= 1;
                }
            }
        }
    }

    // Participant operations
    pub fn add_participant(&mut self, name: String, email: String) {
        if let Some(data) = &mut self.active_hackathon {
            let participant = Participant::new(name, email);
            data.participants.push(participant);
            self.save_active_hackathon();
        }
    }

    pub fn delete_participant(&mut self, index: usize) {
        if let Some(data) = &mut self.active_hackathon {
            if index < data.participants.len() {
                data.participants.remove(index);
                self.save_active_hackathon();
            }
        }
    }

    pub fn check_in_participant(&mut self, index: usize) {
        if let Some(data) = &mut self.active_hackathon {
            if let Some(participant) = data.participants.get_mut(index) {
                participant.check_in();
                self.save_active_hackathon();
            }
        }
    }

    pub fn update_participant(&mut self, index: usize, name: String, email: String, phone: Option<String>, skills: Vec<String>) {
        if let Some(data) = &mut self.active_hackathon {
            if let Some(participant) = data.participants.get_mut(index) {
                participant.name = name;
                participant.email = email;
                participant.phone = phone;
                participant.skills = skills;
                self.save_active_hackathon();
            }
        }
    }

    // Team operations
    pub fn add_team(&mut self, name: String) {
        if let Some(data) = &mut self.active_hackathon {
            let team = Team::new(name);
            data.teams.push(team);
            self.save_active_hackathon();
        }
    }

    pub fn delete_team(&mut self, index: usize) {
        if let Some(data) = &mut self.active_hackathon {
            if index < data.teams.len() {
                let team_id = data.teams[index].id;
                // Remove team assignment from participants
                for participant in &mut data.participants {
                    if participant.team_id == Some(team_id) {
                        participant.team_id = None;
                    }
                }
                data.teams.remove(index);
                self.save_active_hackathon();
            }
        }
    }

    pub fn update_team(&mut self, index: usize, name: String) {
        if let Some(data) = &mut self.active_hackathon {
            if let Some(team) = data.teams.get_mut(index) {
                team.name = name;
                self.save_active_hackathon();
            }
        }
    }

    pub fn add_participant_to_team(&mut self, participant_index: usize, team_index: usize) {
        if let Some(data) = &mut self.active_hackathon {
            if let (Some(participant), Some(team)) = (
                data.participants.get_mut(participant_index),
                data.teams.get_mut(team_index),
            ) {
                let participant_id = participant.id;
                participant.team_id = Some(team.id);
                team.add_member(participant_id);
                self.save_active_hackathon();
            }
        }
    }

    // Project operations
    pub fn add_project(&mut self, name: String, description: String, team_id: Uuid) {
        if let Some(data) = &mut self.active_hackathon {
            let project = Project::new(name, description, team_id);
            let project_id = project.id;
            data.projects.push(project);
            // Link project to team
            if let Some(team) = data.teams.iter_mut().find(|t| t.id == team_id) {
                team.project_id = Some(project_id);
            }
            self.save_active_hackathon();
        }
    }

    pub fn submit_project(&mut self, index: usize) {
        if let Some(data) = &mut self.active_hackathon {
            if let Some(project) = data.projects.get_mut(index) {
                project.submit();
                self.save_active_hackathon();
            }
        }
    }

    pub fn delete_project(&mut self, index: usize) {
        if let Some(data) = &mut self.active_hackathon {
            if index < data.projects.len() {
                data.projects.remove(index);
                self.save_active_hackathon();
            }
        }
    }

    pub fn update_project(&mut self, index: usize, name: String, description: String, repo: Option<String>, technologies: Vec<String>) {
        if let Some(data) = &mut self.active_hackathon {
            if let Some(project) = data.projects.get_mut(index) {
                project.name = name;
                project.description = description;
                project.repository_url = repo;
                project.technologies = technologies;
                self.save_active_hackathon();
            }
        }
    }

    // Judge operations
    pub fn add_judge(&mut self, name: String, email: String) {
        if let Some(data) = &mut self.active_hackathon {
            let judge = Judge::new(name, email);
            data.judges.push(judge);
            self.save_active_hackathon();
        }
    }

    pub fn assign_project_to_judge(&mut self, judge_index: usize, project_id: Uuid) {
        if let Some(data) = &mut self.active_hackathon {
            if let Some(judge) = data.judges.get_mut(judge_index) {
                judge.assign_project(project_id);
                self.save_active_hackathon();
            }
        }
    }

    pub fn delete_judge(&mut self, index: usize) {
        if let Some(data) = &mut self.active_hackathon {
            if index < data.judges.len() {
                data.judges.remove(index);
                self.save_active_hackathon();
            }
        }
    }

    pub fn update_judge(&mut self, index: usize, name: String, email: String, expertise: Vec<String>) {
        if let Some(data) = &mut self.active_hackathon {
            if let Some(judge) = data.judges.get_mut(index) {
                judge.name = name;
                judge.email = email;
                judge.expertise = expertise;
                self.save_active_hackathon();
            }
        }
    }

    // Sponsor operations
    pub fn add_sponsor(&mut self, company_name: String, contact_name: String, contact_email: String, tier: SponsorTier) {
        if let Some(data) = &mut self.active_hackathon {
            let sponsor = Sponsor::new(company_name, contact_name, contact_email, tier);
            data.sponsors.push(sponsor);
            self.save_active_hackathon();
        }
    }

    pub fn delete_sponsor(&mut self, index: usize) {
        if let Some(data) = &mut self.active_hackathon {
            if index < data.sponsors.len() {
                data.sponsors.remove(index);
                self.save_active_hackathon();
            }
        }
    }

    pub fn update_sponsor(&mut self, index: usize, company_name: String, contact_name: String, contact_email: String, tier: SponsorTier, amount: f64) {
        if let Some(data) = &mut self.active_hackathon {
            if let Some(sponsor) = data.sponsors.get_mut(index) {
                sponsor.company_name = company_name;
                sponsor.contact_name = contact_name;
                sponsor.contact_email = contact_email;
                sponsor.tier = tier;
                sponsor.contribution_amount = amount;
                self.save_active_hackathon();
            }
        }
    }

    // Prize operations
    pub fn add_prize(&mut self, name: String, description: String, category: PrizeCategory, value: f64) {
        if let Some(data) = &mut self.active_hackathon {
            let prize = Prize::new(name, description, category, value);
            data.prizes.push(prize);
            self.save_active_hackathon();
        }
    }

    pub fn delete_prize(&mut self, index: usize) {
        if let Some(data) = &mut self.active_hackathon {
            if index < data.prizes.len() {
                data.prizes.remove(index);
                self.save_active_hackathon();
            }
        }
    }

    pub fn update_prize(&mut self, index: usize, name: String, description: String, category: PrizeCategory, value: f64) {
        if let Some(data) = &mut self.active_hackathon {
            if let Some(prize) = data.prizes.get_mut(index) {
                prize.name = name;
                prize.description = description;
                prize.category = category;
                prize.value = value;
                self.save_active_hackathon();
            }
        }
    }

    pub fn assign_prize_winner(&mut self, prize_index: usize, team_id: Uuid) {
        if let Some(data) = &mut self.active_hackathon {
            if let Some(prize) = data.prizes.get_mut(prize_index) {
                prize.assign_winner(team_id);
                self.save_active_hackathon();
            }
        }
    }

    // Schedule operations
    pub fn add_event(&mut self, event: ScheduleEvent) {
        if let Some(data) = &mut self.active_hackathon {
            data.schedule.push(event);
            // Sort by start time
            data.schedule.sort_by(|a, b| a.start_time.cmp(&b.start_time));
            self.save_active_hackathon();
        }
    }

    pub fn delete_event(&mut self, index: usize) {
        if let Some(data) = &mut self.active_hackathon {
            if index < data.schedule.len() {
                data.schedule.remove(index);
                self.save_active_hackathon();
            }
        }
    }

    pub fn update_event(&mut self, index: usize, name: String, description: String, event_type: EventType, location: String, speaker: Option<String>) {
        if let Some(data) = &mut self.active_hackathon {
            if let Some(event) = data.schedule.get_mut(index) {
                event.name = name;
                event.description = description;
                event.event_type = event_type;
                event.location = location;
                event.speaker = speaker;
                self.save_active_hackathon();
            }
        }
    }

    // Score operations
    pub fn add_score(&mut self, score: Score) {
        if let Some(data) = &mut self.active_hackathon {
            // Remove existing score from same judge for same project
            data.scores.retain(|s| !(s.judge_id == score.judge_id && s.project_id == score.project_id));
            data.scores.push(score);
            self.save_active_hackathon();
        }
    }

    pub fn get_project_scores(&self, project_id: &Uuid) -> Vec<&Score> {
        if let Some(data) = &self.active_hackathon {
            data.scores.iter().filter(|s| &s.project_id == project_id).collect()
        } else {
            Vec::new()
        }
    }

    pub fn calculate_project_average_score(&self, project_id: &Uuid) -> Option<f64> {
        let scores = self.get_project_scores(project_id);
        if scores.is_empty() {
            return None;
        }

        if let Some(data) = &self.active_hackathon {
            let criteria = &data.hackathon.judging_criteria;
            let mut total_weighted = 0.0;
            let mut total_weight = 0.0;

            for score in &scores {
                for criterion in criteria {
                    if let Some(&raw_score) = score.criteria_scores.get(&criterion.id) {
                        let normalized = raw_score as f64 / criterion.max_score as f64;
                        total_weighted += normalized * criterion.weight as f64;
                        total_weight += criterion.weight as f64;
                    }
                }
            }

            if total_weight > 0.0 {
                Some((total_weighted / total_weight) * 100.0 / scores.len() as f64)
            } else {
                None
            }
        } else {
            None
        }
    }

    // Navigation helpers
    pub fn next_tab(&mut self) {
        let tabs = HackathonTab::all();
        if let Some(pos) = tabs.iter().position(|t| *t == self.active_tab) {
            self.active_tab = tabs[(pos + 1) % tabs.len()];
        }
    }

    pub fn prev_tab(&mut self) {
        let tabs = HackathonTab::all();
        if let Some(pos) = tabs.iter().position(|t| *t == self.active_tab) {
            self.active_tab = tabs[if pos == 0 { tabs.len() - 1 } else { pos - 1 }];
        }
    }

    pub fn go_back(&mut self) {
        match self.screen {
            Screen::HackathonDetail => {
                self.screen = Screen::HackathonList;
                self.active_hackathon = None;
            }
            Screen::HackathonList => {
                self.screen = Screen::Dashboard;
            }
            _ => {
                self.screen = Screen::Dashboard;
            }
        }
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}
