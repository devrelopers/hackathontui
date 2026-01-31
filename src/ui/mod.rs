pub mod components;
pub mod dashboard;
pub mod hackathons;
pub mod participants;
pub mod teams;
pub mod projects;
pub mod judges;
pub mod judging;
pub mod sponsors;
pub mod prizes;
pub mod schedule;
pub mod analytics;

use crate::app::{App, HackathonTab, InputMode, ModalType, Screen};
use components::{modal, form};
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

pub fn draw(f: &mut Frame, app: &mut App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),  // Header
            Constraint::Min(0),     // Main content
            Constraint::Length(3),  // Footer/status
        ])
        .split(f.area());

    draw_header(f, chunks[0], app);
    draw_main(f, chunks[1], app);
    draw_footer(f, chunks[2], app);

    // Draw modal overlay if active
    if app.modal != ModalType::None {
        draw_modal(f, app);
    }
}

fn draw_header(f: &mut Frame, area: Rect, app: &App) {
    let title = match app.screen {
        Screen::Dashboard => " Hackathon TUI - Dashboard ",
        Screen::HackathonList => " Hackathon TUI - All Hackathons ",
        Screen::HackathonDetail => {
            if app.active_hackathon.is_some() {
                " Hackathon TUI - Hackathon Detail "
            } else {
                " Hackathon TUI "
            }
        }
        _ => " Hackathon TUI ",
    };

    let header_text = if let Some(data) = &app.active_hackathon {
        if app.screen == Screen::HackathonDetail {
            format!(" {} ", data.hackathon.name)
        } else {
            title.to_string()
        }
    } else {
        title.to_string()
    };

    let block = Block::default()
        .borders(Borders::ALL)
        .title(header_text)
        .title_alignment(Alignment::Center)
        .border_style(Style::default().fg(Color::Cyan));

    let help_hint = Paragraph::new("[?] Help")
        .style(Style::default().fg(Color::DarkGray))
        .alignment(Alignment::Right)
        .block(block);

    f.render_widget(help_hint, area);
}

fn draw_main(f: &mut Frame, area: Rect, app: &mut App) {
    match app.screen {
        Screen::Dashboard => dashboard::draw(f, area, app),
        Screen::HackathonList => hackathons::draw(f, area, app),
        Screen::HackathonDetail => {
            // Draw tabs and content
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Length(2),  // Tabs
                    Constraint::Min(0),     // Content
                ])
                .split(area);

            components::tabs::render_tabs(f, chunks[0], app.active_tab);

            match app.active_tab {
                HackathonTab::Overview => hackathons::draw_overview(f, chunks[1], app),
                HackathonTab::Participants => participants::draw(f, chunks[1], app),
                HackathonTab::Teams => teams::draw(f, chunks[1], app),
                HackathonTab::Projects => projects::draw(f, chunks[1], app),
                HackathonTab::Judges => judges::draw(f, chunks[1], app),
                HackathonTab::Judging => judging::draw(f, chunks[1], app),
                HackathonTab::Sponsors => sponsors::draw(f, chunks[1], app),
                HackathonTab::Prizes => prizes::draw(f, chunks[1], app),
                HackathonTab::Schedule => schedule::draw(f, chunks[1], app),
                HackathonTab::Analytics => analytics::draw(f, chunks[1], app),
            }
        }
        _ => {}
    }
}

fn draw_footer(f: &mut Frame, area: Rect, app: &App) {
    let mode_text = match app.input_mode {
        InputMode::Normal => "NORMAL",
        InputMode::Editing => "EDITING",
        InputMode::Search => "SEARCH",
    };

    let mode_style = match app.input_mode {
        InputMode::Normal => Style::default().fg(Color::Green),
        InputMode::Editing => Style::default().fg(Color::Yellow),
        InputMode::Search => Style::default().fg(Color::Cyan),
    };

    let search_display = if app.input_mode == InputMode::Search {
        format!(" /{}", app.search_query)
    } else if !app.search_query.is_empty() {
        format!(" [{}]", app.search_query)
    } else {
        String::new()
    };

    let status = app.status_message.as_ref().map(|(m, _)| m.as_str()).unwrap_or("");

    let hints = match app.screen {
        Screen::Dashboard => "[h]ackathons  [n]ew  [q]uit",
        Screen::HackathonList => "[n]ew  [e]dit  [d]elete  [Enter]select  [q]back",
        Screen::HackathonDetail => "[Tab]switch  [n]ew  [e]dit  [d]elete  [q]back",
        _ => "[q]back",
    };

    let footer_text = Line::from(vec![
        Span::styled(format!(" {} ", mode_text), mode_style.add_modifier(Modifier::BOLD)),
        Span::raw(search_display),
        Span::raw("  "),
        Span::styled(status, Style::default().fg(Color::Yellow)),
        Span::raw("  "),
        Span::styled(hints, Style::default().fg(Color::DarkGray)),
    ]);

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::DarkGray));

    let paragraph = Paragraph::new(footer_text).block(block);
    f.render_widget(paragraph, area);
}

fn draw_modal(f: &mut Frame, app: &App) {
    match app.modal {
        ModalType::Help => {
            modal::render_help_modal(f, f.area());
        }
        ModalType::DeleteConfirm => {
            modal::render_confirm_modal(f, f.area(), "Are you sure you want to delete this item?");
        }
        ModalType::CreateHackathon | ModalType::EditHackathon => {
            if let Some(form_state) = &app.form {
                let area = modal::centered_rect(60, 50, f.area());
                f.render_widget(ratatui::widgets::Clear, area);
                let title = if app.modal == ModalType::CreateHackathon {
                    "Create Hackathon"
                } else {
                    "Edit Hackathon"
                };
                form::render_form(f, area, title, form_state);
            }
        }
        ModalType::CreateParticipant => {
            if let Some(form_state) = &app.form {
                let area = modal::centered_rect(60, 60, f.area());
                f.render_widget(ratatui::widgets::Clear, area);
                form::render_form(f, area, "Add Participant", form_state);
            }
        }
        ModalType::EditParticipant => {
            if let Some(form_state) = &app.form {
                let area = modal::centered_rect(60, 60, f.area());
                f.render_widget(ratatui::widgets::Clear, area);
                form::render_form(f, area, "Edit Participant", form_state);
            }
        }
        ModalType::CreateTeam => {
            if let Some(form_state) = &app.form {
                let area = modal::centered_rect(50, 30, f.area());
                f.render_widget(ratatui::widgets::Clear, area);
                form::render_form(f, area, "Create Team", form_state);
            }
        }
        ModalType::EditTeam => {
            if let Some(form_state) = &app.form {
                let area = modal::centered_rect(50, 30, f.area());
                f.render_widget(ratatui::widgets::Clear, area);
                form::render_form(f, area, "Edit Team", form_state);
            }
        }
        ModalType::CreateProject => {
            if let Some(form_state) = &app.form {
                let area = modal::centered_rect(60, 60, f.area());
                f.render_widget(ratatui::widgets::Clear, area);
                form::render_form(f, area, "Create Project", form_state);
            }
        }
        ModalType::EditProject => {
            if let Some(form_state) = &app.form {
                let area = modal::centered_rect(60, 60, f.area());
                f.render_widget(ratatui::widgets::Clear, area);
                form::render_form(f, area, "Edit Project", form_state);
            }
        }
        ModalType::CreateJudge => {
            if let Some(form_state) = &app.form {
                let area = modal::centered_rect(60, 50, f.area());
                f.render_widget(ratatui::widgets::Clear, area);
                form::render_form(f, area, "Add Judge", form_state);
            }
        }
        ModalType::EditJudge => {
            if let Some(form_state) = &app.form {
                let area = modal::centered_rect(60, 50, f.area());
                f.render_widget(ratatui::widgets::Clear, area);
                form::render_form(f, area, "Edit Judge", form_state);
            }
        }
        ModalType::CreateSponsor => {
            if let Some(form_state) = &app.form {
                let area = modal::centered_rect(60, 65, f.area());
                f.render_widget(ratatui::widgets::Clear, area);
                form::render_form(f, area, "Add Sponsor", form_state);
            }
        }
        ModalType::EditSponsor => {
            if let Some(form_state) = &app.form {
                let area = modal::centered_rect(60, 65, f.area());
                f.render_widget(ratatui::widgets::Clear, area);
                form::render_form(f, area, "Edit Sponsor", form_state);
            }
        }
        ModalType::CreatePrize => {
            if let Some(form_state) = &app.form {
                let area = modal::centered_rect(60, 55, f.area());
                f.render_widget(ratatui::widgets::Clear, area);
                form::render_form(f, area, "Add Prize", form_state);
            }
        }
        ModalType::EditPrize => {
            if let Some(form_state) = &app.form {
                let area = modal::centered_rect(60, 55, f.area());
                f.render_widget(ratatui::widgets::Clear, area);
                form::render_form(f, area, "Edit Prize", form_state);
            }
        }
        ModalType::CreateEvent => {
            if let Some(form_state) = &app.form {
                let area = modal::centered_rect(60, 65, f.area());
                f.render_widget(ratatui::widgets::Clear, area);
                form::render_form(f, area, "Add Event", form_state);
            }
        }
        ModalType::EditEvent => {
            if let Some(form_state) = &app.form {
                let area = modal::centered_rect(60, 65, f.area());
                f.render_widget(ratatui::widgets::Clear, area);
                form::render_form(f, area, "Edit Event", form_state);
            }
        }
        ModalType::ScoreEntry => {
            if let Some(form_state) = &app.form {
                let area = modal::centered_rect(60, 80, f.area());
                f.render_widget(ratatui::widgets::Clear, area);
                form::render_form(f, area, "Enter Scores", form_state);
            }
        }
        ModalType::AssignWinner => {
            if let Some(form_state) = &app.form {
                let area = modal::centered_rect(60, 50, f.area());
                f.render_widget(ratatui::widgets::Clear, area);
                form::render_form(f, area, "Assign Prize Winner", form_state);
            }
        }
        ModalType::AssignToTeam => {
            if let Some(form_state) = &app.form {
                let area = modal::centered_rect(60, 50, f.area());
                f.render_widget(ratatui::widgets::Clear, area);
                form::render_form(f, area, "Assign to Team", form_state);
            }
        }
        ModalType::AssignProjectToJudge => {
            if let Some(form_state) = &app.form {
                let area = modal::centered_rect(60, 50, f.area());
                f.render_widget(ratatui::widgets::Clear, area);
                form::render_form(f, area, "Assign Project to Judge", form_state);
            }
        }
        ModalType::None => {}
    }
}
