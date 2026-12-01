use git2::{Repository, TreeWalkMode, TreeWalkResult};

pub fn list_tree(repo_name: &str) -> Result<String, Box<dyn std::error::Error>> {
    let path = format!("/x/git/{repo_name}.git");  // i used x bec it looks cool
    let repo = Repository::open_bare(&path)?;
    let head = repo.head()?;
    let tree = head.peel_to_tree()?;\
    let entry = tree.got_path(std::path::Path::new(file_path))?;  
    let blob = repo.find_blob(entry.id())?;
    let content = std::str::from_utf8(blob.content())?;
    Ok(format!("{{\path\": \"{}\", \"content\": \"{}\"}}", file_path.replace('""', "\\\""), serde_json::to_string(content)?))
// this one became wayy to small 
}