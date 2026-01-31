use crate::app::HackathonData;
use std::fs;
use std::io::Write;
use std::path::PathBuf;

pub fn get_export_dir() -> std::io::Result<PathBuf> {
    let home = dirs::home_dir().ok_or_else(|| {
        std::io::Error::new(std::io::ErrorKind::NotFound, "Home directory not found")
    })?;
    let export_dir = home.join(".hackathontui").join("exports");
    fs::create_dir_all(&export_dir)?;
    Ok(export_dir)
}

pub fn export_hackathon_csv(data: &HackathonData) -> std::io::Result<String> {
    let export_dir = get_export_dir()?;
    let hackathon_name = data.hackathon.name.replace(" ", "_").to_lowercase();
    let timestamp = chrono::Utc::now().format("%Y%m%d_%H%M%S");
    let base_name = format!("{}_{}", hackathon_name, timestamp);

    // Export participants
    export_participants_csv(&export_dir, &base_name, data)?;

    // Export teams
    export_teams_csv(&export_dir, &base_name, data)?;

    // Export projects
    export_projects_csv(&export_dir, &base_name, data)?;

    // Export scores
    export_scores_csv(&export_dir, &base_name, data)?;

    Ok(export_dir.to_string_lossy().to_string())
}

fn export_participants_csv(dir: &PathBuf, base_name: &str, data: &HackathonData) -> std::io::Result<()> {
    let path = dir.join(format!("{}_participants.csv", base_name));
    let mut file = fs::File::create(&path)?;

    writeln!(file, "id,name,email,phone,skills,team,checked_in,registration_date")?;

    for p in &data.participants {
        let team_name = p.team_id
            .and_then(|tid| data.teams.iter().find(|t| t.id == tid))
            .map(|t| t.name.clone())
            .unwrap_or_default();

        writeln!(
            file,
            "{},{},{},{},{},{},{},{}",
            p.id,
            escape_csv(&p.name),
            escape_csv(&p.email),
            p.phone.as_deref().unwrap_or(""),
            escape_csv(&p.skills.join("; ")),
            escape_csv(&team_name),
            p.checked_in,
            p.registration_date.format("%Y-%m-%d %H:%M:%S")
        )?;
    }

    Ok(())
}

fn export_teams_csv(dir: &PathBuf, base_name: &str, data: &HackathonData) -> std::io::Result<()> {
    let path = dir.join(format!("{}_teams.csv", base_name));
    let mut file = fs::File::create(&path)?;

    writeln!(file, "id,name,member_count,members,project,created_at")?;

    for t in &data.teams {
        let member_names: Vec<String> = t.member_ids
            .iter()
            .filter_map(|mid| data.participants.iter().find(|p| &p.id == mid))
            .map(|p| p.name.clone())
            .collect();

        let project_name = t.project_id
            .and_then(|pid| data.projects.iter().find(|p| p.id == pid))
            .map(|p| p.name.clone())
            .unwrap_or_default();

        writeln!(
            file,
            "{},{},{},{},{},{}",
            t.id,
            escape_csv(&t.name),
            t.member_count(),
            escape_csv(&member_names.join("; ")),
            escape_csv(&project_name),
            t.created_at.format("%Y-%m-%d %H:%M:%S")
        )?;
    }

    Ok(())
}

fn export_projects_csv(dir: &PathBuf, base_name: &str, data: &HackathonData) -> std::io::Result<()> {
    let path = dir.join(format!("{}_projects.csv", base_name));
    let mut file = fs::File::create(&path)?;

    writeln!(file, "id,name,team,status,technologies,repository_url,submission_time")?;

    for p in &data.projects {
        let team_name = data.teams
            .iter()
            .find(|t| t.id == p.team_id)
            .map(|t| t.name.clone())
            .unwrap_or_default();

        let submission_time = p.submission_time
            .map(|t| t.format("%Y-%m-%d %H:%M:%S").to_string())
            .unwrap_or_default();

        writeln!(
            file,
            "{},{},{},{},{},{},{}",
            p.id,
            escape_csv(&p.name),
            escape_csv(&team_name),
            p.status,
            escape_csv(&p.technologies.join("; ")),
            p.repository_url.as_deref().unwrap_or(""),
            submission_time
        )?;
    }

    Ok(())
}

fn export_scores_csv(dir: &PathBuf, base_name: &str, data: &HackathonData) -> std::io::Result<()> {
    let path = dir.join(format!("{}_scores.csv", base_name));
    let mut file = fs::File::create(&path)?;

    // Build header with criteria names
    let criteria_names: Vec<String> = data.hackathon.judging_criteria
        .iter()
        .map(|c| c.name.clone())
        .collect();

    let header = format!(
        "id,judge,project,{},total,comments,submitted_at",
        criteria_names.join(",")
    );
    writeln!(file, "{}", header)?;

    for s in &data.scores {
        let judge_name = data.judges
            .iter()
            .find(|j| j.id == s.judge_id)
            .map(|j| j.name.clone())
            .unwrap_or_default();

        let project_name = data.projects
            .iter()
            .find(|p| p.id == s.project_id)
            .map(|p| p.name.clone())
            .unwrap_or_default();

        let criteria_scores: Vec<String> = data.hackathon.judging_criteria
            .iter()
            .map(|c| s.criteria_scores.get(&c.id).map(|v| v.to_string()).unwrap_or_default())
            .collect();

        writeln!(
            file,
            "{},{},{},{},{},{},{}",
            s.id,
            escape_csv(&judge_name),
            escape_csv(&project_name),
            criteria_scores.join(","),
            s.total_score(),
            escape_csv(&s.comments),
            s.submitted_at.format("%Y-%m-%d %H:%M:%S")
        )?;
    }

    Ok(())
}

fn escape_csv(s: &str) -> String {
    if s.contains(',') || s.contains('"') || s.contains('\n') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}
