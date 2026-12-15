use std::process::Command;
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    // haha copy-ing frm main.rs  
    if args.get(1).map(|s| s.as_str()) == Some("clone") && args.get(2).map(|s| s.as_str()) == Some("--mirror")  {
        let mut cmd = Command::new("git").arg("clone").arg("--mirror").arg(args.get(3).map(|s| s.as_str()));
     std::process::exit(cmd.code().unwrap_or(1));
    }
}