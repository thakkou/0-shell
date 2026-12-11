// use colored::*;
use crossterm::style::Stylize;

pub fn get_pwd() -> String {
    if let Ok(mut pwd) = std::env::var("PWD") {
        if let Ok(home) = std::env::var("HOME")
            && pwd.starts_with(pwd.as_str()) {
            pwd = pwd.replace(home.as_str(), "~");
        }
        return pwd.cyan().bold().to_string()
    }
    String::new()
}