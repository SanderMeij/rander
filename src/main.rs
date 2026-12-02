mod commands;
mod services;

use std::{fs, path::Path};

use clap::{Arg, Command, Parser};
use dirs::state_dir;
use rusqlite::Connection;

#[derive(Parser, Debug)]
#[command(author, version, about)]
struct Args {
    #[arg(short, long)]
    name: String,
}

fn main() {
    let matches = Command::new("rander")
        .version("1.0")
        .author("Sander Meij")
        .arg(
            Arg::new("name")
                .help("The name of the database")
                .required(true),
        )
        .subcommand(commands::add::command())
        .subcommand(commands::get::command())
        .subcommand(commands::info::command())
        .subcommand(commands::previous::command())
        .get_matches();

    let result = handle_command(&matches);
    if let Err(err) = result {
        eprintln!("Error: {}", err);
    }
}

fn handle_command(matches: &clap::ArgMatches) -> rusqlite::Result<()> {
    if let Some(name) = matches.get_one::<String>("name") {
        // dirs::state_dir is not available on macOS; use its local data directory.
        let state = std::env::var_os("XDG_STATE_HOME")
            .map(std::path::PathBuf::from)
            .filter(|path| path.is_absolute())
            .or_else(state_dir)
            .or_else(dirs::data_local_dir)
            .expect("Unable to locate a state directory");
        let db_file = format!("{}/rander/{}.db", state.display(), name);
        let db_file_path = Path::new(&db_file);
        let new_db = !db_file_path.exists();
        if new_db {
            fs::create_dir_all(db_file_path.parent().unwrap()).unwrap();
        }
        let conn = Connection::open(db_file).unwrap();
        if new_db {
            services::init::init_db(&conn)?;
        }

        return match matches.subcommand() {
            Some(("add", sub_m)) => commands::add::handle_command(conn, sub_m),
            Some(("get", sub_m)) => commands::get::handle_command(&conn, sub_m),
            Some(("info", sub_m)) => commands::info::handle_command(conn, sub_m),
            Some(("previous", sub_m)) => commands::previous::handle_command(conn, sub_m),
            _ => Ok(()),
        };
    }
    Ok(())
}
