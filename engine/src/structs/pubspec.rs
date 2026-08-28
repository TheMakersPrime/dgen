use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Pubspec {
    pub worker_entry: String,
}
