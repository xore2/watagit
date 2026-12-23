// ok so i have decided its gonna be the wrapper for my actual ssh git and expose a public api read only lol
use std::env;
use std::process::Command;
use std::fs;
// feat: added `std::time::Instant` for benchmarkin
use std::time::Instant;
// dropped git2 + tiny_http imports , unused here now
mod web;
mod tree;
mod diff;

// ok so i have decided no more extra shits , i will do everything in one binary :3
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let start_time = Instant::now();
    let args: Vec<String> = env::args().collect();
    let root = get_root("/etc/watagit.txt")?; 

    // keepin the operator for now , later gonna swap with err print , and maybe the later will never come T~T

     if args.get(1).map(|s| s.as_str()) == Some("clone") {
        let Some(url) = args.get(2) else {
            println!(">> the url must be valid");
        std::process::exit(1);
        };

        let repo_name = url.split('/').last().unwrap_or("unknown").trim_end_matches(".git");
        
        let repo_pwd = format!("{}/{}.git", root, repo_name);
        
            println!(" >> Cloning repo frm {url}"); // consise msg bec when debuggin no one wants cute msgs :skull:
        Command::new("git").arg("clone").arg("--mirror").arg(url).arg(format!("{root}/{repo_name}.git")).status().expect("diee mf"); 

            println!(" >> x ");
// waiiitt i could have made an array without writting those atgs() a few 100 times :sob:
        Command::new("git").arg("-C").arg(&repo_pwd).arg("config").arg("core.hooksPath").arg(&format!("{}/hooks", root)).status().expect("idc");
        
        // std::process::exit(1); 
    }
    
    if args.get(1).map(|s| s.as_str()) == Some("help") {
        
        println!("helps incomin");
        std::process::exit(1);
    }

    println!(">> dump is called ");
    web::dump(&root)?; // added ? to handle the results (it was painful with the warning)
    // here web::dump() returns () 
        let duration = start_time.elapsed();
        eprintln!("\x1b[36m[watagit]\x1b[0m Processed repo(s) in \x1b[32m{:.3}s\x1b[0m", duration.as_secs_f64());
        return Ok(());
}

fn get_root(path: &str) -> Result<String, Box<dyn std::error::Error>> {
 
     if !std::path::Path::new(path).exists() {
        return Err(format!("path => {path} doesnt exist bruh , run the installer first :3").into());
     }
     // wait i couldve used path directly 
    let root = fs::read_to_string(format!("{path}"))?.trim().to_string();  
    Ok(root)
}