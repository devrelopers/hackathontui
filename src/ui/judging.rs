use crate::app::App;
use crate::models::ProjectStatus;
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Cell, Paragraph, Row, Table, TableState},
    Frame,
};

pub fn draw(f: &mut Frame, area: Rect, app: &App) {
    let Some(data) = &app.active_hackathon else {
        return;
    };

    if data.projects.is_empty() {
        let block = Block::default()
            .borders(Borders::ALL)
            .title(" Judging - Leaderboard ")
            .border_style(Style::default().fg(Color::Cyan));

        let text = Paragraph::new(vec![
            Line::from(""),
            Line::from(Span::styled(
                "No projects to judge",
                Style::default().fg(Color::DarkGray),
            )),
            Line::from(""),
            Line::from(Span::styled(
                "Create projects first, then come back to score them",
                Style::default().fg(Color::Yellow),
            )),
        ])
        .block(block)
        .alignment(Alignment::Center);

        f.render_widget(text, area);
        return;
    }

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(0),    // Leaderboard
            Constraint::Length(8), // Scoring info
        ])
        .split(area);

    draw_leaderboard(f, chunks[0], app);
    draw_scoring_info(f, chunks[1], app);
}

fn draw_leaderboard(f: &mut Frame, area: Rect, app: &App) {
    let Some(data) = &app.active_hackathon else {
        return;
    };

    // Calculate scores for each project
    let mut project_scores: Vec<(String, String, f64, usize, String)> = data
        .projects
        .iter()
        .filter(|p| p.status == ProjectStatus::Submitted)
        .map(|p| {
            let team_name = data.teams
                .iter()
                .find(|t| t.id == p.team_id)
                .map(|t| t.name.clone())
                .unwrap_or_else(|| "-".to_string());

            let scores: Vec<_> = data.scores
                .iter()
                .filter(|s| s.project_id == p.id)
                .collect();

            let avg_score = if scores.is_empty() {
                0.0
            } else {
                let total: u32 = scores.iter().map(|s| s.total_score()).sum();
                total as f64 / scores.len() as f64
            };

            let score_count = scores.len();
            let status = p.status.to_string();

            (p.name.clone(), team_name, avg_score, score_count, status)
        })
        .collect();

    // Sort by score descending
    project_scores.sort_by(|a, b| b.2.partial_cmp(&a.2).unwrap_or(std::cmp::Ordering::Equal));

    let header_cells = ["Rank", "Project", "Team", "Avg Score", "# Scores", "Status"]
        .iter()
        .map(|h| Cell::from(*h).style(Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)));
    let header = Row::new(header_cells).height(1).bottom_margin(1);

    let rows = project_scores.iter().enumerate().map(|(i, (name, team, score, count, status))| {
        let rank = format!("#{}", i + 1);
        let score_str = if *count > 0 {
            format!("{:.1}", score)
        } else {
            "-".to_string()
        };

        let rank_style = match i {
            0 => Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
            1 => Style::default().fg(Color::LightBlue),
            2 => Style::default().fg(Color::Rgb(205, 127, 50)), // Bronze
            _ => Style::default(),
        };

        Row::new(vec![
            Cell::from(rank).style(rank_style),
            Cell::from(name.clone()),
            Cell::from(team.clone()),
            Cell::from(score_str).style(Style::default().fg(Color::Green)),
            Cell::from(count.to_string()),
            Cell::from(status.clone()),
        ])
    });

    let widths = [
        Constraint::Length(6),
        Constraint::Percentage(25),
        Constraint::Percentage(20),
        Constraint::Length(10),
        Constraint::Length(10),
        Constraint::Length(12),
    ];

    let table = Table::new(rows, widths)
        .header(header)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Leaderboard [Enter/s] Score Project ")
                .border_style(Style::default().fg(Color::Cyan)),
        )
        .row_highlight_style(
            Style::default()
                .bg(Color::DarkGray)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol(">> ");

    let mut state = TableState::default();
    state.select(Some(app.score_list_state));
    f.render_stateful_widget(table, area, &mut state);
}

fn draw_scoring_info(f: &mut Frame, area: Rect, app: &App) {
    let Some(data) = &app.active_hackathon else {
        return;
    };

    let mut lines = vec![
        Line::from(Span::styled(
            "Judging Criteria:",
            Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
        )),
    ];

    for criterion in &data.hackathon.judging_criteria {
        lines.push(Line::from(vec![
            Span::styled(format!("  {} ", criterion.name), Style::default().fg(Color::White)),
            Span::styled(
                format!("(Weight: {:.0}%, Max: {})",
                    criterion.weight * 100.0,
                    criterion.max_score
                ),
                Style::default().fg(Color::DarkGray),
            ),
        ]));
    }

    let total_judges = data.judges.len();
    let total_scores = data.scores.len();
    let projects_judged: std::collections::HashSet<_> = data.scores.iter().map(|s| s.project_id).collect();

    lines.push(Line::from(""));
    lines.push(Line::from(vec![
        Span::styled("Stats: ", Style::default().fg(Color::Yellow)),
        Span::raw(format!(
            "{} judges, {} scores submitted, {}/{} projects scored",
            total_judges,
            total_scores,
            projects_judged.len(),
            data.projects.iter().filter(|p| p.status == ProjectStatus::Submitted).count()
        )),
    ]));

    let block = Block::default()
        .borders(Borders::ALL)
        .title(" Scoring Info ")
        .border_style(Style::default().fg(Color::Cyan));

    let paragraph = Paragraph::new(lines).block(block);
    f.render_widget(paragraph, area);
}
