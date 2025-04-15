mod commands;

use clap::{Command, Parser};
// use std::io::{self, BufRead};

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
        .subcommand(commands::init::command())
        .get_matches();

    let result = handle_command(&matches);
    if let Err(err) = result {
        eprintln!("Error: {}", err);
    }
}

fn handle_command(matches: &clap::ArgMatches) -> rusqlite::Result<()> {
    if let Some(matches) = matches.subcommand_matches("add") {
        return commands::add::handle_command(matches);
    } else if let Some(matches) = matches.subcommand_matches("init") {
        return commands::init::handle_command(matches);
    } else {
        return Ok(());
    }
}

// fn read_stdin() {
//     let args = Args::parse();
//     println!("Hello, {}!", args.name);
//     let stdin = io::stdin();
//     for line in stdin.lock().lines() {
//         let line = line.unwrap();
//         println!("Read line: {}", line);
//     }
// }
