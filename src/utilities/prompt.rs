use crossterm::style::Stylize;

use crate::utilities::execute::LAST_EXIT_STATUS;

pub fn prompt() -> String {
    let path = if let Ok(mut pwd) = std::env::var("PWD") {
        if let Ok(home) = std::env::var("HOME")
            && pwd.starts_with(pwd.as_str()) {
            pwd = pwd.replace(home.as_str(), "~");
        }
        pwd.cyan().bold().to_string()
    } else {
        String::new()
    };

    format!("{} {}{} ",
        unsafe {
            match LAST_EXIT_STATUS {
                0 => "•".green().to_string(),
                _ => "•".red().to_string()
            }
        },
        path,
        "$".yellow().bold().to_string()
    )
}