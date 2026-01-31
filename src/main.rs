mod app;
mod models;
mod storage;
mod ui;
mod analytics;
mod utils;

use app::{App, HackathonTab, InputMode, ModalType, Screen};
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyModifiers},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    Terminal,
};
use std::io;

fn main() -> io::Result<()> {
    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Create app and run
    let mut app = App::new();
    let res = run_app(&mut terminal, &mut app);

    // Restore terminal
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    if let Err(err) = res {
        eprintln!("Error: {}", err);
    }

    Ok(())
}

fn run_app<B: ratatui::backend::Backend>(
    terminal: &mut Terminal<B>,
    app: &mut App,
) -> io::Result<()> {
    while app.running {
        terminal.draw(|f| ui::draw(f, app))?;

        if event::poll(std::time::Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                app.clear_old_status();
                handle_input(app, key.code, key.modifiers);
            }
        }
    }
    Ok(())
}

fn handle_input(app: &mut App, key: KeyCode, modifiers: KeyModifiers) {
    // Handle modal input first
    if app.modal != ModalType::None {
        handle_modal_input(app, key, modifiers);
        return;
    }

    // Handle search mode
    if app.input_mode == InputMode::Search {
        handle_search_input(app, key);
        return;
    }

    // Handle editing mode
    if app.input_mode == InputMode::Editing {
        handle_editing_input(app, key);
        return;
    }

    // Global keys
    match key {
        KeyCode::Char('q') => {
            if modifiers.contains(KeyModifiers::CONTROL) || app.screen == Screen::Dashboard {
                app.running = false;
            } else {
                app.go_back();
            }
        }
        KeyCode::Char('?') => {
            app.modal = ModalType::Help;
        }
        KeyCode::Char('/') => {
            app.input_mode = InputMode::Search;
            app.search_query.clear();
        }
        KeyCode::Esc => {
            app.go_back();
        }
        _ => {
            // Screen-specific handling
            match app.screen {
                Screen::Dashboard => handle_dashboard_input(app, key),
                Screen::HackathonList => handle_hackathon_list_input(app, key),
                Screen::HackathonDetail => handle_hackathon_detail_input(app, key),
                _ => {}
            }
        }
    }
}

fn handle_dashboard_input(app: &mut App, key: KeyCode) {
    match key {
        KeyCode::Char('1') | KeyCode::Char('h') => {
            app.screen = Screen::HackathonList;
        }
        KeyCode::Char('2') => {
            if !app.hackathons.is_empty() {
                app.select_hackathon(0);
            }
        }
        KeyCode::Char('n') => {
            app.modal = ModalType::CreateHackathon;
            app.form = Some(app::FormState::new(vec![
                ("Name", ""),
                ("Description", ""),
                ("Theme", ""),
            ]));
            app.input_mode = InputMode::Editing;
        }
        KeyCode::Enter => {
            app.screen = Screen::HackathonList;
        }
        _ => {}
    }
}

fn handle_hackathon_list_input(app: &mut App, key: KeyCode) {
    let len = app.hackathons.len();
    match key {
        KeyCode::Up | KeyCode::Char('k') => {
            if app.hackathon_list_state > 0 {
                app.hackathon_list_state -= 1;
            }
        }
        KeyCode::Down | KeyCode::Char('j') => {
            if len > 0 && app.hackathon_list_state < len - 1 {
                app.hackathon_list_state += 1;
            }
        }
        KeyCode::Enter => {
            if len > 0 {
                app.select_hackathon(app.hackathon_list_state);
            }
        }
        KeyCode::Char('n') => {
            app.modal = ModalType::CreateHackathon;
            app.form = Some(app::FormState::new(vec![
                ("Name", ""),
                ("Description", ""),
                ("Theme", ""),
            ]));
            app.input_mode = InputMode::Editing;
        }
        KeyCode::Char('d') => {
            if len > 0 {
                app.modal = ModalType::DeleteConfirm;
            }
        }
        KeyCode::Char('e') => {
            if len > 0 {
                if let Some(hackathon) = app.hackathons.get(app.hackathon_list_state) {
                    app.modal = ModalType::EditHackathon;
                    app.form = Some(app::FormState::new(vec![
                        ("Name", &hackathon.name),
                        ("Description", &hackathon.description),
                        ("Theme", &hackathon.theme),
                    ]));
                    app.input_mode = InputMode::Editing;
                }
            }
        }
        _ => {}
    }
}

fn handle_hackathon_detail_input(app: &mut App, key: KeyCode) {
    match key {
        KeyCode::Tab => {
            app.next_tab();
        }
        KeyCode::BackTab => {
            app.prev_tab();
        }
        KeyCode::Char('1') => app.active_tab = HackathonTab::Overview,
        KeyCode::Char('2') => app.active_tab = HackathonTab::Participants,
        KeyCode::Char('3') => app.active_tab = HackathonTab::Teams,
        KeyCode::Char('4') => app.active_tab = HackathonTab::Projects,
        KeyCode::Char('5') => app.active_tab = HackathonTab::Judges,
        KeyCode::Char('6') => app.active_tab = HackathonTab::Judging,
        KeyCode::Char('7') => app.active_tab = HackathonTab::Sponsors,
        KeyCode::Char('8') => app.active_tab = HackathonTab::Prizes,
        KeyCode::Char('9') => app.active_tab = HackathonTab::Schedule,
        KeyCode::Char('0') => app.active_tab = HackathonTab::Analytics,
        _ => {
            // Tab-specific handling
            match app.active_tab {
                HackathonTab::Overview => handle_overview_input(app, key),
                HackathonTab::Participants => handle_participants_input(app, key),
                HackathonTab::Teams => handle_teams_input(app, key),
                HackathonTab::Projects => handle_projects_input(app, key),
                HackathonTab::Judges => handle_judges_input(app, key),
                HackathonTab::Judging => handle_judging_input(app, key),
                HackathonTab::Sponsors => handle_sponsors_input(app, key),
                HackathonTab::Prizes => handle_prizes_input(app, key),
                HackathonTab::Schedule => handle_schedule_input(app, key),
                HackathonTab::Analytics => handle_analytics_input(app, key),
            }
        }
    }
}

fn handle_overview_input(app: &mut App, key: KeyCode) {
    match key {
        KeyCode::Char('e') => {
            if let Some(data) = &app.active_hackathon {
                app.modal = ModalType::EditHackathon;
                app.form = Some(app::FormState::new(vec![
                    ("Name", &data.hackathon.name),
                    ("Description", &data.hackathon.description),
                    ("Theme", &data.hackathon.theme),
                ]));
                app.input_mode = InputMode::Editing;
            }
        }
        _ => {}
    }
}

fn handle_participants_input(app: &mut App, key: KeyCode) {
    let len = app.active_hackathon.as_ref().map(|d| d.participants.len()).unwrap_or(0);
    match key {
        KeyCode::Up | KeyCode::Char('k') => {
            if app.participant_list_state > 0 {
                app.participant_list_state -= 1;
            }
        }
        KeyCode::Down | KeyCode::Char('j') => {
            if len > 0 && app.participant_list_state < len - 1 {
                app.participant_list_state += 1;
            }
        }
        KeyCode::Char('n') => {
            app.modal = ModalType::CreateParticipant;
            app.form = Some(app::FormState::new(vec![
                ("Name", ""),
                ("Email", ""),
                ("Phone", ""),
                ("Skills (comma-separated)", ""),
            ]));
            app.input_mode = InputMode::Editing;
        }
        KeyCode::Char('e') => {
            if let Some(data) = &app.active_hackathon {
                if let Some(p) = data.participants.get(app.participant_list_state) {
                    app.modal = ModalType::EditParticipant;
                    app.form = Some(app::FormState::new(vec![
                        ("Name", &p.name),
                        ("Email", &p.email),
                        ("Phone", p.phone.as_deref().unwrap_or("")),
                        ("Skills (comma-separated)", &p.skills.join(", ")),
                    ]));
                    app.input_mode = InputMode::Editing;
                }
            }
        }
        KeyCode::Char('t') => {
            // Assign participant to team
            if let Some(data) = &app.active_hackathon {
                if !data.teams.is_empty() && len > 0 {
                    let team_names: Vec<String> = data.teams.iter()
                        .enumerate()
                        .map(|(i, t)| format!("{}: {}", i + 1, t.name))
                        .collect();
                    app.modal = ModalType::AssignToTeam;
                    app.form = Some(app::FormState::new(vec![
                        ("Team (enter number)", "1"),
                        ("Available teams", &team_names.join("\n")),
                    ]));
                    app.input_mode = InputMode::Editing;
                } else if data.teams.is_empty() {
                    app.set_status("Create a team first");
                }
            }
        }
        KeyCode::Char('c') => {
            // Check in participant
            app.check_in_participant(app.participant_list_state);
        }
        KeyCode::Char('d') => {
            if len > 0 {
                app.delete_participant(app.participant_list_state);
                if app.participant_list_state >= len - 1 && app.participant_list_state > 0 {
                    app.participant_list_state -= 1;
                }
            }
        }
        _ => {}
    }
}

fn handle_teams_input(app: &mut App, key: KeyCode) {
    let len = app.active_hackathon.as_ref().map(|d| d.teams.len()).unwrap_or(0);
    match key {
        KeyCode::Up | KeyCode::Char('k') => {
            if app.team_list_state > 0 {
                app.team_list_state -= 1;
            }
        }
        KeyCode::Down | KeyCode::Char('j') => {
            if len > 0 && app.team_list_state < len - 1 {
                app.team_list_state += 1;
            }
        }
        KeyCode::Char('n') => {
            app.modal = ModalType::CreateTeam;
            app.form = Some(app::FormState::new(vec![
                ("Team Name", ""),
            ]));
            app.input_mode = InputMode::Editing;
        }
        KeyCode::Char('e') => {
            if let Some(data) = &app.active_hackathon {
                if let Some(t) = data.teams.get(app.team_list_state) {
                    app.modal = ModalType::EditTeam;
                    app.form = Some(app::FormState::new(vec![
                        ("Team Name", &t.name),
                    ]));
                    app.input_mode = InputMode::Editing;
                }
            }
        }
        KeyCode::Char('d') => {
            if len > 0 {
                app.delete_team(app.team_list_state);
                if app.team_list_state >= len - 1 && app.team_list_state > 0 {
                    app.team_list_state -= 1;
                }
            }
        }
        _ => {}
    }
}

fn handle_projects_input(app: &mut App, key: KeyCode) {
    let len = app.active_hackathon.as_ref().map(|d| d.projects.len()).unwrap_or(0);
    match key {
        KeyCode::Up | KeyCode::Char('k') => {
            if app.project_list_state > 0 {
                app.project_list_state -= 1;
            }
        }
        KeyCode::Down | KeyCode::Char('j') => {
            if len > 0 && app.project_list_state < len - 1 {
                app.project_list_state += 1;
            }
        }
        KeyCode::Char('n') => {
            app.modal = ModalType::CreateProject;
            app.form = Some(app::FormState::new(vec![
                ("Project Name", ""),
                ("Description", ""),
                ("Repository URL", ""),
                ("Technologies (comma-separated)", ""),
            ]));
            app.input_mode = InputMode::Editing;
        }
        KeyCode::Char('e') => {
            if let Some(data) = &app.active_hackathon {
                if let Some(p) = data.projects.get(app.project_list_state) {
                    app.modal = ModalType::EditProject;
                    app.form = Some(app::FormState::new(vec![
                        ("Project Name", &p.name),
                        ("Description", &p.description),
                        ("Repository URL", p.repository_url.as_deref().unwrap_or("")),
                        ("Technologies (comma-separated)", &p.technologies.join(", ")),
                    ]));
                    app.input_mode = InputMode::Editing;
                }
            }
        }
        KeyCode::Char('s') => {
            // Submit project
            app.submit_project(app.project_list_state);
        }
        KeyCode::Char('d') => {
            if len > 0 {
                app.delete_project(app.project_list_state);
                if app.project_list_state >= len - 1 && app.project_list_state > 0 {
                    app.project_list_state -= 1;
                }
            }
        }
        _ => {}
    }
}

fn handle_judges_input(app: &mut App, key: KeyCode) {
    let len = app.active_hackathon.as_ref().map(|d| d.judges.len()).unwrap_or(0);
    match key {
        KeyCode::Up | KeyCode::Char('k') => {
            if app.judge_list_state > 0 {
                app.judge_list_state -= 1;
            }
        }
        KeyCode::Down | KeyCode::Char('j') => {
            if len > 0 && app.judge_list_state < len - 1 {
                app.judge_list_state += 1;
            }
        }
        KeyCode::Char('n') => {
            app.modal = ModalType::CreateJudge;
            app.form = Some(app::FormState::new(vec![
                ("Name", ""),
                ("Email", ""),
                ("Expertise (comma-separated)", ""),
            ]));
            app.input_mode = InputMode::Editing;
        }
        KeyCode::Char('e') => {
            if let Some(data) = &app.active_hackathon {
                if let Some(j) = data.judges.get(app.judge_list_state) {
                    app.modal = ModalType::EditJudge;
                    app.form = Some(app::FormState::new(vec![
                        ("Name", &j.name),
                        ("Email", &j.email),
                        ("Expertise (comma-separated)", &j.expertise.join(", ")),
                    ]));
                    app.input_mode = InputMode::Editing;
                }
            }
        }
        KeyCode::Char('a') => {
            // Assign project to judge
            if let Some(data) = &app.active_hackathon {
                if !data.projects.is_empty() && len > 0 {
                    let project_names: Vec<String> = data.projects.iter()
                        .enumerate()
                        .map(|(i, p)| format!("{}: {}", i + 1, p.name))
                        .collect();
                    app.modal = ModalType::AssignProjectToJudge;
                    app.form = Some(app::FormState::new(vec![
                        ("Project (enter number)", "1"),
                        ("Available projects", &project_names.join("\n")),
                    ]));
                    app.input_mode = InputMode::Editing;
                } else if data.projects.is_empty() {
                    app.set_status("Create a project first");
                }
            }
        }
        KeyCode::Char('d') => {
            if len > 0 {
                app.delete_judge(app.judge_list_state);
                if app.judge_list_state >= len - 1 && app.judge_list_state > 0 {
                    app.judge_list_state -= 1;
                }
            }
        }
        _ => {}
    }
}

fn handle_judging_input(app: &mut App, key: KeyCode) {
    let len = app.active_hackathon.as_ref().map(|d| d.projects.len()).unwrap_or(0);
    match key {
        KeyCode::Up | KeyCode::Char('k') => {
            if app.score_list_state > 0 {
                app.score_list_state -= 1;
            }
        }
        KeyCode::Down | KeyCode::Char('j') => {
            if len > 0 && app.score_list_state < len - 1 {
                app.score_list_state += 1;
            }
        }
        KeyCode::Enter | KeyCode::Char('s') => {
            // Open scoring modal - first select judge
            if let Some(data) = &app.active_hackathon {
                if data.judges.is_empty() {
                    app.set_status("Add a judge first");
                } else if let Some(project) = data.projects.get(app.score_list_state) {
                    app.selected_project_id = Some(project.id);
                    // Build form with judge selection first
                    let judge_names: Vec<String> = data.judges.iter()
                        .enumerate()
                        .map(|(i, j)| format!("{}: {}", i + 1, j.name))
                        .collect();
                    let mut form_fields: Vec<(&str, &str)> = vec![
                        ("Judge (enter number)", "1"),
                    ];
                    // Add judging criteria fields
                    let criteria_fields: Vec<(&str, &str)> = data.hackathon.judging_criteria
                        .iter()
                        .map(|c| (c.name.as_str(), "0"))
                        .collect();
                    form_fields.extend(criteria_fields);
                    form_fields.push(("Comments", ""));

                    let mut form = app::FormState::new(form_fields);
                    // Store available judges in form for reference
                    form.fields.push(("Available judges".to_string(), judge_names.join(" | ")));
                    app.form = Some(form);
                    app.modal = ModalType::ScoreEntry;
                    app.input_mode = InputMode::Editing;
                }
            }
        }
        _ => {}
    }
}

fn handle_sponsors_input(app: &mut App, key: KeyCode) {
    let len = app.active_hackathon.as_ref().map(|d| d.sponsors.len()).unwrap_or(0);
    match key {
        KeyCode::Up | KeyCode::Char('k') => {
            if app.sponsor_list_state > 0 {
                app.sponsor_list_state -= 1;
            }
        }
        KeyCode::Down | KeyCode::Char('j') => {
            if len > 0 && app.sponsor_list_state < len - 1 {
                app.sponsor_list_state += 1;
            }
        }
        KeyCode::Char('n') => {
            app.modal = ModalType::CreateSponsor;
            app.form = Some(app::FormState::new(vec![
                ("Company Name", ""),
                ("Contact Name", ""),
                ("Contact Email", ""),
                ("Tier (platinum/gold/silver/bronze)", "gold"),
                ("Contribution Amount", "0"),
            ]));
            app.input_mode = InputMode::Editing;
        }
        KeyCode::Char('e') => {
            if let Some(data) = &app.active_hackathon {
                if let Some(s) = data.sponsors.get(app.sponsor_list_state) {
                    let tier_str = match s.tier {
                        models::SponsorTier::Platinum => "platinum",
                        models::SponsorTier::Gold => "gold",
                        models::SponsorTier::Silver => "silver",
                        models::SponsorTier::Bronze => "bronze",
                    };
                    app.modal = ModalType::EditSponsor;
                    app.form = Some(app::FormState::new(vec![
                        ("Company Name", &s.company_name),
                        ("Contact Name", &s.contact_name),
                        ("Contact Email", &s.contact_email),
                        ("Tier (platinum/gold/silver/bronze)", tier_str),
                        ("Contribution Amount", &s.contribution_amount.to_string()),
                    ]));
                    app.input_mode = InputMode::Editing;
                }
            }
        }
        KeyCode::Char('d') => {
            if len > 0 {
                app.delete_sponsor(app.sponsor_list_state);
                if app.sponsor_list_state >= len - 1 && app.sponsor_list_state > 0 {
                    app.sponsor_list_state -= 1;
                }
            }
        }
        _ => {}
    }
}

fn handle_prizes_input(app: &mut App, key: KeyCode) {
    let len = app.active_hackathon.as_ref().map(|d| d.prizes.len()).unwrap_or(0);
    match key {
        KeyCode::Up | KeyCode::Char('k') => {
            if app.prize_list_state > 0 {
                app.prize_list_state -= 1;
            }
        }
        KeyCode::Down | KeyCode::Char('j') => {
            if len > 0 && app.prize_list_state < len - 1 {
                app.prize_list_state += 1;
            }
        }
        KeyCode::Char('n') => {
            app.modal = ModalType::CreatePrize;
            app.form = Some(app::FormState::new(vec![
                ("Prize Name", ""),
                ("Description", ""),
                ("Category (grand/track/special)", "grand"),
                ("Value", "0"),
            ]));
            app.input_mode = InputMode::Editing;
        }
        KeyCode::Char('e') => {
            if let Some(data) = &app.active_hackathon {
                if let Some(p) = data.prizes.get(app.prize_list_state) {
                    let cat_str = match p.category {
                        models::PrizeCategory::Grand => "grand",
                        models::PrizeCategory::TrackSpecific => "track",
                        models::PrizeCategory::Special => "special",
                    };
                    app.modal = ModalType::EditPrize;
                    app.form = Some(app::FormState::new(vec![
                        ("Prize Name", &p.name),
                        ("Description", &p.description),
                        ("Category (grand/track/special)", cat_str),
                        ("Value", &p.value.to_string()),
                    ]));
                    app.input_mode = InputMode::Editing;
                }
            }
        }
        KeyCode::Char('w') => {
            // Assign winner with team selection
            if let Some(data) = &app.active_hackathon {
                if len > 0 && !data.teams.is_empty() {
                    let team_names: Vec<String> = data.teams.iter()
                        .enumerate()
                        .map(|(i, t)| format!("{}: {}", i + 1, t.name))
                        .collect();
                    app.modal = ModalType::AssignWinner;
                    app.form = Some(app::FormState::new(vec![
                        ("Team (enter number)", "1"),
                        ("Available teams", &team_names.join("\n")),
                    ]));
                    app.input_mode = InputMode::Editing;
                } else if data.teams.is_empty() {
                    app.set_status("Create a team first");
                }
            }
        }
        KeyCode::Char('d') => {
            if len > 0 {
                app.delete_prize(app.prize_list_state);
                if app.prize_list_state >= len - 1 && app.prize_list_state > 0 {
                    app.prize_list_state -= 1;
                }
            }
        }
        _ => {}
    }
}

fn handle_schedule_input(app: &mut App, key: KeyCode) {
    let len = app.active_hackathon.as_ref().map(|d| d.schedule.len()).unwrap_or(0);
    match key {
        KeyCode::Up | KeyCode::Char('k') => {
            if app.schedule_list_state > 0 {
                app.schedule_list_state -= 1;
            }
        }
        KeyCode::Down | KeyCode::Char('j') => {
            if len > 0 && app.schedule_list_state < len - 1 {
                app.schedule_list_state += 1;
            }
        }
        KeyCode::Char('n') => {
            app.modal = ModalType::CreateEvent;
            app.form = Some(app::FormState::new(vec![
                ("Event Name", ""),
                ("Description", ""),
                ("Type (workshop/meal/ceremony/networking/hacking)", "workshop"),
                ("Location", ""),
                ("Speaker/Host", ""),
            ]));
            app.input_mode = InputMode::Editing;
        }
        KeyCode::Char('e') => {
            if let Some(data) = &app.active_hackathon {
                if let Some(e) = data.schedule.get(app.schedule_list_state) {
                    let type_str = match e.event_type {
                        models::EventType::Workshop => "workshop",
                        models::EventType::Meal => "meal",
                        models::EventType::Ceremony => "ceremony",
                        models::EventType::Networking => "networking",
                        models::EventType::Hacking => "hacking",
                    };
                    app.modal = ModalType::EditEvent;
                    app.form = Some(app::FormState::new(vec![
                        ("Event Name", &e.name),
                        ("Description", &e.description),
                        ("Type (workshop/meal/ceremony/networking/hacking)", type_str),
                        ("Location", &e.location),
                        ("Speaker/Host", e.speaker.as_deref().unwrap_or("")),
                    ]));
                    app.input_mode = InputMode::Editing;
                }
            }
        }
        KeyCode::Char('d') => {
            if len > 0 {
                app.delete_event(app.schedule_list_state);
                if app.schedule_list_state >= len - 1 && app.schedule_list_state > 0 {
                    app.schedule_list_state -= 1;
                }
            }
        }
        _ => {}
    }
}

fn handle_analytics_input(app: &mut App, key: KeyCode) {
    match key {
        KeyCode::Char('e') => {
            // Export to CSV
            if let Some(data) = &app.active_hackathon {
                match utils::export::export_hackathon_csv(data) {
                    Ok(path) => app.set_status(&format!("Exported to {}", path)),
                    Err(e) => app.set_status(&format!("Export error: {}", e)),
                }
            }
        }
        _ => {}
    }
}

fn handle_modal_input(app: &mut App, key: KeyCode, _modifiers: KeyModifiers) {
    match key {
        KeyCode::Esc => {
            app.modal = ModalType::None;
            app.form = None;
            app.input_mode = InputMode::Normal;
        }
        KeyCode::Enter => {
            // Submit form based on modal type
            match app.modal {
                ModalType::CreateHackathon => {
                    if let Some(form) = &app.form {
                        let name = form.get_value("Name").unwrap_or("").to_string();
                        let desc = form.get_value("Description").unwrap_or("").to_string();
                        let theme = form.get_value("Theme").unwrap_or("").to_string();
                        if !name.is_empty() {
                            app.create_hackathon(name, desc, theme);
                        }
                    }
                    app.modal = ModalType::None;
                    app.form = None;
                    app.input_mode = InputMode::Normal;
                }
                ModalType::EditHackathon => {
                    if let Some(form) = &app.form {
                        let name = form.get_value("Name").unwrap_or("").to_string();
                        let desc = form.get_value("Description").unwrap_or("").to_string();
                        let theme = form.get_value("Theme").unwrap_or("").to_string();

                        // Update active hackathon or selected hackathon in list
                        if let Some(data) = &mut app.active_hackathon {
                            data.hackathon.name = name;
                            data.hackathon.description = desc;
                            data.hackathon.theme = theme;
                            data.hackathon.updated_at = chrono::Utc::now();
                            app.save_active_hackathon();
                        } else if let Some(hackathon) = app.hackathons.get_mut(app.hackathon_list_state) {
                            hackathon.name = name;
                            hackathon.description = desc;
                            hackathon.theme = theme;
                            hackathon.updated_at = chrono::Utc::now();
                            let _ = app.store.save_hackathon(hackathon);
                            app.refresh_hackathons();
                        }
                    }
                    app.modal = ModalType::None;
                    app.form = None;
                    app.input_mode = InputMode::Normal;
                }
                ModalType::DeleteConfirm => {
                    app.delete_hackathon(app.hackathon_list_state);
                    app.modal = ModalType::None;
                    app.input_mode = InputMode::Normal;
                }
                ModalType::CreateParticipant => {
                    // Extract all values first to avoid borrow conflicts
                    let form_data = app.form.as_ref().map(|form| {
                        (
                            form.get_value("Name").unwrap_or("").to_string(),
                            form.get_value("Email").unwrap_or("").to_string(),
                            form.get_value("Phone").unwrap_or("").to_string(),
                            form.get_value("Skills (comma-separated)").unwrap_or("").to_string(),
                        )
                    });

                    if let Some((name, email, phone, skills)) = form_data {
                        if !name.is_empty() && !email.is_empty() {
                            app.add_participant(name, email);

                            // Add skills and phone if provided
                            if let Some(data) = &mut app.active_hackathon {
                                if let Some(p) = data.participants.last_mut() {
                                    if !phone.is_empty() {
                                        p.phone = Some(phone);
                                    }
                                    p.skills = skills.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
                                }
                                app.save_active_hackathon();
                            }
                        }
                    }
                    app.modal = ModalType::None;
                    app.form = None;
                    app.input_mode = InputMode::Normal;
                }
                ModalType::CreateTeam => {
                    if let Some(form) = &app.form {
                        let name = form.get_value("Team Name").unwrap_or("").to_string();
                        if !name.is_empty() {
                            app.add_team(name);
                        }
                    }
                    app.modal = ModalType::None;
                    app.form = None;
                    app.input_mode = InputMode::Normal;
                }
                ModalType::CreateProject => {
                    // Extract all values first to avoid borrow conflicts
                    let form_data = app.form.as_ref().map(|form| {
                        (
                            form.get_value("Project Name").unwrap_or("").to_string(),
                            form.get_value("Description").unwrap_or("").to_string(),
                            form.get_value("Repository URL").unwrap_or("").to_string(),
                            form.get_value("Technologies (comma-separated)").unwrap_or("").to_string(),
                        )
                    });

                    // Get first available team
                    let team_id = app.active_hackathon.as_ref()
                        .and_then(|d| d.teams.first())
                        .map(|t| t.id);

                    if let Some((name, desc, repo, tech)) = form_data {
                        if !name.is_empty() {
                            if let Some(team_id) = team_id {
                                app.add_project(name, desc, team_id);

                                // Add extra fields
                                if let Some(data) = &mut app.active_hackathon {
                                    if let Some(p) = data.projects.last_mut() {
                                        if !repo.is_empty() {
                                            p.repository_url = Some(repo);
                                        }
                                        p.technologies = tech.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
                                    }
                                    app.save_active_hackathon();
                                }
                            } else {
                                app.set_status("Create a team first");
                            }
                        }
                    }
                    app.modal = ModalType::None;
                    app.form = None;
                    app.input_mode = InputMode::Normal;
                }
                ModalType::CreateJudge => {
                    // Extract all values first to avoid borrow conflicts
                    let form_data = app.form.as_ref().map(|form| {
                        (
                            form.get_value("Name").unwrap_or("").to_string(),
                            form.get_value("Email").unwrap_or("").to_string(),
                            form.get_value("Expertise (comma-separated)").unwrap_or("").to_string(),
                        )
                    });

                    if let Some((name, email, expertise)) = form_data {
                        if !name.is_empty() && !email.is_empty() {
                            app.add_judge(name, email);

                            // Add expertise
                            if let Some(data) = &mut app.active_hackathon {
                                if let Some(j) = data.judges.last_mut() {
                                    j.expertise = expertise.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
                                }
                                app.save_active_hackathon();
                            }
                        }
                    }
                    app.modal = ModalType::None;
                    app.form = None;
                    app.input_mode = InputMode::Normal;
                }
                ModalType::CreateSponsor => {
                    // Extract all values first to avoid borrow conflicts
                    let form_data = app.form.as_ref().map(|form| {
                        let tier_str = form.get_value("Tier (platinum/gold/silver/bronze)").unwrap_or("gold").to_string();
                        let tier = match tier_str.to_lowercase().as_str() {
                            "platinum" => models::SponsorTier::Platinum,
                            "silver" => models::SponsorTier::Silver,
                            "bronze" => models::SponsorTier::Bronze,
                            _ => models::SponsorTier::Gold,
                        };
                        (
                            form.get_value("Company Name").unwrap_or("").to_string(),
                            form.get_value("Contact Name").unwrap_or("").to_string(),
                            form.get_value("Contact Email").unwrap_or("").to_string(),
                            tier,
                            form.get_value("Contribution Amount").unwrap_or("0").to_string(),
                        )
                    });

                    if let Some((company, contact, email, tier, amount_str)) = form_data {
                        if !company.is_empty() {
                            app.add_sponsor(company, contact, email, tier);

                            // Add contribution amount
                            if let Some(data) = &mut app.active_hackathon {
                                if let Some(s) = data.sponsors.last_mut() {
                                    s.contribution_amount = amount_str.parse().unwrap_or(0.0);
                                }
                                app.save_active_hackathon();
                            }
                        }
                    }
                    app.modal = ModalType::None;
                    app.form = None;
                    app.input_mode = InputMode::Normal;
                }
                ModalType::CreatePrize => {
                    if let Some(form) = &app.form {
                        let name = form.get_value("Prize Name").unwrap_or("").to_string();
                        let desc = form.get_value("Description").unwrap_or("").to_string();
                        let cat_str = form.get_value("Category (grand/track/special)").unwrap_or("grand");
                        let category = match cat_str.to_lowercase().as_str() {
                            "track" => models::PrizeCategory::TrackSpecific,
                            "special" => models::PrizeCategory::Special,
                            _ => models::PrizeCategory::Grand,
                        };
                        let value: f64 = form.get_value("Value").unwrap_or("0").parse().unwrap_or(0.0);

                        if !name.is_empty() {
                            app.add_prize(name, desc, category, value);
                        }
                    }
                    app.modal = ModalType::None;
                    app.form = None;
                    app.input_mode = InputMode::Normal;
                }
                ModalType::CreateEvent => {
                    if let Some(form) = &app.form {
                        let name = form.get_value("Event Name").unwrap_or("").to_string();
                        let desc = form.get_value("Description").unwrap_or("").to_string();
                        let type_str = form.get_value("Type (workshop/meal/ceremony/networking/hacking)").unwrap_or("workshop");
                        let event_type = match type_str.to_lowercase().as_str() {
                            "meal" => models::EventType::Meal,
                            "ceremony" => models::EventType::Ceremony,
                            "networking" => models::EventType::Networking,
                            "hacking" => models::EventType::Hacking,
                            _ => models::EventType::Workshop,
                        };
                        let location = form.get_value("Location").unwrap_or("").to_string();
                        let speaker = form.get_value("Speaker/Host").map(|s| s.to_string()).filter(|s| !s.is_empty());

                        if !name.is_empty() {
                            let now = chrono::Utc::now();
                            let mut event = models::ScheduleEvent::new(
                                name, desc, event_type, now, now + chrono::Duration::hours(1), location
                            );
                            event.speaker = speaker;
                            app.add_event(event);
                        }
                    }
                    app.modal = ModalType::None;
                    app.form = None;
                    app.input_mode = InputMode::Normal;
                }
                ModalType::ScoreEntry => {
                    if let (Some(form), Some(project_id)) = (&app.form, app.selected_project_id) {
                        // Get selected judge from form
                        let judge_index: usize = form.get_value("Judge (enter number)")
                            .and_then(|s| s.parse::<usize>().ok())
                            .map(|n| n.saturating_sub(1))
                            .unwrap_or(0);

                        let judge_id = app.active_hackathon.as_ref()
                            .and_then(|d| d.judges.get(judge_index))
                            .map(|j| j.id);

                        if let Some(judge_id) = judge_id {
                            let mut score = models::Score::new(judge_id, project_id);

                            if let Some(data) = &app.active_hackathon {
                                for criterion in &data.hackathon.judging_criteria {
                                    if let Some(value) = form.get_value(&criterion.name) {
                                        let score_value: u32 = value.parse().unwrap_or(0);
                                        score.set_criteria_score(criterion.id, score_value);
                                    }
                                }
                            }

                            if let Some(comments) = form.get_value("Comments") {
                                score.comments = comments.to_string();
                            }

                            app.add_score(score);
                            app.set_status("Score saved");
                        } else {
                            app.set_status("Invalid judge selection");
                        }
                    }
                    app.modal = ModalType::None;
                    app.form = None;
                    app.selected_project_id = None;
                    app.input_mode = InputMode::Normal;
                }
                ModalType::AssignWinner => {
                    // Get selected team from form
                    if let Some(form) = &app.form {
                        let team_index: usize = form.get_value("Team (enter number)")
                            .and_then(|s| s.parse::<usize>().ok())
                            .map(|n| n.saturating_sub(1))
                            .unwrap_or(0);

                        if let Some(data) = &app.active_hackathon {
                            if let Some(team) = data.teams.get(team_index) {
                                let team_id = team.id;
                                app.assign_prize_winner(app.prize_list_state, team_id);
                                app.set_status("Winner assigned");
                            } else {
                                app.set_status("Invalid team selection");
                            }
                        }
                    }
                    app.modal = ModalType::None;
                    app.form = None;
                    app.input_mode = InputMode::Normal;
                }
                ModalType::AssignToTeam => {
                    // Assign participant to team
                    if let Some(form) = &app.form {
                        let team_index: usize = form.get_value("Team (enter number)")
                            .and_then(|s| s.parse::<usize>().ok())
                            .map(|n| n.saturating_sub(1))
                            .unwrap_or(0);

                        let participant_index = app.participant_list_state;
                        app.add_participant_to_team(participant_index, team_index);
                        app.set_status("Participant assigned to team");
                    }
                    app.modal = ModalType::None;
                    app.form = None;
                    app.input_mode = InputMode::Normal;
                }
                ModalType::AssignProjectToJudge => {
                    // Assign project to judge
                    if let Some(form) = &app.form {
                        let project_index: usize = form.get_value("Project (enter number)")
                            .and_then(|s| s.parse::<usize>().ok())
                            .map(|n| n.saturating_sub(1))
                            .unwrap_or(0);

                        if let Some(data) = &app.active_hackathon {
                            if let Some(project) = data.projects.get(project_index) {
                                let project_id = project.id;
                                app.assign_project_to_judge(app.judge_list_state, project_id);
                                app.set_status("Project assigned to judge");
                            } else {
                                app.set_status("Invalid project selection");
                            }
                        }
                    }
                    app.modal = ModalType::None;
                    app.form = None;
                    app.input_mode = InputMode::Normal;
                }
                ModalType::EditParticipant => {
                    if let Some(form) = &app.form {
                        let name = form.get_value("Name").unwrap_or("").to_string();
                        let email = form.get_value("Email").unwrap_or("").to_string();
                        let phone = form.get_value("Phone").map(|s| s.to_string()).filter(|s| !s.is_empty());
                        let skills: Vec<String> = form.get_value("Skills (comma-separated)")
                            .unwrap_or("")
                            .split(',')
                            .map(|s| s.trim().to_string())
                            .filter(|s| !s.is_empty())
                            .collect();

                        if !name.is_empty() && !email.is_empty() {
                            app.update_participant(app.participant_list_state, name, email, phone, skills);
                            app.set_status("Participant updated");
                        }
                    }
                    app.modal = ModalType::None;
                    app.form = None;
                    app.input_mode = InputMode::Normal;
                }
                ModalType::EditTeam => {
                    if let Some(form) = &app.form {
                        let name = form.get_value("Team Name").unwrap_or("").to_string();
                        if !name.is_empty() {
                            app.update_team(app.team_list_state, name);
                            app.set_status("Team updated");
                        }
                    }
                    app.modal = ModalType::None;
                    app.form = None;
                    app.input_mode = InputMode::Normal;
                }
                ModalType::EditProject => {
                    if let Some(form) = &app.form {
                        let name = form.get_value("Project Name").unwrap_or("").to_string();
                        let description = form.get_value("Description").unwrap_or("").to_string();
                        let repo = form.get_value("Repository URL").map(|s| s.to_string()).filter(|s| !s.is_empty());
                        let technologies: Vec<String> = form.get_value("Technologies (comma-separated)")
                            .unwrap_or("")
                            .split(',')
                            .map(|s| s.trim().to_string())
                            .filter(|s| !s.is_empty())
                            .collect();

                        if !name.is_empty() {
                            app.update_project(app.project_list_state, name, description, repo, technologies);
                            app.set_status("Project updated");
                        }
                    }
                    app.modal = ModalType::None;
                    app.form = None;
                    app.input_mode = InputMode::Normal;
                }
                ModalType::EditJudge => {
                    if let Some(form) = &app.form {
                        let name = form.get_value("Name").unwrap_or("").to_string();
                        let email = form.get_value("Email").unwrap_or("").to_string();
                        let expertise: Vec<String> = form.get_value("Expertise (comma-separated)")
                            .unwrap_or("")
                            .split(',')
                            .map(|s| s.trim().to_string())
                            .filter(|s| !s.is_empty())
                            .collect();

                        if !name.is_empty() && !email.is_empty() {
                            app.update_judge(app.judge_list_state, name, email, expertise);
                            app.set_status("Judge updated");
                        }
                    }
                    app.modal = ModalType::None;
                    app.form = None;
                    app.input_mode = InputMode::Normal;
                }
                ModalType::EditSponsor => {
                    if let Some(form) = &app.form {
                        let company = form.get_value("Company Name").unwrap_or("").to_string();
                        let contact = form.get_value("Contact Name").unwrap_or("").to_string();
                        let email = form.get_value("Contact Email").unwrap_or("").to_string();
                        let tier_str = form.get_value("Tier (platinum/gold/silver/bronze)").unwrap_or("gold");
                        let tier = match tier_str.to_lowercase().as_str() {
                            "platinum" => models::SponsorTier::Platinum,
                            "silver" => models::SponsorTier::Silver,
                            "bronze" => models::SponsorTier::Bronze,
                            _ => models::SponsorTier::Gold,
                        };
                        let amount: f64 = form.get_value("Contribution Amount").unwrap_or("0").parse().unwrap_or(0.0);

                        if !company.is_empty() {
                            app.update_sponsor(app.sponsor_list_state, company, contact, email, tier, amount);
                            app.set_status("Sponsor updated");
                        }
                    }
                    app.modal = ModalType::None;
                    app.form = None;
                    app.input_mode = InputMode::Normal;
                }
                ModalType::EditPrize => {
                    if let Some(form) = &app.form {
                        let name = form.get_value("Prize Name").unwrap_or("").to_string();
                        let description = form.get_value("Description").unwrap_or("").to_string();
                        let cat_str = form.get_value("Category (grand/track/special)").unwrap_or("grand");
                        let category = match cat_str.to_lowercase().as_str() {
                            "track" => models::PrizeCategory::TrackSpecific,
                            "special" => models::PrizeCategory::Special,
                            _ => models::PrizeCategory::Grand,
                        };
                        let value: f64 = form.get_value("Value").unwrap_or("0").parse().unwrap_or(0.0);

                        if !name.is_empty() {
                            app.update_prize(app.prize_list_state, name, description, category, value);
                            app.set_status("Prize updated");
                        }
                    }
                    app.modal = ModalType::None;
                    app.form = None;
                    app.input_mode = InputMode::Normal;
                }
                ModalType::EditEvent => {
                    if let Some(form) = &app.form {
                        let name = form.get_value("Event Name").unwrap_or("").to_string();
                        let description = form.get_value("Description").unwrap_or("").to_string();
                        let type_str = form.get_value("Type (workshop/meal/ceremony/networking/hacking)").unwrap_or("workshop");
                        let event_type = match type_str.to_lowercase().as_str() {
                            "meal" => models::EventType::Meal,
                            "ceremony" => models::EventType::Ceremony,
                            "networking" => models::EventType::Networking,
                            "hacking" => models::EventType::Hacking,
                            _ => models::EventType::Workshop,
                        };
                        let location = form.get_value("Location").unwrap_or("").to_string();
                        let speaker = form.get_value("Speaker/Host").map(|s| s.to_string()).filter(|s| !s.is_empty());

                        if !name.is_empty() {
                            app.update_event(app.schedule_list_state, name, description, event_type, location, speaker);
                            app.set_status("Event updated");
                        }
                    }
                    app.modal = ModalType::None;
                    app.form = None;
                    app.input_mode = InputMode::Normal;
                }
                ModalType::Help => {
                    app.modal = ModalType::None;
                    app.input_mode = InputMode::Normal;
                }
                ModalType::None => {}
            }
        }
        KeyCode::Tab => {
            if let Some(form) = &mut app.form {
                form.next_field();
            }
        }
        KeyCode::BackTab => {
            if let Some(form) = &mut app.form {
                form.prev_field();
            }
        }
        KeyCode::Char('y') if app.modal == ModalType::DeleteConfirm => {
            app.delete_hackathon(app.hackathon_list_state);
            app.modal = ModalType::None;
            app.input_mode = InputMode::Normal;
        }
        KeyCode::Char('n') if app.modal == ModalType::DeleteConfirm => {
            app.modal = ModalType::None;
            app.input_mode = InputMode::Normal;
        }
        _ => {
            // Handle text input for form fields
            if let Some(form) = &mut app.form {
                match key {
                    KeyCode::Char(c) => form.insert_char(c),
                    KeyCode::Backspace => form.delete_char(),
                    KeyCode::Left => form.move_cursor_left(),
                    KeyCode::Right => form.move_cursor_right(),
                    _ => {}
                }
            }
        }
    }
}

fn handle_search_input(app: &mut App, key: KeyCode) {
    match key {
        KeyCode::Esc => {
            app.input_mode = InputMode::Normal;
            app.search_query.clear();
        }
        KeyCode::Enter => {
            app.input_mode = InputMode::Normal;
            // Search is applied via search_query
        }
        KeyCode::Char(c) => {
            app.search_query.push(c);
        }
        KeyCode::Backspace => {
            app.search_query.pop();
        }
        _ => {}
    }
}

fn handle_editing_input(app: &mut App, key: KeyCode) {
    if let Some(form) = &mut app.form {
        match key {
            KeyCode::Esc => {
                app.input_mode = InputMode::Normal;
                app.form = None;
                app.modal = ModalType::None;
            }
            KeyCode::Tab => form.next_field(),
            KeyCode::BackTab => form.prev_field(),
            KeyCode::Char(c) => form.insert_char(c),
            KeyCode::Backspace => form.delete_char(),
            KeyCode::Left => form.move_cursor_left(),
            KeyCode::Right => form.move_cursor_right(),
            _ => {}
        }
    }
}
