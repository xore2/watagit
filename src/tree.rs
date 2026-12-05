use git2::{Repository, TreeWalkMode, TreeWalkResult};

pub fn list_tree(repo_name: &str) -> Result<String, Box<dyn std::error::Error>> {
    let path = format!("/srv/git/{repo_name}.git");  // /srv/git is my default path for git repos , but as i have -r option no needa worry 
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

    // i like messy code and suffering :pfv:
    Ok(format!("{{\"files\":[{}]}}", files.iter().map(|f| serde_json::to_string(f).unwrap_or_default()).collect::<Vec<_>>().join(",")))
}

// keeping for the api later
// Its probably gonna stay like this for an eternity lol
#[allow(dead_code)]  
pub fn read_file(repo_name: &str, file_path: &str) -> Result<String, Box<dyn std::error::Error>> {
    let path = format!("/srv/git/{repo_name}.git");
    let repo = Repository::open_bare(&path)?;
    let tree = repo.head()?.peel_to_tree()?;
    let entry = tree.get_path(std::path::Path::new(file_path))?;
    let blob = repo.find_blob(entry.id())?;
    let content = std::str::from_utf8(blob.content())?;
    // why do i make so many fuckin broken syntax err?
    Ok(format!("{{\"path\":{},\"content\":{}}}",serde_json::to_string(file_path)?, serde_json::to_string(content)?))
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

// useless shit now but still gonna keep it as a memorial 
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
