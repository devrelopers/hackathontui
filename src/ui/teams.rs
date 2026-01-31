use crate::app::App;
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

    if data.teams.is_empty() {
        let block = Block::default()
            .borders(Borders::ALL)
            .title(" Teams ")
            .border_style(Style::default().fg(Color::Cyan));

        let text = Paragraph::new(vec![
            Line::from(""),
            Line::from(Span::styled(
                "No teams yet",
                Style::default().fg(Color::DarkGray),
            )),
            Line::from(""),
            Line::from(Span::styled(
                "Press [n] to create a team",
                Style::default().fg(Color::Yellow),
            )),
        ])
        .block(block)
        .alignment(Alignment::Center);

        f.render_widget(text, area);
        return;
    }

    let rows: Vec<Vec<String>> = data
        .teams
        .iter()
        .map(|t| {
            let member_names: Vec<String> = t.member_ids
                .iter()
                .filter_map(|mid| data.participants.iter().find(|p| &p.id == mid))
                .map(|p| p.name.clone())
                .collect();

            let project_name = t.project_id
                .and_then(|pid| data.projects.iter().find(|p| p.id == pid))
                .map(|p| p.name.clone())
                .unwrap_or_else(|| "-".to_string());

            vec![
                t.name.clone(),
                t.member_count().to_string(),
                member_names.join(", "),
                project_name,
                t.created_at.format("%Y-%m-%d %H:%M").to_string(),
            ]
        })
        .collect();

    render_simple_table(
        f,
        area,
        &format!(" Teams ({}) ", data.teams.len()),
        vec!["Name", "Size", "Members", "Project", "Created"],
        rows,
        app.team_list_state,
    );
}
