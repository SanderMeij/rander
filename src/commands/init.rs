use clap::Command;
use rusqlite::{Connection, Result};

pub fn command() -> Command {
    Command::new("init").about("Initializes the database.")
}

pub fn handle_command(conn: Connection) -> Result<()> {
    create_table(&conn)?;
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
