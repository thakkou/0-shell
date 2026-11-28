use std::io::{self, Write};

mod commands;

fn main() {
    let mut input;
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();
        input = String::new();
    
        // Read the line from stdin
        io::stdin()
            .read_line(&mut input)
            .expect("failed to read line.");

        let args = parse_arguments(&input).unwrap();

        let name = &args[0];
        match commands::command_resolver(name) {
            None => println!("Command '{}' not found", name),
            Some(v) => {
                (v.callback)(args.iter().skip(1).cloned().collect());
            },
        }
    }
}

// shell argument lexer
pub fn parse_arguments(input: &str) -> Result<Vec<String>, String> {
    #[derive(PartialEq)]
    enum Quote {
        None,
        Single,
        Double,
    }

    let mut args = Vec::new();
    let mut current = String::new();

    let mut quote = Quote::None;
    let mut escaped = false;
    let mut started = false;

    for c in input.chars() {
        if escaped {
            current.push(c);
            escaped = false;
            started = true;
            continue;
        }

        match quote {
            Quote::None => match c {
                '\\' => {
                    escaped = true;
                    started = true;
                }
                '\'' => {
                    quote = Quote::Single;
                    started = true;
                }
                '"' => {
                    quote = Quote::Double;
                    started = true;
                }
                c if c.is_whitespace() => {
                    if started {
                        args.push(std::mem::take(&mut current));
                        started = false;
                    }
                }
                _ => {
                    current.push(c);
                    started = true;
                }
            },

            Quote::Single => {
                if c == '\'' {
                    quote = Quote::None;
                } else {
                    current.push(c);
                }
            }

            Quote::Double => match c {
                '"' => quote = Quote::None,
                '\\' => escaped = true,
                _ => current.push(c),
            },
        }
    }

    if escaped {
        return Err("Trailing escape character".to_string());
    }

    if quote != Quote::None {
        return Err("Unclosed quote".to_string());
    }

    if started {
        args.push(current);
    }

    Ok(args)
}