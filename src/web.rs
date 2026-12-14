use crate::tree::{get_info, get_tree};
use crate::diff::fetch_commits;
use std::fs;
use std::process::{Command, Stdio};

#[derive(serde::Serialize)]
pub struct RepoJson {
    info: crate::tree::RepoInfo,
    tree: Vec<crate::tree::FileEntry>,
    commits: Vec<crate::diff::CommitEntry>,
}

pub fn dump(root: &String) -> Result<(), Box<dyn std::error::Error>> {
    
    let mut names: Vec<String> = Vec::new();  // collect for index.json

    // I KNOW THERES NO DIR CREATION BUT ITS PLANNED , i am aizen after all

    for entry in fs::read_dir(root)? {
        let e = entry?;
        let name = e.file_name().to_string_lossy().into_owned();
        if !name.ends_with(".git") { continue; }
        let repo_name = name.trim_end_matches(".git");
let data = RepoJson {
            info: get_info(repo_name, root)?,
            tree: get_tree(repo_name, root)?,
            commits: fetch_commits(repo_name, root)?,
        };
        
        let json = serde_json::to_string_pretty(&data)?;
        let file_path = format!("{root}/json/{}.json", repo_name);
        fs::write(&file_path, json)?;
        // inside the loop to ensure we only include repos that were successfully processed
        names.push(repo_name.to_string());

        let dest = format!("{root}/repo/{}", repo_name);
        let _ = fs::remove_dir_all(&dest);  // wipe old checkout so deleted files don't stick its ass
        fs::create_dir_all(&dest)?;
        
        // tar -x -C /srv/git/repo/{repo_name}

        let mut archive = Command::new("git").args(["-C", &format!("{root}/{}.git", repo_name), "archive", "HEAD"]).stdout(Stdio::piped()).spawn()?;

        Command::new("tar").args(["-x", "-C", &dest]).stdin(archive.stdout.take().unwrap()).status()?;

        archive.wait()?;
    }
    
    fs::write(format!("{root}/index.json"), serde_json::to_string(&names)?)?; // bruh i didnt had the format and it made {root}/index.json on dryruns :sobb:
    Ok(())
}