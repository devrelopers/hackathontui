use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph, Wrap},
    Frame,
};

pub fn centered_rect(percent_x: u16, percent_y: u16, area: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(area);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}

pub fn render_modal(f: &mut Frame, area: Rect, title: &str, content: Vec<Line>) {
    let block = Block::default()
        .borders(Borders::ALL)
        .title(title)
        .title_alignment(Alignment::Center)
        .border_style(Style::default().fg(Color::Yellow));

    let paragraph = Paragraph::new(content)
        .block(block)
        .wrap(Wrap { trim: true })
        .alignment(Alignment::Left);

    f.render_widget(Clear, area);
    f.render_widget(paragraph, area);
}

pub fn render_confirm_modal(f: &mut Frame, area: Rect, message: &str) {
    let modal_area = centered_rect(50, 30, area);

    let content = vec![
        Line::from(""),
        Line::from(Span::raw(message)),
        Line::from(""),
        Line::from(vec![
            Span::styled("[Y]es", Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)),
            Span::raw("  "),
            Span::styled("[N]o", Style::default().fg(Color::Red).add_modifier(Modifier::BOLD)),
        ]),
    ];

    render_modal(f, modal_area, " Confirm ", content);
}

pub fn render_help_modal(f: &mut Frame, area: Rect) {
    let modal_area = centered_rect(70, 80, area);

    let content = vec![
        Line::from(Span::styled("Navigation", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD))),
        Line::from("  q / Esc      Go back / Quit"),
        Line::from("  Tab          Next tab"),
        Line::from("  Shift+Tab    Previous tab"),
        Line::from("  1-0          Jump to tab"),
        Line::from("  j/k or ↓/↑   Move selection"),
        Line::from("  Enter        Select / Confirm"),
        Line::from(""),
        Line::from(Span::styled("Actions", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD))),
        Line::from("  n            New item"),
        Line::from("  e            Edit item"),
        Line::from("  d            Delete item"),
        Line::from("  /            Search"),
        Line::from("  ?            Show this help"),
        Line::from(""),
        Line::from(Span::styled("Context-specific", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD))),
        Line::from("  c            Check in (Participants)"),
        Line::from("  t            Assign to team (Participants)"),
        Line::from("  s            Submit (Projects) / Score (Judging)"),
        Line::from("  a            Assign project (Judges)"),
        Line::from("  w            Assign winner (Prizes)"),
        Line::from("  e            Export CSV (Analytics)"),
        Line::from(""),
        Line::from(Span::styled("Forms", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD))),
        Line::from("  Tab          Next field"),
        Line::from("  Shift+Tab    Previous field"),
        Line::from("  Enter        Submit form"),
        Line::from("  Esc          Cancel"),
    ];

    render_modal(f, modal_area, " Help - Keyboard Shortcuts ", content);
}
