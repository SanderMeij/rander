use clap::{Arg, Command};
use rusqlite::{Connection, Result, params};
use std::f64::consts::E;

#[derive(Debug)]
struct Location {
    id: i32,
    // name: String,
    score: f64,
    updated_at: f64,
    retrieved_at: f64,
}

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
        println!("{}'s score increased from 0 to 1", name);
        let conn = Connection::open("test.db").unwrap();
        let _location = get_location_by_name(&conn, name);
    }
    Ok(())
}

fn get_location_by_name(conn: &Connection, name: &str) -> Result<Option<Location>> {
    let mut stmt = conn.prepare(
        "SELECT id, score, updated_at, unixepoch('subsec') FROM location WHERE name = ?1",
    )?;
    let mut rows = stmt.query(params![name])?;

    if let Some(row) = rows.next()? {
        let location = Location {
            id: row.get(0)?,
            score: row.get(1)?,
            updated_at: row.get(2)?,
            retrieved_at: row.get(3)?,
        };
        // let l = f64::ln(2.0) / (60.0 * 60.0 * 3600.0);
        let l = f64::ln(2.0) / (60.0);
        let score = location.score * E.powf(-l * (location.retrieved_at - location.updated_at)) + 1.0;
        conn.execute(
            "UPDATE location SET score = ?2, updated_at = ?3 WHERE id = ?1",
            params![location.id, score, location.retrieved_at],)?;
        Ok(Some(location))
    } else {
        conn.prepare("INSERT INTO location (name, updated_at) VALUES (?, unixepoch('subsec'))")?
            .execute(params![name])?;
        Ok(None)
    }
}
