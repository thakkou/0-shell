fn main() {
    match std::env::current_dir() {
        Ok(path) => println!("{}", path.display()),
        Err(err) => {
            eprintln!("pwd: {}", err);
            std::process::exit(1);
        }
    }
}