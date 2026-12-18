use git2::{Repository, TreeWalkMode, TreeWalkResult};
use serde::Serialize;
use std::path::Path;
use std::process::Command; 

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

pub fn get_info(repo_name: &str, root: &str, hash: &str) -> Result<RepoInfo, Box<dyn std::error::Error>> {

    let repo_path = format!("{root}/{repo_name}.git");
    // no more git2 shit
    let branch_out = Command::new("git").args(["-C", &repo_path, "rev-parse", "HEAD"]).output()?;
    let branch = if branch_out.status.success() {
        String::from_utf8_lossy(&branch_out.stdout).trim().to_string()
    } else {
        "unknown".to_string()
    };
    // ok so the branch isnt getting printed so this code under is never getting executed
    println!(">> frm tree {branch}");

        let repo = Repository::open_bare(&repo_path);
    let oid = match git2::Oid::from_str(hash) {
        Ok(x) => x,
        Err(_) => return Err(format!("Invalid hash format for {}: {}", repo_name, hash).into()),
    };
    // ok so oid is fine , lemme put err msgs on next 
        let binding = repo?; //the beloved rustc said me to do it
        let commit = binding.find_commit(oid)?; 

    Ok(RepoInfo {
        name: repo_name.to_string(),
        head: hash.to_string(),
        branch,
        message: commit.summary()?.unwrap_or("").to_string(),
        time: commit.time().seconds(),
    })
}

//     if !branch_output.status.success() {
//     // as git said if rev-parse fails , the repo is very likely empty or autistic 
//     // so mock data eazy , its easier for me , so err handled 
//         return Ok(RepoInfo {
//             name: repo_name.to_string(),
//             head: "".to_string(),
//             branch: "empty".to_string(),
//             message: "No valid HEAD found".to_string(),
//             time: 0,
//         });
//     }

//     // fixing tht \n shit and things like tht i already have got many bugs for not handlin tht 
//     let branch_name = String::from_utf8_lossy(&branch_output.stdout).trim().to_string();
//     // unlike git2 what cli git can see through reality , so git cant be wrong :yay:
//     let hash_output = Command::new("git").args(["-C", &repo_path, "rev-parse", "HEAD"]).output()?;
//     if !hash_output.status.success() {
//         return Err("Cant resolv the head".into());
//     }

//     let head_hash = String::from_utf8_lossy(&hash_output.stdout).trim().to_string();

//     // openin the repo with git2 bec cli has already verified its sound and safe :3
//     let repo = Repository::open_bare(&repo_path)?;

//     let oid = git2::Oid::from_str(&head_hash)?;
    
//     // searchin for commit object 
//     let commit = repo.find_commit(oid)?;

//     Ok(RepoInfo {
//         name: repo_name.to_string(),
//         head: head_hash,
//         branch: branch_name,
//         message: commit.summary()?.unwrap_or("").to_string(),
//         time: commit.time().seconds(),
//     })
// }

// fetches the tree and later gets serialized in web
pub fn get_tree(repo_name: &str, root: &str, hash: &str) -> Result<Vec<FileEntry>, Box<dyn std::error::Error>> {
    let repo = Repository::open_bare(format!("{root}/{repo_name}.git"))?;
    let oid = git2::Oid::from_str(hash)?;
    
    
    // direct commit dir frm oid
    let commit = match repo.find_commit(oid) {
        Ok(c) => c,
        Err(_) => return Ok(Vec::new()), // If commit missing, return empty list
    };

    let tree = match commit.tree() {
        Ok(t) => t,
        Err(_) => return Ok(Vec::new()), // If no tree, return empty list
    };
    let mut files = Vec::new();

    tree.walk(TreeWalkMode::PreOrder, |root, entry| {
        if let Ok(name) = entry.name() {
            let full_path = format!("{root}{name}");
            // Only processes the files and skips the dirs eazy
            if entry.kind() != Some(git2::ObjectType::Blob) {
             return TreeWalkResult::Ok;
            }
            // skip the binaries bec its way too big and no one gonna read tht anyways
            if is_bin(&full_path) {
             return TreeWalkResult::Ok;
            }
            
            if let Ok(blob) = repo.find_blob(entry.id()) {
                match std::str::from_utf8(blob.content()) {
                    Ok(content_str) => {
                        files.push(FileEntry {
                            path: full_path,
                            content: content_str.to_string(),
                        });
                    }
                    Err(_) => {}
                }
            }
        }
             return TreeWalkResult::Ok;
        })?;
        Ok(files) // lol i returned wrong thing :sob:
    }

fn is_bin(path: &str) -> bool {
    let extention = Path::new(path).extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase(); // the spellin mistake is planned :i_am_aizen:
     matches!(
        extention.as_str(),
        // ai generated list i am lazy af
        "png" | "jpg" | "jpeg" | "gif" | "bmp" | "ico" | "webp" | "avif" | "heic" |
        "mp4" | "avi" | "mov" | "mkv" | "webm" | "mp3" | "wav" | "flac" | "ogg" |
        "zip" | "tar" | "gz" | "bz2" | "xz" | "7z" | "rar" |
        "so" | "dylib" | "bin" | "obj" | "a" | "o" | "class" | "jar" | "war" | "pyc" | "pyd" |
        "pdf" | "doc" | "docx" | "xls" | "xlsx" | "ppt" | "pptx" | "ttf" | "otf" | "woff" | "woff2" |
        "sqlite" | "db" | "pack" | "idx"
        // it isnt a bug i dont take .exe. and ,dll as for my watagit :>
     )
}