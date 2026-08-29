use which::which;

pub fn does_dart_exists() -> bool {
    match which("dart") {
        Ok(_) => true,
        Err(_) => false,
    }
}
