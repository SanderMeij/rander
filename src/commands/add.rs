use clap::{Arg, Command};
use rusqlite::{Connection, Result};
use crate::services::locations;

pub fn command() -> Command {
    Command::new("add")
        .about("Add an entry or increase it's value if it already exists.")
        .arg(
            Arg::new("name")
                .help("The name of the entry to add.")
                .required(true),
        )
}

pub fn handle_command(conn: Connection, matches: &clap::ArgMatches) -> Result<()> {
    if let Some(name) = matches.get_one::<String>("name") {
        match locations::get_location_by_name(&conn, name)? {
            Some(mut location) => {
                location.score += 1.0;
                locations::update_location(&conn, &location)?;
            }
            None => {
                locations::create_location(&conn, name)?;
            }
        }
    }
    Ok(())
}
