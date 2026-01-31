use crate::app::FormState;
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

pub fn render_form(f: &mut Frame, area: Rect, title: &str, form: &FormState) {
    let block = Block::default()
        .borders(Borders::ALL)
        .title(title)
        .border_style(Style::default().fg(Color::Cyan));

    let inner = block.inner(area);
    f.render_widget(block, area);

    let field_height = 3u16;
    let num_fields = form.fields.len();
    let constraints: Vec<Constraint> = (0..num_fields)
        .map(|_| Constraint::Length(field_height))
        .chain(std::iter::once(Constraint::Min(0)))
        .collect();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints(constraints)
        .split(inner);

    for (i, (label, value)) in form.fields.iter().enumerate() {
        let is_active = i == form.current_field;
        let style = if is_active {
            Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::White)
        };

        let input_style = if is_active {
            Style::default().bg(Color::DarkGray)
        } else {
            Style::default()
        };

        // Render label
        let label_line = Line::from(vec![
            Span::styled(format!("{}: ", label), style),
        ]);

        // Render input with cursor
        let display_value = if is_active {
            let cursor_pos = form.cursor_position;
            let before = &value[..cursor_pos];
            let after = &value[cursor_pos..];
            format!("{}|{}", before, after)
        } else {
            value.clone()
        };

        let input = Paragraph::new(display_value)
            .style(input_style)
            .block(Block::default().borders(Borders::BOTTOM));

        let field_chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(1), Constraint::Length(2)])
            .split(chunks[i]);

        f.render_widget(Paragraph::new(label_line), field_chunks[0]);
        f.render_widget(input, field_chunks[1]);
    }
}
