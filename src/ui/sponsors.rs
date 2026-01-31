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

    if data.sponsors.is_empty() {
        let block = Block::default()
            .borders(Borders::ALL)
            .title(" Sponsors ")
            .border_style(Style::default().fg(Color::Cyan));

        let text = Paragraph::new(vec![
            Line::from(""),
            Line::from(Span::styled(
                "No sponsors yet",
                Style::default().fg(Color::DarkGray),
            )),
            Line::from(""),
            Line::from(Span::styled(
                "Press [n] to add a sponsor",
                Style::default().fg(Color::Yellow),
            )),
        ])
        .block(block)
        .alignment(Alignment::Center);

        f.render_widget(text, area);
        return;
    }

    let rows: Vec<Vec<String>> = data
        .sponsors
        .iter()
        .map(|s| {
            vec![
                s.company_name.clone(),
                s.tier.to_string(),
                s.contact_name.clone(),
                s.contact_email.clone(),
                format!("${:.0}", s.contribution_amount),
                s.perks.join(", "),
            ]
        })
        .collect();

    let total: f64 = data.sponsors.iter().map(|s| s.contribution_amount).sum();

    render_simple_table(
        f,
        area,
        &format!(" Sponsors ({}) - Total: ${:.0} ", data.sponsors.len(), total),
        vec!["Company", "Tier", "Contact", "Email", "Amount", "Perks"],
        rows,
        app.sponsor_list_state,
    );
}
