use crate::app::App;
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, Paragraph},
    Frame,
};

pub fn draw(f: &mut Frame, area: Rect, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(50),
            Constraint::Percentage(50),
        ])
        .split(area);

    // Left panel - Quick stats
    draw_stats(f, chunks[0], app);

    // Right panel - Recent hackathons
    draw_recent_hackathons(f, chunks[1], app);
}

fn draw_stats(f: &mut Frame, area: Rect, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Min(0),
        ])
        .split(area);

    let block = Block::default()
        .borders(Borders::ALL)
        .title(" Quick Stats ")
        .border_style(Style::default().fg(Color::Cyan));
    f.render_widget(block, area);

    let total_hackathons = app.hackathons.len();
    let active_hackathons = app.hackathons.iter()
        .filter(|h| h.status == crate::models::HackathonStatus::Active)
        .count();
    let completed_hackathons = app.hackathons.iter()
        .filter(|h| h.status == crate::models::HackathonStatus::Completed)
        .count();
    let planning_hackathons = app.hackathons.iter()
        .filter(|h| h.status == crate::models::HackathonStatus::Planning)
        .count();

    let stats = [
        ("Total Hackathons", total_hackathons, Color::White),
        ("Active", active_hackathons, Color::Green),
        ("Completed", completed_hackathons, Color::Blue),
        ("Planning", planning_hackathons, Color::Yellow),
    ];

    for (i, (label, value, color)) in stats.iter().enumerate() {
        if i < chunks.len() - 1 {
            let text = Line::from(vec![
                Span::styled(format!("  {} ", label), Style::default().fg(Color::Gray)),
                Span::styled(
                    format!("{}", value),
                    Style::default().fg(*color).add_modifier(Modifier::BOLD),
                ),
            ]);
            f.render_widget(Paragraph::new(text), chunks[i]);
        }
    }
}

fn draw_recent_hackathons(f: &mut Frame, area: Rect, app: &App) {
    let block = Block::default()
        .borders(Borders::ALL)
        .title(" Recent Hackathons ")
        .border_style(Style::default().fg(Color::Cyan));

    if app.hackathons.is_empty() {
        let text = Paragraph::new(vec![
            Line::from(""),
            Line::from(Span::styled(
                "No hackathons yet",
                Style::default().fg(Color::DarkGray),
            )),
            Line::from(""),
            Line::from(Span::styled(
                "Press [n] to create one",
                Style::default().fg(Color::Yellow),
            )),
        ])
        .block(block)
        .alignment(Alignment::Center);
        f.render_widget(text, area);
        return;
    }

    let items: Vec<ListItem> = app
        .hackathons
        .iter()
        .take(10)
        .map(|h| {
            let status_color = match h.status {
                crate::models::HackathonStatus::Active => Color::Green,
                crate::models::HackathonStatus::Completed => Color::Blue,
                crate::models::HackathonStatus::Judging => Color::Magenta,
                crate::models::HackathonStatus::Registration => Color::Cyan,
                crate::models::HackathonStatus::Planning => Color::Yellow,
            };

            ListItem::new(Line::from(vec![
                Span::styled(
                    format!("[{}] ", h.status),
                    Style::default().fg(status_color),
                ),
                Span::raw(&h.name),
            ]))
        })
        .collect();

    let list = List::new(items)
        .block(block)
        .highlight_style(Style::default().add_modifier(Modifier::BOLD));

    f.render_widget(list, area);
}
