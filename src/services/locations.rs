use rusqlite::{Connection, Result, params};
use std::f64::consts::E;

#[derive(Debug, PartialEq, PartialOrd)]
pub struct Location {
    pub id: i32,
    pub name: String,
    pub score: f64,
    pub updated_at: f64,
    pub retrieved_at: f64,
}

impl Location {
    const HALF_LIFE: f64 = 60.0 * 60.0 * 24.0 * 30.0;

    pub fn from_record(row: &rusqlite::Row<'_>) -> rusqlite::Result<Self> {
        let score: f64 = row.get(2)?;
        let updated_at: f64 = row.get(3)?;
        let retrieved_at: f64 = row.get(4)?;

        Ok(Location {
            id: row.get(0)?,
            name: row.get(1)?,
            score: Self::calculate_score(score, updated_at, retrieved_at),
            updated_at,
            retrieved_at,
        })
    }

    fn calculate_score(score: f64, updated_at: f64, retrieved_at: f64) -> f64 {
        let l = f64::ln(2.0) / Self::HALF_LIFE;
        score * E.powf(-l * (retrieved_at - updated_at))
    }
}

pub fn get_all_locations(conn: &Connection) -> Vec<Location> {
    let query =
        conn.prepare("SELECT id, name, score, updated_at, unixepoch('subsec') FROM location");
    if let Ok(mut query) = query {
        let mapping = query.query_map([], |row| Location::from_record(row));
        if let Ok(mapping) = mapping {
            return mapping
                .collect::<Vec<Result<Location>>>()
                .into_iter()
                .filter_map(|r| r.ok())
                .collect::<Vec<_>>();
        }
    }
    return Vec::new();
}

pub fn get_location_by_name(conn: &Connection, name: &str) -> Result<Option<Location>> {
    let mut stmt = conn.prepare(
        "SELECT id, name, score, updated_at, unixepoch('subsec') FROM location WHERE name = ?1",
    )?;
    let mut rows = stmt.query(params![name])?;

    if let Some(row) = rows.next()? {
        Ok(Location::from_record(&row).ok())
    } else {
        Ok(None)
    }
}

pub fn create_location(conn: &Connection, name: &str) -> Result<()> {
    conn.prepare(
        "INSERT INTO location (name, score, updated_at) VALUES (?, 1, unixepoch('subsec'))",
    )?
    .execute(params![name])?;
    Ok(())
}

pub fn update_location(conn: &Connection, location: &Location) -> Result<()> {
    conn.execute(
        "UPDATE location SET score = ?, updated_at = ? WHERE id = ?",
        params![location.score, location.retrieved_at, location.id],
    )?;
    Ok(())
}
