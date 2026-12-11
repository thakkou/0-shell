use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use crossterm::terminal::{disable_raw_mode, enable_raw_mode};
use std::io::{self, Write};
// use std::process::Command;

pub enum ReadResult {
    Line(String),
    Eof,
}

pub fn read_prompt_line() -> io::Result<ReadResult> {
    // prompt: &str
    // print!("{}", prompt);
    io::stdout().flush()?;

    enable_raw_mode()?;
    let mut input = String::new();

    let result = loop {
        // Wait for the next key press
        if let Event::Key(key) = event::read()? {
            if key.kind != KeyEventKind::Press {
                continue;
            }

            match (key.code, key.modifiers) {
                // Ctrl+D: Exit only if buffer is empty; otherwise ignore it!
                (KeyCode::Char('d'), KeyModifiers::CONTROL) => {
                    if input.is_empty() {
                        print!("\r\n");
                        io::stdout().flush()?;
                        break Ok(ReadResult::Eof);
                    }
                }
                // Ctrl+C: Print ^C, clear line, and return an empty command
                (KeyCode::Char('c'), KeyModifiers::CONTROL) => {
                    print!("^C\r\n");
                    io::stdout().flush()?;
                    break Ok(ReadResult::Line(String::new()));
                }
                // Enter: Finish reading the line
                (KeyCode::Enter, _) => {
                    print!("\r\n");
                    io::stdout().flush()?;
                    break Ok(ReadResult::Line(input));
                }
                // Backspace: Works anytime—even after pressing Ctrl+D!
                (KeyCode::Backspace, _) => {
                    if input.pop().is_some() {
                        print!("\x08 \x08");
                        io::stdout().flush()?;
                    }
                }
                // Regular characters
                (KeyCode::Char(c), _) => {
                    input.push(c);
                    print!("{}", c);
                    io::stdout().flush()?;
                }
                _ => {}
            }
        }
    };

    // Always restore normal terminal mode before returning
    disable_raw_mode()?;
    result
}