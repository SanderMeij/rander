mod commands;
mod services;

use clap::{Arg, Command, Parser};
use dirs::state_dir;
use rusqlite::Connection;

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
        .arg(
            Arg::new("name")
                .help("The name of the database")
                .required(true),
        )
        .subcommand(commands::add::command())
        .subcommand(commands::get::command())
        .subcommand(commands::info::command())
        .subcommand(commands::init::command())
        .subcommand(commands::previous::command())
        .get_matches();

    let result = handle_command(&matches);
    if let Err(err) = result {
        eprintln!("Error: {}", err);
    }
}

fn handle_command(matches: &clap::ArgMatches) -> rusqlite::Result<()> {
    if let Some(name) = matches.get_one::<String>("name") {
        let path = format!("{}/rander/{}.db", state_dir().unwrap().display(), name);
        let conn = Connection::open(path).unwrap();
        return match matches.subcommand() {
            Some(("add", sub_m)) => commands::add::handle_command(conn, sub_m),
            Some(("get", sub_m)) => commands::get::handle_command(&conn, sub_m),
            Some(("info", sub_m)) => commands::info::handle_command(conn, sub_m),
            Some(("init", _)) => commands::init::handle_command(conn),
            Some(("previous", sub_m)) => commands::previous::handle_command(conn, sub_m),
            _ => Ok(()),
        };
    }
    Ok(())
}
