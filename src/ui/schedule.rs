use crate::app::App;
use ratatui::{
    layout::{Alignment, Constraint, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Cell, Paragraph, Row, Table, TableState},
    Frame,
};

pub fn draw(f: &mut Frame, area: Rect, app: &App) {
    let Some(data) = &app.active_hackathon else {
        return;
    };

    if data.schedule.is_empty() {
        let block = Block::default()
            .borders(Borders::ALL)
            .title(" Schedule ")
            .border_style(Style::default().fg(Color::Cyan));

        let text = Paragraph::new(vec![
            Line::from(""),
            Line::from(Span::styled(
                "No events scheduled",
                Style::default().fg(Color::DarkGray),
            )),
            Line::from(""),
            Line::from(Span::styled(
                "Press [n] to add an event",
                Style::default().fg(Color::Yellow),
            )),
        ])
        .block(block)
        .alignment(Alignment::Center);

        f.render_widget(text, area);
        return;
    }

    let header_cells = ["Time", "Event", "Type", "Location", "Speaker"]
        .iter()
        .map(|h| Cell::from(*h).style(Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)));
    let header = Row::new(header_cells).height(1).bottom_margin(1);

    let rows = data.schedule.iter().map(|e| {
        let time_str = format!(
            "{} - {}",
            e.start_time.format("%m/%d %H:%M"),
            e.end_time.format("%H:%M")
        );

        let type_color = match e.event_type {
            crate::models::EventType::Workshop => Color::Cyan,
            crate::models::EventType::Meal => Color::Green,
            crate::models::EventType::Ceremony => Color::Yellow,
            crate::models::EventType::Networking => Color::Magenta,
            crate::models::EventType::Hacking => Color::Blue,
        };

        Row::new(vec![
            Cell::from(time_str),
            Cell::from(e.name.clone()),
            Cell::from(e.event_type.to_string()).style(Style::default().fg(type_color)),
            Cell::from(e.location.clone()),
            Cell::from(e.speaker.clone().unwrap_or_else(|| "-".to_string())),
        ])
    });

    let widths = [
        Constraint::Length(20),
        Constraint::Percentage(25),
        Constraint::Length(12),
        Constraint::Percentage(20),
        Constraint::Percentage(20),
    ];

    let table = Table::new(rows, widths)
        .header(header)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(format!(" Schedule ({} events) ", data.schedule.len()))
                .border_style(Style::default().fg(Color::Cyan)),
        )
        .row_highlight_style(
            Style::default()
                .bg(Color::DarkGray)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol(">> ");

    let mut state = TableState::default();
    state.select(Some(app.schedule_list_state));
    f.render_stateful_widget(table, area, &mut state);
}
