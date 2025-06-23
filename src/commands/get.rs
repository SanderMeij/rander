use std::cmp::Ordering;
use std::collections::HashSet;

use crate::services::locations::{self, Location};
use clap::{Arg, Command};
use rusqlite::{Connection, Result};

pub fn command() -> Command {
    let command = Command::new("get")
        .about("Get the ranking of locations.");
    add_args(command)
}

pub fn add_args(command: Command) -> Command {
    command
        .arg(
            Arg::new("locations")
                .help("Possible locations.")
                .long("locations")
                .long_help("The possible locations to rank.")
                .num_args(0..),
        )
        .arg(
            Arg::new("active")
                .help("Active locations.")
                .long("active")
                .long_help("Active locations that are sorted on top by recency")
                .num_args(0..),
        )
        .arg(
            Arg::new("exclude")
                .help("Exclude locations.")
                .long("exclude")
                .long_help("Exclude locations from the ranking.")
                .num_args(0..),
        )
}

pub fn handle_command(conn: &Connection, matches: &clap::ArgMatches) -> Result<()> {
    let locations = get_ranking(conn, matches);
    if let Ok(locations) = locations {
        for location in locations {
            println!("{}", location);
        }
    }
    Ok(())
}

pub fn get_ranking(conn: &Connection, matches: &clap::ArgMatches) -> Result<Vec<String>> {
    let mut visited_locations = locations::get_all_locations(conn)?;

    let exclude_locations = matches
        .get_many::<String>("exclude")
        .unwrap_or_default()
        .collect::<HashSet<&String>>();

    let active_locations = matches
        .get_many::<String>("active")
        .unwrap_or_default()
        .collect::<HashSet<_>>();

    let locations = matches.get_many::<String>("locations");
    match locations {
        Some(locations) => {
            let mut locations = locations.map(|l| l.to_string())
                .filter(|l| !exclude_locations.contains(&l))
                .collect::<Vec<_>>();
            order_with_available(&mut locations, &visited_locations, &active_locations);
            Ok(locations)
        },
        None => {
            visited_locations = visited_locations.into_iter().filter(|l| !exclude_locations.contains(&l.name)).collect();
            order_with_visited(&mut visited_locations, &active_locations);
            let locations = visited_locations.iter().map(|l| l.name.to_string()).collect::<Vec<_>>();
            Ok(locations)
        }
    }
}

fn order_with_available(locations: &mut Vec<String>, visited_locations: &[Location], active_locations: &HashSet<&String>) {
    locations.sort_by(|a, b| {
        let visited_a = visited_locations.iter().find(|&l| l.name == *a);
        let visited_b = visited_locations.iter().find(|&l| l.name == *b);

        return match (active_locations.contains(a), active_locations.contains(b)) {
            (true, true) => order_by_option(visited_a, visited_b, |va, vb| {
                vb.updated_at
                    .partial_cmp(&va.updated_at)
                    .unwrap_or(Ordering::Equal)
            }),
            (true, false) => Ordering::Less,
            (false, true) => Ordering::Greater,
            (false, false) => order_by_option(visited_a, visited_b, |va, vb| {
                vb.score.partial_cmp(&va.score).unwrap_or(Ordering::Equal)
            })
        };
    });
}

fn order_with_visited(visited_locations: &mut [Location], active_locations: &HashSet<&String>) {
    visited_locations.sort_by(|a, b| {
        match (active_locations.contains(&a.name), active_locations.contains(&b.name)) {
            (true, true) => b.updated_at.partial_cmp(&a.updated_at).unwrap_or(Ordering::Equal),
            (true, false) => Ordering::Less,
            (false, true) => Ordering::Greater,
            (false, false) => b.score.partial_cmp(&a.score).unwrap_or(Ordering::Equal),
        }
    });
}

fn order_by_option(
    a: Option<&Location>,
    b: Option<&Location>,
    closure: fn(&Location, &Location) -> Ordering,
) -> Ordering {
    return match (a, b) {
        (Some(a), Some(b)) => closure(a, b),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => Ordering::Equal,
    };
}
