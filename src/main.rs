use std::io::{self, Write};

mod utilities;
mod commands;

use crossterm::style::Stylize;
use utilities::read::*;

fn main() {
    let mut input = String::new();
    loop {
        // 1. Prompt
        print!("{}{} ", utilities::pwd::get_pwd(), "$".yellow().bold());
        io::stdout().flush().unwrap(); // use ? instead

        // 2. Read the line from stdin
        input.clear();
        match read_prompt_line().unwrap() { // use ? instead
            ReadResult::Eof => {
                println!("exit");
                break;
            }
            ReadResult::Line(line) => {
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    continue;
                }
                input = trimmed.to_string();
                let args = utilities::lexer::parse_arguments(&input).unwrap();
        
                let name = &args[0];
                match commands::command_resolver(name) {
                    None => println!("Command '{}' not found", name),
                    Some(v) => {
                        (v.callback)(args.iter().skip(1).cloned().collect());
                    },
                }
            }
        }
    }
}