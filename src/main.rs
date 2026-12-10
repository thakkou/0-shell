use std::io::{self, Write};

mod utilities;
mod commands;

fn main() {
    let mut input;
    loop {
        // 1. Prompt
        print!("{}$ ", utilities::pwd::get_pwd());
        io::stdout().flush().unwrap();

        // 2. Read the line from stdin
        input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("failed to read line.");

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