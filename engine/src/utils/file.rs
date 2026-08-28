use anyhow::{Context, Result, anyhow};
use std::{
    env,
    fmt::format,
    fs, io,
    path::{Path, PathBuf},
};

use crate::structs::pubspec::{self, Pubspec};

pub fn find_project_root() -> Result<PathBuf> {
    let pubspec = "pubspec.yaml";
    let error_message = "Could not locate Project root";
    let mut current_dir = env::current_dir().with_context(|| error_message)?;

    for dir in current_dir.ancestors() {
        let candidate: PathBuf = dir.join(pubspec);

        if candidate.is_file() {
            return Ok(candidate);
        }
    }

    Err(anyhow!(error_message))
}

pub fn get_worker_entry(mut path: PathBuf) -> Result<String> {
    let error_message = "Failed to read pubspec.yaml";

    let content = fs::read_to_string(&path).with_context(|| error_message)?;
    let pubspec: Pubspec = serde_saphyr::from_str(&content)
        .with_context(|| "Did not find woker_entry defined in pubspec.yaml")?;

    path.pop();

    let worker_entry = path.join(PathBuf::from(pubspec.worker_entry));

    println!("{}", &worker_entry.to_string_lossy());
    Ok(String::from(worker_entry.to_string_lossy()))
}
