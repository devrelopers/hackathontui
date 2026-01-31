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

    if data.participants.is_empty() {
        let block = Block::default()
            .borders(Borders::ALL)
            .title(" Participants ")
            .border_style(Style::default().fg(Color::Cyan));

        let text = Paragraph::new(vec![
            Line::from(""),
            Line::from(Span::styled(
                "No participants yet",
                Style::default().fg(Color::DarkGray),
            )),
            Line::from(""),
            Line::from(Span::styled(
                "Press [n] to add a participant",
                Style::default().fg(Color::Yellow),
            )),
        ])
        .block(block)
        .alignment(Alignment::Center);

        f.render_widget(text, area);
        return;
    }

    // Filter by search query
    let filtered: Vec<_> = data
        .participants
        .iter()
        .filter(|p| {
            if app.search_query.is_empty() {
                true
            } else {
                let query = app.search_query.to_lowercase();
                p.name.to_lowercase().contains(&query)
                    || p.email.to_lowercase().contains(&query)
                    || p.skills.iter().any(|s| s.to_lowercase().contains(&query))
            }
        })
        .collect();

    let rows: Vec<Vec<String>> = filtered
        .iter()
        .map(|p| {
            let team_name = p.team_id
                .and_then(|tid| data.teams.iter().find(|t| t.id == tid))
                .map(|t| t.name.clone())
                .unwrap_or_else(|| "-".to_string());

            let checked_in = if p.checked_in { "Yes" } else { "No" };

            vec![
                p.name.clone(),
                p.email.clone(),
                p.skills.join(", "),
                team_name,
                checked_in.to_string(),
            ]
        })
        .collect();

    let title = if !app.search_query.is_empty() {
        format!(" Participants ({} matches) [c]heck-in ", filtered.len())
    } else {
        format!(" Participants ({}) [c]heck-in ", data.participants.len())
    };

    render_simple_table(
        f,
        area,
        &title,
        vec!["Name", "Email", "Skills", "Team", "Checked In"],
        rows,
        app.participant_list_state,
    );
}
