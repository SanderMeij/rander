use crate::services::locations;
use clap::{Arg, Command};
use rusqlite::{Connection, Result};

pub fn command() -> Command {
    Command::new("get")
        .about("Get the ranking of locations.")
        .arg(
            Arg::new("locations")
                .help("The name of the entry to add.")
                .num_args(1..)
                .required(true),
        )
        .arg(
            Arg::new("active")
                .long("active")
                .long_help("Active locations that are sorted on top by recency")
                .num_args(0..)
                .help("Active locations."),
        )
        .arg(
            Arg::new("exclude")
                .long("exclude")
                .long_help("Exclude locations from the ranking.")
                .num_args(0..)
                .help("Exclude locations."),
        )
}

pub fn handle_command(conn: Connection, matches: &clap::ArgMatches) -> Result<()> {
    let exclude_locations = matches
        .get_many::<String>("exclude")
        .unwrap_or_default()
        .map(|s| s.as_str())
        .collect::<Vec<_>>();

    let active_locations = matches
        .get_many::<String>("active")
        .unwrap_or_default()
        .map(|s| s.as_str())
        .collect::<Vec<_>>();

    let mut locations = matches
        .get_many::<String>("locations")
        .unwrap()
        .map(|s| s.as_str())
        .filter(|l| !exclude_locations.contains(l))
        .collect::<Vec<_>>();

    let visited_locations = locations::get_all_locations(&conn)?;
    locations.sort_by(|a, b| {
        let active_a = active_locations.contains(a);
        let active_b = active_locations.contains(b);
        let visited_a = visited_locations.iter().find(|&l| l.name == *a);
        let visited_b = visited_locations.iter().find(|&l| l.name == *b);

        if active_a && active_b {
            if visited_a.is_some() && visited_b.is_some() {
                return visited_b
                    .unwrap()
                    .updated_at
                    .partial_cmp(&visited_a.unwrap().updated_at)
                    .unwrap_or(std::cmp::Ordering::Equal);
            } else if visited_a.is_some() {
                return std::cmp::Ordering::Less;
            } else if visited_b.is_some() {
                return std::cmp::Ordering::Greater;
            }
            return std::cmp::Ordering::Equal;
        } else if active_a {
            return std::cmp::Ordering::Less;
        } else if active_b {
            return std::cmp::Ordering::Greater;
        } else if visited_a.is_some() && visited_b.is_some() {
            return visited_b
                .unwrap()
                .score
                .partial_cmp(&visited_a.unwrap().score)
                .unwrap_or(std::cmp::Ordering::Equal);
        } else if visited_a.is_some() {
            return std::cmp::Ordering::Less;
        } else if visited_b.is_some() {
            return std::cmp::Ordering::Greater;
        }

        std::cmp::Ordering::Equal
    });
    for location in locations {
        println!("{}", location);
    }
    Ok(())
}
