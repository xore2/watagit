use git2::{Repository, TreeWalkMode, TreeWalkResult};
use serde::Serialize;
use std::path::Path;

#[derive(Serialize)]
pub struct FileEntry {
    pub path: String,
    pub content: String,
}

#[derive(Serialize)]
pub struct RepoInfo {
    pub name: String,
    pub head: String,
    pub branch: String,
    pub message: String,
    pub time: i64,
}

pub fn get_info(repo_name: &str) -> Result<RepoInfo, Box<dyn std::error::Error>> {
    // opens the repo and gets the head commit info ig
    let repo = Repository::open_bare(format!("/srv/git/{repo_name}.git"))?;
    let head = repo.head()?;
    let commit = head.peel_to_commit()?;
    Ok(RepoInfo {  
        name: repo_name.to_string(),
        head: commit.id().to_string(),
        branch: head.shorthand().unwrap_or("HEAD").to_string(),
        message: commit.summary()?.unwrap_or("").to_string(),
        time: commit.time().seconds(),
    })
}

// fetches the tree and later gets serialized in web
pub fn get_tree(repo_name: &str) -> Result<Vec<FileEntry>, Box<dyn std::error::Error>> {
    let repo = Repository::open_bare(format!("/srv/git/{repo_name}.git"))?;
    let tree = repo.head()?.peel_to_tree()?;
    let mut files = Vec::new();

    tree.walk(TreeWalkMode::PreOrder, |root, entry| {
        if let Ok(name) = entry.name() {
            let full_path = format!("{root}{name}");
            // Only processes the files and skips the dirs eazy
            if entry.kind() == Some(git2::ObjectType::Blob) {
                if let Ok(blob) = repo.find_blob(entry.id()) {
                    if let Ok(content) = std::str::from_utf8(blob.content()) {
                        files.push(FileEntry {
                            path: full_path,
                            content: content.to_string(),
                        });
                    }
                }
            }}
        TreeWalkResult::Ok
    })?;

    Ok(files)
}

// old code but the json wasnt good enough to show in my web ui so i rewrote it to use structs and serde serialization instead of formating the json bec it sucks 
/*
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
*/
