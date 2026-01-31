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

    if data.prizes.is_empty() {
        let block = Block::default()
            .borders(Borders::ALL)
            .title(" Prizes ")
            .border_style(Style::default().fg(Color::Cyan));

        let text = Paragraph::new(vec![
            Line::from(""),
            Line::from(Span::styled(
                "No prizes yet",
                Style::default().fg(Color::DarkGray),
            )),
            Line::from(""),
            Line::from(Span::styled(
                "Press [n] to add a prize",
                Style::default().fg(Color::Yellow),
            )),
        ])
        .block(block)
        .alignment(Alignment::Center);

        f.render_widget(text, area);
        return;
    }

    let rows: Vec<Vec<String>> = data
        .prizes
        .iter()
        .map(|p| {
            let sponsor = p.sponsor_id
                .and_then(|sid| data.sponsors.iter().find(|s| s.id == sid))
                .map(|s| s.company_name.clone())
                .unwrap_or_else(|| "-".to_string());

            let winner = p.winner_team_id
                .and_then(|tid| data.teams.iter().find(|t| t.id == tid))
                .map(|t| t.name.clone())
                .unwrap_or_else(|| "-".to_string());

            vec![
                p.name.clone(),
                p.category.to_string(),
                format!("${:.0}", p.value),
                sponsor,
                winner,
            ]
        })
        .collect();

    let total: f64 = data.prizes.iter().map(|p| p.value).sum();
    let awarded = data.prizes.iter().filter(|p| p.winner_team_id.is_some()).count();

    render_simple_table(
        f,
        area,
        &format!(" Prizes ({}, {} awarded) - Total: ${:.0} [w]inner ", data.prizes.len(), awarded, total),
        vec!["Name", "Category", "Value", "Sponsor", "Winner"],
        rows,
        app.prize_list_state,
    );
}
