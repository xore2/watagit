use crate::tree::{list_tree, repo_info, repo_log};
use std::fs;  // was crate::std::fs , std aint in our crate lol

pub fn dump() -> Result<(), Box<dyn std::error::Error>> {
    for entry in fs::read_dir("/srv/git")? {
        let e = entry?;
        let name = e.file_name().to_string_lossy().into_owned();
        if !name.ends_with(".git") { continue; }
        let repo_name = name.trim_end_matches(".git");
        let out = format!("/srv/git/{repo_name}.json");  // json get to stay in /srv/git
        let json = format!("{{\"info\": {}, \"log\": {}, \"tree\": {}}}", repo_info(repo_name)?, repo_log(repo_name)?, list_tree(repo_name)? );
        fs::write(&out, json)?;
    }
    Ok(())
}