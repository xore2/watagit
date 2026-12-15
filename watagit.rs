use std::process::Command;

fn main() {
    let mut cmd = Command::new("bash");
    let args: Vec<String> = env::args().collect();

}