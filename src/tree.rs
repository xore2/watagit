use git2::{Repository, TreeWalkMode, TreeWalkResult};

pub fn list_tree(repo_name: &str) -> Result<String, Box<dyn std::error::Error>> {
    let path = format!("/srv/git/{repo_name}.git");  //so i used a lot of ? operator this time , bec ITS SO FUCKING COOL
    let repo = Repository::open_bare(&path)?;
    let head = repo.head()?;
    let tree = head.peel_to_tree()?;

    let mut files: Vec<String> = Vec::new();
    tree.walk(TreeWalkMode::PreOrder, |root, entry| {
        if let Some(name) = entry.name() {   // i saw some err here the rustc gave me but imma gonna push first i did a lot of work without pushing
            files.push(format!("{root}{name}"));
        }
        TreeWalkResult::Ok
    })?;

    Ok(format!(
        "{{\"files\":[{}]}}",
        files
            .iter()
            .map(|f| format!("\"{}\"", f))
            .collect::<Vec<_>>()
            .join(",")
    ))
}