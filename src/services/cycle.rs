use rusqlite::{params, Connection, Result};

#[derive(Debug, PartialEq, PartialOrd)]
pub struct Cycle {
    pub value: usize,
    pub updated_at: i64,
}

impl Cycle {
    pub fn from_record(row: &rusqlite::Row<'_>) -> rusqlite::Result<Self> {
        let value: usize = row.get(0)?;
        let updated_at: i64 = row.get(1)?;

        Ok(Cycle { value, updated_at })
    }
}

pub fn get_cycle(conn: &Connection) -> Result<Cycle, rusqlite::Error> {
    let cycle: Cycle = conn.query_row("SELECT value, updated_at FROM cycle", [], |row| {
        Cycle::from_record(row)
    })?;
    Ok(cycle)
}

pub fn update_cycle(conn: &Connection, cycle: &Cycle) -> Result<()> {
    conn.execute(
        "UPDATE cycle SET value = ?, updated_at = ?",
        params![cycle.value, cycle.updated_at],
    )?;
    Ok(())
}
