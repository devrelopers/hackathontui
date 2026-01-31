use crate::app::HackathonTab;
use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Tabs as RataTabs},
    Frame,
};

pub fn render_tabs(f: &mut Frame, area: Rect, active_tab: HackathonTab) {
    let tabs = HackathonTab::all();
    let tab_titles: Vec<Line> = tabs
        .iter()
        .enumerate()
        .map(|(i, t)| {
            let num = if i < 9 { (i + 1).to_string() } else { "0".to_string() };
            Line::from(format!("[{}] {}", num, t.name()))
        })
        .collect();

    let selected = tabs.iter().position(|t| *t == active_tab).unwrap_or(0);

    let tabs_widget = RataTabs::new(tab_titles)
        .block(Block::default().borders(Borders::BOTTOM))
        .select(selected)
        .style(Style::default().fg(Color::White))
        .highlight_style(
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )
        .divider(Span::raw(" | "));

    f.render_widget(tabs_widget, area);
}
