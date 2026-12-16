// uses => "watagit clone <url>"  
use std::process::Command;
use std::env;
use std::fs;
use std::io;

fn main() {
    let args: Vec<String> = env::args().collect();
    let root = fs::read(/etc/watagit.txt)
    // ok so i will make my script paste root on /etc/environment hell yeah but wait 
    // i cant do insta update then , ahh it sucks , almost almost almost ,
    // oke i will use the /etc/watagit.txt T_T , i was so excited
    if args.get(1).map(|s| s.as_str()) == Some("clone") {
    let Some(url) = args.get(2) else {
            println!(">> the url must be valid");
            std::process::exit(1);
        };
        let status = Command::new("git").arg("clone").arg("--mirror").arg(url).status().expect("diee mf"); 
        // ahh forgot to add .expect() handiling all cases sucks 
        std::process::exit(status.code().unwrap_or(1));
    } else  {
        println!(">> watagit clone <url> \n >> currenly there arent any other");
    }
}