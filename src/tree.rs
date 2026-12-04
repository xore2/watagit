use git2::{Repository, TreeWalkMode, TreeWalkResult};

pub fn list_tree(repo_name: &str) -> Result<String, Box<dyn std::error::Error>> {
    let path = format!("/srv/git/{repo_name}.git");  // /x/git did look odd lol
    let repo = Repository::open_bare(&path)?;
    let head = repo.head()?;
    let tree = head.peel_to_tree()?;  

    // walk the tree and collect file paths 
    let mut files: Vec<String> = Vec::new();
    tree.walk(TreeWalkMode::PreOrder, |root, entry| {
        if let Ok(name) = entry.name() {
            files.push(format!("{root}{name}"));
        }
        TreeWalkResult::Ok
    })?;

    Ok(format!(
        "{{\"files\":[{}]}}",
        files.iter().map(|f| serde_json::to_string(f).unwrap_or_default())  // serde escapes now
            .collect::<Vec<_>>().join(",")
    ))
}

#[allow(dead_code)]  // keeping for the api later
pub fn read_file(repo_name: &str, file_path: &str) -> Result<String, Box<dyn std::error::Error>> {
    let path = format!("/srv/git/{repo_name}.git");
    let repo = Repository::open_bare(&path)?;
    let tree = repo.head()?.peel_to_tree()?;
    let entry = tree.get_path(std::path::Path::new(file_path))?;
    let blob = repo.find_blob(entry.id())?;
    let content = std::str::from_utf8(blob.content())?;
    // why do i make so many fuckin broken syntax err?
    Ok(format!("{{\"path\":{},\"content\":{}}}",
        serde_json::to_string(file_path)?, serde_json::to_string(content)?))
}

pub fn repo_info(repo_name: &str) -> Result<String, Box<dyn std::error::Error>> {
    let path = format!("/srv/git/{repo_name}.git");
    let repo = Repository::open_bare(&path)?;
    let head = repo.head()?;
    let commit = head.peel_to_commit()?;
    Ok(format!(
        "{{\"name\":{},\"head\":\"{}\",\"branch\":{},\"message\":{},\"time\":{}}}",
        serde_json::to_string(repo_name)?, commit.id(),
        serde_json::to_string(head.shorthand().unwrap_or("HEAD"))?,
        serde_json::to_string(commit.summary()?.unwrap_or(""))?,
        commit.time().seconds()
    ))
}

pub fn repo_log(repo_name: &str) -> Result<String, Box<dyn std::error::Error>> {
    let path = format!("/srv/git/{repo_name}.git");
    let repo = Repository::open_bare(&path)?;
    let mut revwalk = repo.revwalk()?;
    revwalk.push_head()?;
    let mut entries = Vec::new();
    for oid in revwalk.take(50) {
        let c = repo.find_commit(oid?)?;
        entries.push(format!(
            "{{\"id\":\"{}\",\"msg\":{},\"time\":{}}}",
            c.id(), serde_json::to_string(c.summary()?.unwrap_or(""))?,
            c.time().seconds()
        ));
    }
    Ok(format!("{{\"commits\":[{}]}}", entries.join(",")))
}
