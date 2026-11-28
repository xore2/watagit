//ok so imma gonna write my own git bec microsoft sucks github doesnt imma gonna host it on my i3 7020u local server

use std::env;
use std::process::Command;

fn main() {
    let raw = env::args().last().unwrap_or_default(); // we are taking the last git command frm cli
    eprintln!("{raw}");
    let (service , repo_arg) = if raw.starts_with("git-receive-pack") {
        ("git-receive-pack", raw.trim_start_matches("git-receive-pack ").trim_matches('\'')) 
    } else if raw.starts_with("git-upload-pack") {
        ("git-upload-pack", raw.trim_start_matches("git-upload-pack ").trim_matches('\''))
    } else {
        eprintln!("dev hasnt finished his homework to add {raw} lol");
    std::process::exit(1);
    };

    let repo_pwd = format!("/srv/git/{repo_arg}");  // bare repo path , rn its  hardcoded 
    eprintln!("{:?} , {:?}", service , repo_pwd );
    let status = Command::new(service).arg(&repo_pwd).status().expect("cant spawn the git service");
} 