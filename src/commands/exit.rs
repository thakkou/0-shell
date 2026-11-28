pub fn exit(_args: Vec<String>) -> i32 {
    let code = 1;
    std::process::exit(code);
}


// How exit Determines the Status Code

// • With a valid integer (exit N). If you pass an integer between 0 and 255 (such as exit 0 or exit 1), the shell exits with that exact status code.
// • With no arguments (exit). Running exit on its own passes along the exit status of the command that ran immediately before it. (If no commands were run in that session, it defaults to 0).
// • With an out-of-range integer. Because POSIX shells store exit codes as an 8-bit unsigned integer (0–255), numbers outside this range wrap around using modulo 256 arithmetic:
// 	• exit 256 wraps around to 0.
// 	• exit 257 wraps around to 1.
// 	• exit -1 wraps around to 255.
// • With an invalid (non-numeric) argument. Passing a string like exit abc triggers a syntax error in the shell and typically exits with status 2 (in Bash/dash) or 1/255 depending on the specific shell.

// Common Conventions

// • 0. Success.
// • 1–125. General or application-specific errors.
// • 126–127. Reserved by the shell for permission denied (126) or command not found (127).
// • 128 and above. Reserved for processes terminated by fatal signals (128 + signal number, such as 130 for Ctrl+C / SIGINT).