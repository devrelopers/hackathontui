use crate::app::App;
use crate::models::ProjectStatus;
use crate::ui::components::table::render_simple_table;
use ratatui::{
    layout::{Alignment, Rect},
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

pub fn draw(f: &mut Frame, area: Rect, app: &App) {
    let Some(data) = &app.active_hackathon else {
        return;
    };

    if data.projects.is_empty() {
        let block = Block::default()
            .borders(Borders::ALL)
            .title(" Projects ")
            .border_style(Style::default().fg(Color::Cyan));

        let text = Paragraph::new(vec![
            Line::from(""),
            Line::from(Span::styled(
                "No projects yet",
                Style::default().fg(Color::DarkGray),
            )),
            Line::from(""),
            Line::from(Span::styled(
                "Press [n] to create a project",
                Style::default().fg(Color::Yellow),
            )),
        ])
        .block(block)
        .alignment(Alignment::Center);

        f.render_widget(text, area);
        return;
    }

    let rows: Vec<Vec<String>> = data
        .projects
        .iter()
        .map(|p| {
            let team_name = data.teams
                .iter()
                .find(|t| t.id == p.team_id)
                .map(|t| t.name.clone())
                .unwrap_or_else(|| "-".to_string());

            let status_str = match p.status {
                ProjectStatus::Draft => "Draft",
                ProjectStatus::Submitted => "Submitted",
                ProjectStatus::Disqualified => "Disqualified",
            };

            let submitted_time = p.submission_time
                .map(|t| t.format("%m-%d %H:%M").to_string())
                .unwrap_or_else(|| "-".to_string());

            vec![
                p.name.clone(),
                team_name,
                status_str.to_string(),
                p.technologies.join(", "),
                submitted_time,
            ]
        })
        .collect();

    let submitted = data.projects.iter().filter(|p| p.status == ProjectStatus::Submitted).count();

    render_simple_table(
        f,
        area,
        &format!(" Projects ({} / {} submitted) [s]ubmit ", submitted, data.projects.len()),
        vec!["Name", "Team", "Status", "Technologies", "Submitted"],
        rows,
        app.project_list_state,
    );
}
