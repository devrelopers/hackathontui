use crate::app::HackathonData;
use crate::models::ProjectStatus;
use std::collections::HashMap;

pub struct HackathonStats {
    pub total_participants: usize,
    pub checked_in: usize,
    pub check_in_rate: f64,
    pub total_teams: usize,
    pub avg_team_size: f64,
    pub total_projects: usize,
    pub submitted_projects: usize,
    pub submission_rate: f64,
    pub total_judges: usize,
    pub total_scores: usize,
    pub projects_scored: usize,
    pub avg_scores_per_project: f64,
    pub total_sponsorship: f64,
    pub total_prize_value: f64,
    pub prizes_awarded: usize,
    pub skill_distribution: HashMap<String, usize>,
    pub team_size_distribution: HashMap<usize, usize>,
}

impl HackathonStats {
    pub fn from_data(data: &HackathonData) -> Self {
        let total_participants = data.participants.len();
        let checked_in = data.participants.iter().filter(|p| p.checked_in).count();
        let check_in_rate = if total_participants > 0 {
            (checked_in as f64 / total_participants as f64) * 100.0
        } else {
            0.0
        };

        let total_teams = data.teams.len();
        let avg_team_size = if total_teams > 0 {
            data.teams.iter().map(|t| t.member_count()).sum::<usize>() as f64 / total_teams as f64
        } else {
            0.0
        };

        let total_projects = data.projects.len();
        let submitted_projects = data.projects.iter()
            .filter(|p| p.status == ProjectStatus::Submitted)
            .count();
        let submission_rate = if total_projects > 0 {
            (submitted_projects as f64 / total_projects as f64) * 100.0
        } else {
            0.0
        };

        let total_judges = data.judges.len();
        let total_scores = data.scores.len();
        let projects_scored: std::collections::HashSet<_> = data.scores.iter()
            .map(|s| s.project_id)
            .collect();
        let projects_scored_count = projects_scored.len();
        let avg_scores_per_project = if projects_scored_count > 0 {
            total_scores as f64 / projects_scored_count as f64
        } else {
            0.0
        };

        let total_sponsorship = data.sponsors.iter().map(|s| s.contribution_amount).sum();
        let total_prize_value = data.prizes.iter().map(|p| p.value).sum();
        let prizes_awarded = data.prizes.iter().filter(|p| p.winner_team_id.is_some()).count();

        let mut skill_distribution: HashMap<String, usize> = HashMap::new();
        for participant in &data.participants {
            for skill in &participant.skills {
                *skill_distribution.entry(skill.clone()).or_insert(0) += 1;
            }
        }

        let mut team_size_distribution: HashMap<usize, usize> = HashMap::new();
        for team in &data.teams {
            *team_size_distribution.entry(team.member_count()).or_insert(0) += 1;
        }

        Self {
            total_participants,
            checked_in,
            check_in_rate,
            total_teams,
            avg_team_size,
            total_projects,
            submitted_projects,
            submission_rate,
            total_judges,
            total_scores,
            projects_scored: projects_scored_count,
            avg_scores_per_project,
            total_sponsorship,
            total_prize_value,
            prizes_awarded,
            skill_distribution,
            team_size_distribution,
        }
    }
}

pub fn calculate_project_rankings(data: &HackathonData) -> Vec<(String, String, f64, usize)> {
    let mut rankings: Vec<(String, String, f64, usize)> = data
        .projects
        .iter()
        .filter(|p| p.status == ProjectStatus::Submitted)
        .map(|p| {
            let team_name = data.teams
                .iter()
                .find(|t| t.id == p.team_id)
                .map(|t| t.name.clone())
                .unwrap_or_else(|| "Unknown".to_string());

            let project_scores: Vec<_> = data.scores
                .iter()
                .filter(|s| s.project_id == p.id)
                .collect();

            let avg_score = if project_scores.is_empty() {
                0.0
            } else {
                let total: u32 = project_scores.iter().map(|s| s.total_score()).sum();
                total as f64 / project_scores.len() as f64
            };

            (p.name.clone(), team_name, avg_score, project_scores.len())
        })
        .collect();

    rankings.sort_by(|a, b| b.2.partial_cmp(&a.2).unwrap_or(std::cmp::Ordering::Equal));
    rankings
}
