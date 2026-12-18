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
    // its in the install.sh lol i want people to suffer who dont use tht install.sh hahah i am evil

    println!("fuck u ");
    // wait dumps isnt gettin called wtf 
    for entry in fs::read_dir(root)? {
        let e = entry?;

        let name = e.file_name().to_string_lossy().into_owned();
        // NOOOOOOOOOOOOOOOO FUCKKKKKKKKKKKKKKK i FORGOT TO ADD .git AHHHHHHHHHHHHHHHHHHHHHHHhh
        //the .git wasnt supposed to get added :sobson:
        let repo_path = format!("{root}/{name}");
        // ah still not resolved let print the path here 
        println!(">> frm web {repo_path}");
        // wtf evem teh repo path?
        if !name.ends_with(".git") { continue; }
        let repo_name = name.trim_end_matches(".git");
        //wtf even this isnt gettin printed so wtf
        println!("{repo_name}");
        let head_hash = match Command::new("git").args(["-C", &repo_path, "rev-parse", "HEAD"]).output() 
        {
            Ok(out) if out.status.success() => {
                String::from_utf8_lossy(&out.stdout).trim().to_string()
            },
            _ => {
                println!(" >> skippin {}", repo_name);
                continue;
            }
        };

        // added head hash as an take val , but still tree isnt configured 
        let info = get_info(repo_name, root, &head_hash)?;
        let tree = get_tree(repo_name, root, &head_hash)?;
        let commits = fetch_commits(repo_name, root)?;

        let data = RepoJson { info, tree, commits };
        
        let json = serde_json::to_string_pretty(&data)?;
        let file_path = format!("{root}/json/{}.json", repo_name);
        fs::write(&file_path, json)?;
        
        names.push(repo_name.to_string());

        let dest = format!("{root}/repo/{}", repo_name);
        let _ = fs::remove_dir_all(&dest);  
        fs::create_dir_all(&dest)?;

        let mut archive = Command::new("git").args(["-C", &format!("{root}/{}.git", repo_name), "archive", "HEAD"]).stdout(Stdio::piped()).spawn()?;

        Command::new("tar").args(["-x", "-C", &dest]).stdin(archive.stdout.take().unwrap()).status()?;
        
        archive.wait()?;
    }
    
    fs::write(format!("{root}/index.json"), serde_json::to_string(&names)?)?; // bruh i didnt had the format and it made {root}/index.json on dryruns :sobb:
    println!("all done");
    Ok(())
}