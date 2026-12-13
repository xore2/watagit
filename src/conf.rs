use std::fs;
use std::io;

pub fn root() -> String {
    match fs::read_to_string("/etc/watagit.txt") {
        Ok(c) => c,
        Err(_e) => String::from("/srv/gi") // auto gets back to def 
    }
}