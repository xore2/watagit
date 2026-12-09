// src/diff.rs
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
    let path = format!("/srv/git/{repo_name}.git");
    let txt_lim = 50; 
    
    // used -p to include patches/diffs its mostly bugs :sob:
    let format_str = "%H|||%an <%ae>|||%ct|||%s";
    
    let output = Command::new("git")
        .args(["-C", &path, "log", "--max-count", &txt_lim.to_string(), "-p", &format!("--pretty=tformat:{}|||END_HEADER", format_str),]).output()?;

    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into());
    }

    let raw = String::from_utf8(output.stdout)?;
    let mut commits = Vec::new();
    
    let mut current_meta: Option<(String, String, i64, String)> = None;
    let mut current_diff_lines: Vec<String> = Vec::new();
    
    for line in raw.lines() {
        if line.ends_with("|||END_HEADER") {
            // Save previous commit ONLY if exists yk
            if let Some((h, a, t, m)) = current_meta.take() {
                commits.push(CommitEntry {
                    hash: h,
                    author: a,
                    time: t,
                    message: m,
                    diff: cap_words(&current_diff_lines.join("\n"), 50),
                });
                current_diff_lines.clear();
            }
            
            // Parse new meta
            let stripped = line.strip_suffix("|||END_HEADER").unwrap_or(line);
            let meta_parts: Vec<&str> = stripped.split("|||").collect();
            if meta_parts.len() >= 4 {
                let hash = meta_parts[0].to_string();
                let author = meta_parts[1].to_string();
                let time = meta_parts[2].parse::<i64>().unwrap_or(0);
                let msg = meta_parts[3..].join("|||"); 
                
                current_meta = Some((hash, author, time, msg));
            }
        } else {
            // gathers diff lines ok?
            if current_meta.is_some() {
                current_diff_lines.push(line.to_string());
            }
        }
    }
    
    // push the last  commit
    if let Some((h, a, t, m)) = current_meta {
        commits.push(CommitEntry {
            hash: h,
            author: a,
            time: t,
            message: m,
            diff: current_diff_lines.join("\n"),
        });
    }

    Ok(commits)
}

// 50 word cap over the whole commit diff , keeps json small yk
fn cap_words(s: &str, lim: usize) -> String {
    let mut count = 0;
    let mut in_word = false;
    for (i, c) in s.char_indices() {
        if c.is_whitespace() { in_word = false; }
        else if !in_word {
            in_word = true;
            count += 1;
            if count > lim { return format!("{}\n... (truncated)", &s[..i]); }
        }
    }
    s.to_string()
}