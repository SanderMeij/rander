use crate::commands::get;
use clap::Command;
use rusqlite::{Connection, Result};

pub fn command() -> Command {
    let command = Command::new("previous").about("Get the ranking of locations.");
    get::add_args(command)
}

pub fn handle_command(conn: Connection, matches: &clap::ArgMatches) -> Result<()> {
    let locations = get::get_ranking(conn, matches);
    if let Ok(locations) = locations {
        println!("{}", locations.first().unwrap());
    }
    Ok(())
}
