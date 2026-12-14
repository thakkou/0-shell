use std::process::Command;
use std::collections::HashSet;

pub static mut LAST_EXIT_STATUS: i32 = 0;
// exitstatus vs exitcode ?!

pub fn execute(command: &str, args: &[String]) {
    match command {
        "exit" => {
            let status = args.first()
                .and_then(|arg| arg.parse::<i32>().ok())
                .unwrap_or(0);

            std::process::exit(status);
        },

        "cd" => {
            // Implement cd internally
        },

        s if command_exists(s) => {
            let status = Command::new("./target/debug/".to_string() + command)
                .args(args)
                .status();
        
            match status {
                Ok(status) => {
                    unsafe {
                        LAST_EXIT_STATUS = status.code().unwrap_or(1);
                    }
                    // println!("Exit status: {}", status);
                }
                Err(err) => {
                    eprintln!("Failed to execute {}: {}", command, err);
                }
            }
        }

        _ => {
            println!("Command '{}' not found", command);
        }
    }
}

pub fn command_exists(command: &str) -> bool {
    let commands = HashSet::from([
        "echo", "pwd", "ls", "cat", "cp", "rm", "mv", "mkdir"
    ]);
    commands.contains(command)
}