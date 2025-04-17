mod commands;
mod services;

use clap::{Command, Parser};

/// Simple CLI Tool
#[derive(Parser, Debug)]
#[command(author, version, about)]
struct Args {
    #[arg(short, long)]
    name: String,
}

fn main() {
    let matches = Command::new("rander")
        .version("1.0")
        .author("Sander Meij")
        .subcommand(commands::add::command())
        .subcommand(commands::get::command())
        .subcommand(commands::init::command())
        .get_matches();

    let result = handle_command(&matches);
    if let Err(err) = result {
        eprintln!("Error: {}", err);
    }
}

fn handle_command(matches: &clap::ArgMatches) -> rusqlite::Result<()> {
    match matches.subcommand() {
        Some(("add", sub_m)) => commands::add::handle_command(sub_m),
        Some(("get", _)) => commands::get::handle_command(),
        Some(("init", sub_m)) => commands::init::handle_command(sub_m),
        _ => Ok(()), // default case if no subcommand is matched
    }
}

