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

pub fn handle_command(matches: &clap::ArgMatches) -> Result<()> {
    if let Some(name) = matches.get_one::<String>("name") {
        let conn = Connection::open("test.db").unwrap();
        match locations::get_location_by_name(&conn, name)? {
            Some(mut location) => {
                println!("{}'s score increased from {} to {}", location.name, location.score, location.score + 1.0);
                location.score += 1.0;
                locations::update_location(&conn, &location)?;
            }
            None => {
                println!("{} added with a score of 1", name);
                locations::create_location(&conn, name)?;
            }
        }
    }
    Ok(())
}
