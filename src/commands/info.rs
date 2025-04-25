use chrono::{DateTime, Local};
use clap::{Arg, Command};
use rusqlite::{Connection, Result};

use crate::services::locations;

pub fn command() -> Command {
    Command::new("info")
        .about("Get info about a specific location.")
        .arg(
            Arg::new("name")
                .help("The name of the location.")
                .required(true),
        )
}

pub fn handle_command(conn: Connection, matches: &clap::ArgMatches) -> Result<()> {
    if let Some(name) = matches.get_one::<String>("name") {
        match locations::get_location_by_name(&conn, name).unwrap() {
            Some(location) => {
                let dt: DateTime<Local> =
                    DateTime::from(DateTime::from_timestamp(location.updated_at as i64, 0).unwrap());
                let custom_format = dt.format("%d-%m-%Y %H:%M");
                println!("Score: {:.2}, Last visit: {:}", location.score, custom_format);
            },
            None => println!("No previous visit found."),
        }
    }
    Ok(())
}
