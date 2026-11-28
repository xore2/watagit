//ok so imma gonna write my own git bec microsoft sucks github doesnt imma gonna host it on my i3 7020u local server

use std::env;
use std::process::Command;

fn main() {
    let args: Vec<String> = env::args().collect();
    let root = if args.get(1).map(|s|  s.as_str()) == Some("-r")    // -r means --root btw 
    { args.get(2).cloned().unwrap_or("/srv/git".into())
    } else {
        "/srv/git".into()
    };

    let raw = env::var("SSH_ORIGINAL_COMMAND").ok().filter(|s| !s.is_empty()).unwrap_or_else(|| env::args().last().unwrap_or_default());
    // let raw = env::args().last().unwrap_or_default(); // we are taking the last git command frm cli
    eprintln!("{raw}");
    let (service , repo_arg) = if raw.starts_with("git-receive-pack") {
        ("git-receive-pack", raw.trim_start_matches("git-receive-pack ").trim_matches('\'')) 
    } else if raw.starts_with("git-upload-pack") {
        ("git-upload-pack", raw.trim_start_matches("git-upload-pack ").trim_matches('\''))
    } else {
        eprintln!("dev hasnt finished his homework to add {raw} lol");
    std::process::exit(1);
    };

    if repo_arg.is_empty() || repo_arg.starts_with('/') || repo_arg.split('/').any(|s| s == ".." || s.is_empty()) {
        eprintln!("invalid repo name bruhh");
        std::process::exit(1);
    }

    let repo_pwd = format!("{}/{repo_arg}", root.trim_end_matches('/'));  // bare repo path , but no more hardcoded
    eprintln!("{:?} , {:?}", service , repo_pwd );
    let status = Command::new(service).arg(&repo_pwd).status().expect("cant spawn the git service");
} 