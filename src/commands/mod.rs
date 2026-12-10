use std::collections::HashMap;
use std::sync::LazyLock;

mod echo;
mod cd;
mod ls;
mod pwd;
mod cat;
mod cp;
mod rm;
mod mv;
mod mkdir;
mod exit;

pub type Callback = fn(Vec<String>) -> i32;
// can use Result and ExitCode instead !
// used general boxed error instead !

#[allow(unused)] // for name
pub struct Command {
    pub name: &'static str,
    pub callback: Callback,
    // command needs help and description
}

static COMMANDS: LazyLock<HashMap<&str, Command>> = LazyLock::new(|| {
    HashMap::from([
        ("echo", Command { name: "echo", callback: echo::echo }),
        ("cd", Command { name: "cd", callback: cd::cd }),
        ("ls", Command { name: "ls", callback: ls::ls }),
        ("pwd", Command { name: "pwd", callback: pwd::pwd }),
        ("cat", Command { name: "cat", callback: cat::cat }),
        ("cp", Command { name: "cp", callback: cp::cp }),
        ("rm", Command { name: "rm", callback: rm::rm }),
        ("mv", Command { name: "mv", callback: mv::mv }),
        ("mkdir", Command { name: "mkdir", callback: mkdir::mkdir }),
        ("exit", Command { name: "exit", callback: exit::exit }),
    ])
});

// maybe put it in utils !
pub fn command_resolver(command: &str) -> Option<&Command> {    
    COMMANDS.get(command)
}