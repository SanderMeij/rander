use crate::{commands::get, services::cycle::{get_cycle, update_cycle}};
use clap::Command;
use rusqlite::{Connection, Result};

pub fn command() -> Command {
    let command = Command::new("previous").about("Cycle to the previous location");
    get::add_args(command)
}

pub fn handle_command(conn: Connection, matches: &clap::ArgMatches) -> Result<()> {
    let locations = get::get_ranking(&conn, matches).unwrap();
    let mut cycle = get_cycle(&conn)?;
    let timestamp = chrono::Utc::now().timestamp_millis();

    if cycle.updated_at < (timestamp - 1000) {
        cycle.value = 0;
    }

    if cycle.value == locations.len() {
        return Ok(());
    }

    println!("{}", locations[cycle.value]);

    cycle.value += 1;
    cycle.updated_at = timestamp;
    update_cycle(&conn, &cycle)?;

    Ok(())
}
