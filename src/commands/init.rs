use clap::{Arg, Command};
use rusqlite::{Connection, Result};

// Enum with types

#[derive(Debug, Clone, ValueEnum, Default, Serialize)]
pub enum Type {
    #[default]
    File,
    Workspace,
}

impl Type {
    pub fn values() -> impl Fn(&str) -> Result<Self, String> {
        move |s| match s {
            "workspace" => Ok(Type::Workspace),
            "file" => Ok(Type::File),
            _ => Err(format!("invalid value: {}", s)),
        }
    }
}

pub fn command() -> Command {
    Command::new("init").about("Initializes the database.")
        .arg(
            Arg::new("type")
                .help("The type of locations")
                .long("type")
                .long_help("The type of locations to search for in the file system.")
                .required(true)
                .value_parser(Type::values())
        )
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
