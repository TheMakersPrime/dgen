use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
pub struct DgenArgs {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Run the code generation
    Build,

    /// Run watch, continuously listen to file changes and re-rerun the code generation
    Watch,

    /// Remove all data generated through dgen
    Clean,
}
