// ok so i have decided its gonna be the wrapper for my actual ssh git and expose a public api read only lol
use std::env;
use std::process::Command;
use git2::{Repository, TreeWalkMode, TreeWalkResult};
use tiny_http::{Server, Response, Header};
mod web;
mod tree;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.get(1).map(|s| s.as_str()) == Some("-p") {
        let port: u16 = args.get(2).and_then(|p| p.parse().ok()).unwrap_or(8080);
        web::run_web(port);  // -p refers to port btw
        return;
    }

    let root = if args.get(1).map(|s| s.as_str()) == Some("-r") {  // -r refers to root dir
        args.get(2).cloned().unwrap_or("/srv/git".into())
    } else {
        "/srv/git".into()  // its my def path for git for this proj also test path too lol
    };

    let raw = env::var("SSH_ORIGINAL_COMMAND")
        .ok()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| env::args().last().unwrap_or_default());

    let (service, repo_arg) = if let Some(rest) = raw.strip_prefix("git-receive-pack ") {
        ("git-receive-pack", rest.trim_matches('\''))
    } else if let Some(rest) = raw.strip_prefix("git-upload-pack ") {
        ("git-upload-pack", rest.trim_matches('\''))
    } else {
        eprintln!("dev hasnt finished his homework to add [{raw}] lol");
        std::process::exit(1);
    };

    if repo_arg.is_empty() || repo_arg.starts_with('/') || repo_arg.split('/').any(|s| s == ".." || s.is_empty())
    {
        eprintln!("repo name is not valid bruhh");
        std::process::exit(1);
    }

    let repo_pwd = format!("{}/{repo_arg}", root.trim_end_matches('/'));
    let status = Command::new(service).arg(&repo_pwd).status().expect("cant spawn git ");
    std::process::exit(status.code().unwrap_or(1));
}