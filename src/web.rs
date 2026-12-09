use crate::tree::{get_info, get_tree};
use crate::diff::fetch_commits;
use std::fs;
use serde::Serialize;

#[derive(serde::Serialize)]
pub struct RepoJson {
    info: crate::tree::RepoInfo,
    tree: Vec<crate::tree::FileEntry>,
    commits: Vec<crate::diff::CommitEntry>,
}

pub fn dump() -> Result<(), Box<dyn std::error::Error>> {
    
    fs::create_dir_all("/srv/git")?; // makes sure it exist also helpful for automation lol
    let mut names: Vec<String> = Vec::new();  // collect for index.json\

    for entry in fs::read_dir("/srv/git")? {
        let e = entry?;
        let name = e.file_name().to_string_lossy().into_owned();
        if !name.ends_with(".git") { continue; }
        let repo_name = name.trim_end_matches(".git");

        let data = RepoJson {
            info: get_info(repo_name)?,
            tree: get_tree(repo_name)?,
            commits: fetch_commits(repo_name)?,
        };
        
        let json = serde_json::to_string_pretty(&data)?;
        let file_path = format!("/srv/git/json/{}.json", repo_name);
        fs::write(&file_path, json)?;
        // inside the loop to ensure we only include repos that were successfully processed
        names.push(repo_name.to_string());
    }
    fs::write("/srv/git/index.json", serde_json::to_string(&names)?)?;
    Ok(())
}