use clap::{Arg, Command};
use rusqlite::{Connection, Result};

pub fn command() -> Command {
    Command::new("init")
        .about("Initializes the database.")
        .arg(
            Arg::new("path")
                .help("The path to the database file.")
                .required(true),
        )
}

pub fn handle_command(matches: &clap::ArgMatches) -> Result<()> {
    if let Some(path) = matches.get_one::<String>("path") {
        println!("Initializing database {}", path);
        let conn = Connection::open(path)?;
        create_table(&conn)?;
    }
    Ok(())
}

fn create_table(conn: &Connection) -> Result<()> {
    conn.execute(
        "CREATE TABLE IF NOT EXISTS location (
            id INTEGER PRIMARY KEY,
            name TEXT NOT NULL,
            score FLOAT NOT NULL DEFAULT 1,
            updated_at INTEGER
        )",
        [],
    )?;
    Ok(())
}
