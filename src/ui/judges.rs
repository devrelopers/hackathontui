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

    if data.judges.is_empty() {
        let block = Block::default()
            .borders(Borders::ALL)
            .title(" Judges ")
            .border_style(Style::default().fg(Color::Cyan));

        let text = Paragraph::new(vec![
            Line::from(""),
            Line::from(Span::styled(
                "No judges yet",
                Style::default().fg(Color::DarkGray),
            )),
            Line::from(""),
            Line::from(Span::styled(
                "Press [n] to add a judge",
                Style::default().fg(Color::Yellow),
            )),
        ])
        .block(block)
        .alignment(Alignment::Center);

        f.render_widget(text, area);
        return;
    }

    let rows: Vec<Vec<String>> = data
        .judges
        .iter()
        .map(|j| {
            let assigned_projects: Vec<String> = j.assigned_project_ids
                .iter()
                .filter_map(|pid| data.projects.iter().find(|p| &p.id == pid))
                .map(|p| p.name.clone())
                .collect();

            let scores_given = data.scores
                .iter()
                .filter(|s| s.judge_id == j.id)
                .count();

            vec![
                j.name.clone(),
                j.email.clone(),
                j.expertise.join(", "),
                j.assigned_project_ids.len().to_string(),
                scores_given.to_string(),
            ]
        })
        .collect();

    render_simple_table(
        f,
        area,
        &format!(" Judges ({}) ", data.judges.len()),
        vec!["Name", "Email", "Expertise", "Assigned", "Scores Given"],
        rows,
        app.judge_list_state,
    );
}
