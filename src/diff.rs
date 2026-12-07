// BRUHH i wasnt able to find derive trait here and was adding random prints js to fond out i forgot to add the derive feature lol 

use std::process::Command;
use serde::Serialize;

#[derive(Serialize)]
pub struct CommitEntry {
    pub hash: String,
    pub author: String,
    pub time: i64,
    pub message: String,
    pub diff: String,
}

pub fn fetch_commits(repo_name: &str) -> Result<Vec<CommitEntry>, Box<dyn std::error::Error>> {
// %H = Hash, %an <%ae> = authr, %ct = time, %s = subject, %d = decorete(format was ai assited btw)
// after tht -- separates the log header from the patch body 
    let path = format!("/srv/git/{repo_name}.git");
    let txt_lim = 50;  // people can easily change the val with it
    let output = Command::new("git").args(["-C", &path, "log", format!("--max-count={}", txt_lim).as_str(), "--format=%H|||%an <%ae>|||%ct|||%s|||END_HEADER"]).output()?;

    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into());
    }

    let raw = String::from_utf8(output.stdout)?;
    let mut commits = Vec::new();

    for chunk in raw.split("|||END_HEADER\n") {
    let chunk = chunk.trim();
        if chunk.is_empty() { continue; }
        let lines: Vec<&str> = chunk.splitn(2, "\n").collect();
        if lines.len() < 1 { continue; }
        let metaParts: Vec<&str> = lines[0].split("|||").collect();
        if metaParts.len() < 4 { continue; }
        let diff_content = if lines.len() > 1 { lines[1] } else { "" };

        commits.push(CommitEntry {
            hash: metaParts[0].to_string(),
            author: metaParts[1].to_string(),
            time: metaParts[2].parse::<i64>()?,
            message: metaParts[3].to_string(),
            diff: diff_content.trim_start_matches('\n').to_string(),
        });
    }
    Ok(commits)
}
