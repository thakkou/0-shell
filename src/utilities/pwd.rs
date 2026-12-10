pub fn get_pwd() -> String {
    if let Ok(mut pwd) = std::env::var("PWD") {
        if let Ok(home) = std::env::var("HOME")
            && pwd.starts_with(pwd.as_str()) {
            pwd = pwd.replace(home.as_str(), "~");
        }
        // print!("{} ", pwd);
        return pwd
    }
    String::new()
}