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
        );",
        []

    )?;

    conn.execute(
        "CREATE TABLE IF NOT EXISTS cycle (
            value INTEGER NOT NULL DEFAULT 0,
            updated_at INTEGER
        );",
        []
    )?;
    conn.execute("INSERT INTO cycle (value, updated_at) VALUES (0, 0)", [])?;

    Ok(())
}
