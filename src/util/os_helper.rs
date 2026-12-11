pub fn get_name() -> String {
    match whoami::realname() {
        Ok(name) if !name.is_empty() => name,
        Ok(_) => whoami::username().unwrap_or_else(|_| "unknown".into()),
        Err(_) => whoami::username().unwrap_or_else(|_| "Unknown".into()),
    }
}
