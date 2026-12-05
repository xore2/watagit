use crate::tree::{list_tree, repo_info, repo_log};
use crate::diff::git_diff;
use std::fs;

pub fn dump() -> Result<(), Box<dyn std::error::Error>> {
    for entry in fs::read_dir("/srv/git")? {
        let e = entry?;
        let name = e.file_name().to_string_lossy().into_owned();
        if !name.ends_with(".git") { continue; }
        let repo_name = name.trim_end_matches(".git");
        let out = format!("/srv/git/{repo_name}.json");  // j's son gets to stay in /srv/git lol
        // idk why i did this unecessary shit but it works lol , i used half libgit and half git cli 
        let json = format!("{{\"info\": {}, \"tree\": {}, \"diff\": {}}}", repo_info(repo_name)?, list_tree(repo_name)?, git_diff(repo_name)? ); // verry small change but makes a big diff in formatting 
        fs::write(&out, json)?;
    }
    Ok(())
}