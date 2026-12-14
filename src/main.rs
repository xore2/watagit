// ok so i have decided its gonna be the wrapper for my actual ssh git and expose a public api read only lol
use std::env;
use std::process::Command;
// dropped git2 + tiny_http imports , unused here now
mod web;
mod tree;
mod diff;
// i have been debuggin my diff.rs and web.rs for like 10mins, js to discover tht i havent added it to mod lol

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();

    if args.get(1).map(|s| s.as_str()) == Some("-r") {
        let root = args.get(2).cloned().unwrap_or_else(|| "/srv/git".to_string()); // def pwd
        web::dump(&root)?; // added ? to handle the results (it was painful with the warning)
        return Ok(());
        println!("youre shit")
    }
    std::process::exit(1);
}