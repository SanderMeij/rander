use crate::services::locations;
use clap::Command;
use rusqlite::{Connection, Result};
use std::io::{self, BufRead};

pub fn command() -> Command {
    Command::new("get").about("Get the ranking of locations.")
}

pub fn handle_command() -> Result<()> {
    let lines = read_stdin_lines().unwrap();
    let conn = Connection::open("test.db").unwrap();
    let mut locations = locations::get_all_locations(&conn)?;
    locations.sort_by(|a, b| {
        let a_contains = lines.contains(&a.name);
        let b_contains = lines.contains(&b.name);
        if a_contains && b_contains {
            b.updated_at
                .partial_cmp(&a.updated_at)
                .unwrap_or(std::cmp::Ordering::Equal)
        } else if a_contains {
            std::cmp::Ordering::Less
        } else if b_contains {
            std::cmp::Ordering::Greater
        } else {
            b.score
                .partial_cmp(&a.score)
                .unwrap_or(std::cmp::Ordering::Equal)
        }
    });
    for location in locations {
        // println!("{}: {:.9}", location.name, location.score);
        println!("{}", location.name);
    }
    Ok(())
}

fn read_stdin_lines() -> io::Result<Vec<String>> {
    let stdin = io::stdin();
    let lines = stdin.lock().lines().collect::<Result<_, _>>()?;
    Ok(lines)
}
