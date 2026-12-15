use std::process::Command;
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    // haha copy-ing frm main.rs  
    if args.get(1).map(|s| s.as_str()) == Some("clone") && args.get(2).map(|s| s.as_str()) == Some("--mirror")  {

    let Some(url) = args.get(3) else {
            std::process::exit(1);
        };
        let status = Command::new("git").arg("clone").arg("--mirror").arg(url).status().expect("diee mf"); // ahh forgot to add .expect() handiling all cases sucks 
        std::process::exit(status.code().unwrap_or(1));
    }
}