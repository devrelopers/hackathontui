use crate::app::App;
use crate::models::ProjectStatus;
use crate::ui::components::charts::{render_bar_chart, render_sparkline_chart};
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};
use std::collections::HashMap;

pub fn draw(f: &mut Frame, area: Rect, app: &App) {
    let Some(data) = &app.active_hackathon else {
        return;
    };

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(12), // Stats overview
            Constraint::Length(10), // Skills chart
            Constraint::Length(10), // Team size distribution
            Constraint::Min(0),     // Export info
        ])
        .split(area);

    draw_stats_overview(f, chunks[0], app);
    draw_skills_chart(f, chunks[1], data);
    draw_team_size_chart(f, chunks[2], data);
    draw_export_info(f, chunks[3], app);
}

fn draw_stats_overview(f: &mut Frame, area: Rect, app: &App) {
    let Some(data) = &app.active_hackathon else {
        return;
    };

    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(33),
            Constraint::Percentage(33),
            Constraint::Percentage(34),
        ])
        .split(area);

    // Participation stats
    let checked_in = data.participants.iter().filter(|p| p.checked_in).count();
    let check_in_rate = if data.participants.is_empty() {
        0.0
    } else {
        (checked_in as f64 / data.participants.len() as f64) * 100.0
    };

    let participation_lines = vec![
        Line::from(Span::styled(
            "Participation",
            Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(format!("Total Registered: {}", data.participants.len())),
        Line::from(format!("Checked In: {}", checked_in)),
        Line::from(vec![
            Span::raw("Check-in Rate: "),
            Span::styled(
                format!("{:.1}%", check_in_rate),
                Style::default().fg(if check_in_rate > 80.0 { Color::Green } else { Color::Yellow }),
            ),
        ]),
        Line::from(format!("Total Teams: {}", data.teams.len())),
        Line::from(format!(
            "Avg Team Size: {:.1}",
            if data.teams.is_empty() { 0.0 } else {
                data.teams.iter().map(|t| t.member_count()).sum::<usize>() as f64 / data.teams.len() as f64
            }
        )),
    ];

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));
    f.render_widget(Paragraph::new(participation_lines).block(block), chunks[0]);

    // Project stats
    let submitted = data.projects.iter().filter(|p| p.status == ProjectStatus::Submitted).count();
    let submission_rate = if data.projects.is_empty() {
        0.0
    } else {
        (submitted as f64 / data.projects.len() as f64) * 100.0
    };

    let scored_projects: std::collections::HashSet<_> = data.scores.iter().map(|s| s.project_id).collect();
    let avg_scores_per_project = if scored_projects.is_empty() {
        0.0
    } else {
        data.scores.len() as f64 / scored_projects.len() as f64
    };

    let project_lines = vec![
        Line::from(Span::styled(
            "Projects",
            Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(format!("Total Projects: {}", data.projects.len())),
        Line::from(format!("Submitted: {}", submitted)),
        Line::from(vec![
            Span::raw("Submission Rate: "),
            Span::styled(
                format!("{:.1}%", submission_rate),
                Style::default().fg(if submission_rate > 80.0 { Color::Green } else { Color::Yellow }),
            ),
        ]),
        Line::from(format!("Projects Scored: {}", scored_projects.len())),
        Line::from(format!("Avg Scores/Project: {:.1}", avg_scores_per_project)),
    ];

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));
    f.render_widget(Paragraph::new(project_lines).block(block), chunks[1]);

    // Financial stats
    let total_sponsorship: f64 = data.sponsors.iter().map(|s| s.contribution_amount).sum();
    let total_prizes: f64 = data.prizes.iter().map(|p| p.value).sum();
    let prizes_awarded = data.prizes.iter().filter(|p| p.winner_team_id.is_some()).count();

    let financial_lines = vec![
        Line::from(Span::styled(
            "Financial",
            Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(format!("Sponsors: {}", data.sponsors.len())),
        Line::from(vec![
            Span::raw("Total Sponsorship: "),
            Span::styled(
                format!("${:.0}", total_sponsorship),
                Style::default().fg(Color::Green),
            ),
        ]),
        Line::from(format!("Prizes: {}", data.prizes.len())),
        Line::from(vec![
            Span::raw("Prize Pool: "),
            Span::styled(
                format!("${:.0}", total_prizes),
                Style::default().fg(Color::Magenta),
            ),
        ]),
        Line::from(format!("Prizes Awarded: {}/{}", prizes_awarded, data.prizes.len())),
    ];

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));
    f.render_widget(Paragraph::new(financial_lines).block(block), chunks[2]);
}

fn draw_skills_chart(f: &mut Frame, area: Rect, data: &crate::app::HackathonData) {
    let mut skill_counts: HashMap<String, u64> = HashMap::new();
    for participant in &data.participants {
        for skill in &participant.skills {
            *skill_counts.entry(skill.clone()).or_insert(0) += 1;
        }
    }

    let mut skills: Vec<_> = skill_counts.into_iter().collect();
    skills.sort_by(|a, b| b.1.cmp(&a.1));
    skills.truncate(8);

    if skills.is_empty() {
        let block = Block::default()
            .borders(Borders::ALL)
            .title(" Skills Distribution ")
            .border_style(Style::default().fg(Color::Cyan));
        let text = Paragraph::new("No skills data available").block(block);
        f.render_widget(text, area);
        return;
    }

    // Convert to the format expected by bar chart
    let chart_data: Vec<(&str, u64)> = skills.iter().map(|(s, c)| (s.as_str(), *c)).collect();
    render_bar_chart(f, area, " Skills Distribution ", &chart_data);
}

fn draw_team_size_chart(f: &mut Frame, area: Rect, data: &crate::app::HackathonData) {
    let mut size_counts: HashMap<usize, u64> = HashMap::new();
    for team in &data.teams {
        *size_counts.entry(team.member_count()).or_insert(0) += 1;
    }

    if size_counts.is_empty() {
        let block = Block::default()
            .borders(Borders::ALL)
            .title(" Team Size Distribution ")
            .border_style(Style::default().fg(Color::Cyan));
        let text = Paragraph::new("No team data available").block(block);
        f.render_widget(text, area);
        return;
    }

    // Create data points for chart
    let mut sizes: Vec<_> = size_counts.into_iter().collect();
    sizes.sort_by_key(|(size, _)| *size);

    let chart_data: Vec<(f64, f64)> = sizes.iter().map(|(size, count)| (*size as f64, *count as f64)).collect();
    render_sparkline_chart(f, area, " Team Size Distribution ", &chart_data, "Size", "Count");
}

fn draw_export_info(f: &mut Frame, area: Rect, _app: &App) {
    let lines = vec![
        Line::from(""),
        Line::from(Span::styled(
            "Export Options",
            Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(vec![
            Span::raw("Press "),
            Span::styled("[e]", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
            Span::raw(" to export all data to CSV files"),
        ]),
        Line::from(""),
        Line::from(Span::styled(
            "Exports will be saved to ~/.hackathontui/exports/",
            Style::default().fg(Color::DarkGray),
        )),
    ];

    let block = Block::default()
        .borders(Borders::ALL)
        .title(" Export ")
        .border_style(Style::default().fg(Color::Cyan));

    f.render_widget(Paragraph::new(lines).block(block), area);
}
