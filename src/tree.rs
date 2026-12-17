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

// finds a valid branch bec i have suffered enough frm main vs master :sob:
fn branch(repo: &str) -> Result<(String, git2::Commit), Box<dyn std::error::Error>> {
    
    let output = Command::new("git").args(["-C", repo , "rev-parse", "--abbrev-ref", "HEAD"]).output()?;
    
    if !output.status.success() {
        return Err("Failed to resolve HEAD".into());
    }
    
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

fn head(repo_path: &str) -> Result<String, Box<dyn std::error::Error>> {
    let output = Command::new("git")
        .args(["-C", repo_path, "rev-parse", "HEAD"])
        .output()?;
        
    if !output.status.success() {
        return Err("Failed to resolve HEAD hash".into());
    }
    
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

pub fn get_info(repo_name: &str, root: &str) -> Result<RepoInfo, Box<dyn std::error::Error>> {
    // guess what? fuck u old me who wrote this code with this shit 
    // let repo = Repository::open_bare(format!("{root}/{repo_name}.git"))?;
    // let head = repo.head()?;
    // let commit = head.peel_to_commit()?;
    // let head_result = repo.head();

    // let (branch_name, commit_obj) = match head_result {
    // Ok(head) => {
    //     match head.peel_to_commit() {
    //         Ok(c) => (head.shorthand().unwrap_or("HEAD").to_string(), c),
    //         Err(_) => {
    //             // find the first branch as flbck
    //             find_first_branch(&repo)?
    //         }
    //     }
    // },
    // Err(_) => {
    //     // js find a branch, same as before
    //     find_first_branch(&repo)?
    //     }
    // };
    //     Ok(RepoInfo {  
    //     name: repo_name.to_string(),
    //     head: commit_obj.id().to_string(),
    //     branch: branch_name,
    //     message: commit_obj.summary()?.unwrap_or("").to_string(),
    //     time: commit_obj.time().seconds(),
    // })

}

// fetches the tree and later gets serialized in web
pub fn get_tree(repo_name: &str, root: &str) -> Result<Vec<FileEntry>, Box<dyn std::error::Error>> {
    let repo = Repository::open_bare(format!("{root}/{repo_name}.git"))?;
    let tree = repo.head()?.peel_to_tree()?;
    let mut files = Vec::new();

    tree.walk(TreeWalkMode::PreOrder, |root, entry| {
        if let Ok(name) = entry.name() {
            let full_path = format!("{root}{name}");
            // Only processes the files and skips the dirs eazy
            if entry.kind() == Some(git2::ObjectType::Blob) {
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