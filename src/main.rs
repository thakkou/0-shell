use std::io::{self, Write};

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

        print!("{}", input);
    }
}
