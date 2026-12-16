// ok so i have decided its gonna be the wrapper for my actual ssh git and expose a public api read only lol
use std::env;
use std::process::Command;
use std::fs;
use std::io::Error;
// dropped git2 + tiny_http imports , unused here now
mod web;
mod tree;
mod diff;

// ok so i have decided no more extra shits , i will do everything in one binary :3
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();

    if args.get(1).map(|s| s.as_str()) == Some("-r") {
        let root = args.get(2).cloned().unwrap_or_else(|| "/srv/git".to_string()); // def pwd
        web::dump(&root)?; // added ? to handle the results (it was painful with the warning)
        return Ok(());
    } else if args.get(1).map(|s| s.as_str()) == Some("clone") {
        let Some(url) = args.get(2) else {
            println!(">> the url must be valid");
            std::process::exit(1);
        };
        let status = Command::new("git").arg("clone").arg("--mirror").arg(url).status().expect("diee mf"); 
        // ahh forgot to add .expect() handiling all cases sucks 
        std::process::exit(status.code().unwrap_or(1));
    }
    println!("{:#?}", get_root("/etc/watagit.txt"));
    std::process::exit(1);
}

fn get_root(path: &str) -> Result<String, Box<dyn std::error::Error>> {
 
     if !std::path::Path::new(path).exists() {
        return Err("path => {path} doesnt exist bruh , run the installer first :3".into());
     }
    let root = fs::read_to_string("{path}")?;
    Ok(root)
}