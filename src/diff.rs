use std::process::Command;

const MC: u32 = 50; // people can easily change the val with it maybe i will later put it in main and make it an argument instead of const var lol

pub fn git_diff(repo_name: &str) -> Result<String, Box<dyn std::error::Error>> {
    let path = format!("/srv/git/{repo_name}.git");
    let output = Command::new("git").args(["-C", &path, "log", "-p", &format!("--max-count={}", MC.to_string())]).output()?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into());
    }
    let raw = String::from_utf8(output.stdout)?;
    Ok(format!("{{\"history\": {}}}", serde_json::to_string(&raw)?)) //wrapped in json lol
}