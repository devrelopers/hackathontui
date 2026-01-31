use crate::app::App;
use crate::ui::components::table::render_simple_table;
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Wrap},
    Frame,
};

pub fn draw(f: &mut Frame, area: Rect, app: &App) {
    if app.hackathons.is_empty() {
        let block = Block::default()
            .borders(Borders::ALL)
            .title(" Hackathons ")
            .border_style(Style::default().fg(Color::Cyan));

        let text = Paragraph::new(vec![
            Line::from(""),
            Line::from(""),
            Line::from(Span::styled(
                "No hackathons found",
                Style::default().fg(Color::DarkGray),
            )),
            Line::from(""),
            Line::from(Span::styled(
                "Press [n] to create your first hackathon",
                Style::default().fg(Color::Yellow),
            )),
        ])
        .block(block)
        .alignment(Alignment::Center);

        f.render_widget(text, area);
        return;
    }

    let rows: Vec<Vec<String>> = app
        .hackathons
        .iter()
        .map(|h| {
            vec![
                h.name.clone(),
                h.status.to_string(),
                h.location.location_type.to_string(),
                h.start_date.format("%Y-%m-%d").to_string(),
                h.theme.clone(),
            ]
        })
        .collect();

    render_simple_table(
        f,
        area,
        " Hackathons ",
        vec!["Name", "Status", "Location", "Start Date", "Theme"],
        rows,
        app.hackathon_list_state,
    );
}

pub fn draw_overview(f: &mut Frame, area: Rect, app: &App) {
    let Some(data) = &app.active_hackathon else {
        return;
    };

    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(50),
            Constraint::Percentage(50),
        ])
        .split(area);

    // Left side - Hackathon details
    let left_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(10),
            Constraint::Min(0),
        ])
        .split(chunks[0]);

    draw_hackathon_details(f, left_chunks[0], &data.hackathon);
    draw_judging_criteria(f, left_chunks[1], &data.hackathon);

    // Right side - Quick stats
    draw_overview_stats(f, chunks[1], data);
}

fn draw_hackathon_details(f: &mut Frame, area: Rect, hackathon: &crate::models::Hackathon) {
    let status_color = match hackathon.status {
        crate::models::HackathonStatus::Active => Color::Green,
        crate::models::HackathonStatus::Completed => Color::Blue,
        crate::models::HackathonStatus::Judging => Color::Magenta,
        crate::models::HackathonStatus::Registration => Color::Cyan,
        crate::models::HackathonStatus::Planning => Color::Yellow,
    };

    let text = vec![
        Line::from(vec![
            Span::styled("Status: ", Style::default().fg(Color::Gray)),
            Span::styled(
                hackathon.status.to_string(),
                Style::default().fg(status_color).add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(vec![
            Span::styled("Theme: ", Style::default().fg(Color::Gray)),
            Span::raw(&hackathon.theme),
        ]),
        Line::from(vec![
            Span::styled("Location: ", Style::default().fg(Color::Gray)),
            Span::raw(format!("{} - {}", hackathon.location.location_type, hackathon.location.details)),
        ]),
        Line::from(vec![
            Span::styled("Dates: ", Style::default().fg(Color::Gray)),
            Span::raw(format!(
                "{} to {}",
                hackathon.start_date.format("%Y-%m-%d"),
                hackathon.end_date.format("%Y-%m-%d")
            )),
        ]),
        Line::from(vec![
            Span::styled("Team Size: ", Style::default().fg(Color::Gray)),
            Span::raw(format!("{} - {} members", hackathon.min_team_size, hackathon.max_team_size)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("Description: ", Style::default().fg(Color::Gray)),
        ]),
        Line::from(Span::raw(&hackathon.description)),
    ];

    let block = Block::default()
        .borders(Borders::ALL)
        .title(" Details ")
        .border_style(Style::default().fg(Color::Cyan));

    let paragraph = Paragraph::new(text).block(block).wrap(Wrap { trim: true });
    f.render_widget(paragraph, area);
}

fn draw_judging_criteria(f: &mut Frame, area: Rect, hackathon: &crate::models::Hackathon) {
    let mut lines = vec![
        Line::from(Span::styled(
            "Criteria (Weight)",
            Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
    ];

    for criterion in &hackathon.judging_criteria {
        lines.push(Line::from(vec![
            Span::styled(
                format!("{} ", criterion.name),
                Style::default().fg(Color::White),
            ),
            Span::styled(
                format!("({:.0}%)", criterion.weight * 100.0),
                Style::default().fg(Color::Cyan),
            ),
        ]));
        lines.push(Line::from(Span::styled(
            format!("  {}", criterion.description),
            Style::default().fg(Color::DarkGray),
        )));
    }

    let block = Block::default()
        .borders(Borders::ALL)
        .title(" Judging Criteria ")
        .border_style(Style::default().fg(Color::Cyan));

    let paragraph = Paragraph::new(lines).block(block);
    f.render_widget(paragraph, area);
}

fn draw_overview_stats(f: &mut Frame, area: Rect, data: &crate::app::HackathonData) {
    let checked_in = data.participants.iter().filter(|p| p.checked_in).count();
    let submitted = data.projects.iter()
        .filter(|p| p.status == crate::models::ProjectStatus::Submitted)
        .count();
    let total_sponsorship: f64 = data.sponsors.iter().map(|s| s.contribution_amount).sum();
    let total_prize_value: f64 = data.prizes.iter().map(|p| p.value).sum();

    let stats = vec![
        ("Participants", data.participants.len().to_string(), Color::White),
        ("Checked In", format!("{}/{}", checked_in, data.participants.len()), Color::Green),
        ("Teams", data.teams.len().to_string(), Color::White),
        ("Projects", data.projects.len().to_string(), Color::White),
        ("Submitted", format!("{}/{}", submitted, data.projects.len()), Color::Cyan),
        ("Judges", data.judges.len().to_string(), Color::White),
        ("Sponsors", data.sponsors.len().to_string(), Color::White),
        ("Sponsorship", format!("${:.0}", total_sponsorship), Color::Yellow),
        ("Prizes", data.prizes.len().to_string(), Color::White),
        ("Prize Value", format!("${:.0}", total_prize_value), Color::Magenta),
        ("Events", data.schedule.len().to_string(), Color::White),
    ];

    let lines: Vec<Line> = stats
        .iter()
        .map(|(label, value, color)| {
            Line::from(vec![
                Span::styled(format!("{}: ", label), Style::default().fg(Color::Gray)),
                Span::styled(value.clone(), Style::default().fg(*color).add_modifier(Modifier::BOLD)),
            ])
        })
        .collect();

    let block = Block::default()
        .borders(Borders::ALL)
        .title(" Statistics ")
        .border_style(Style::default().fg(Color::Cyan));

    let paragraph = Paragraph::new(lines).block(block);
    f.render_widget(paragraph, area);
}
