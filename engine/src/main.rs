#![allow(unused)]
mod structs;
mod utils;

use clap::Parser;
use structs::dgen_args::{Command, DgenArgs};
use utils::command;
use utils::file;

use crate::utils::file::{find_project_root, get_worker_entry};

fn main() {
    let args = DgenArgs::parse();
    match args.command {
        Command::Build => {
            println!("Building...")
        }
        Command::Watch => {
            println!("Watching...")
        }
        Command::Clean => {
            println!("Cleaning...")
        }
    }

    match find_project_root() {
        Ok(path) => match get_worker_entry(path) {
            Ok(entry) => {
                if (command::does_dart_exists()) {
                } else {
                    println!("dart command not found in your path");
                }
            }
            Err(err) => println!("{err}"),
        },
        Err(err) => println!("{}", err),
    };
}
