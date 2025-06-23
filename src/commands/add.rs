use clap::{value_parser, Arg, Command};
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
        .arg(
            Arg::new("score")
                .help("The score to add.")
                .num_args(0..=1)
                .default_value("1")
                .value_parser(value_parser!(f64)),
        )
}

pub fn handle_command(conn: Connection, matches: &clap::ArgMatches) -> Result<()> {
    if let Some(name) = matches.get_one::<String>("name") {
        let score = matches.get_one::<f64>("score").unwrap();

        match locations::get_location_by_name(&conn, name)? {
            Some(mut location) => {
                location.score += score;
                locations::update_location(&conn, &location)?;
            }
            None => {
                locations::create_location(&conn, name)?;
            }
        }
    }
    Ok(())
}
