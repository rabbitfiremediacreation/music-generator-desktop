//! Takes own curves over from another library, attached as `legacy`.
use super::{plausible, store::cleaned, usable, Curve};
use crate::error::Result;
use rusqlite::{params, types::ValueRef, Connection, OptionalExtension, Row};
use serde_json::{json, Value};
use uuid::Uuid;

/// Two copies of a level may differ this much, in decibels, after they were written as text.
const ROUNDING_DB: f64 = 1e-6;

/// A stored curve that the app could have written.
struct Record {
    id: Uuid,
    name: String,
    levels: Curve,
    created: String,
    side: Option<f64>,
}

impl Record {
    /// Read every column as it is, because a damaged library may hold anything.
    fn read(row: &Row) -> Option<Self> {
        let text = |column| match row.get_ref(column) {
            Ok(ValueRef::Text(text)) => std::str::from_utf8(text).ok(),
            _ => None,
        };
        let levels = serde_json::from_str(text(2)?).ok()?;
        let side: Option<f64> = row.get(4).ok()?;
        (usable(&levels) && side.is_none_or(plausible)).then_some(Self {
            id: Uuid::parse_str(text(0)?).ok()?,
            name: cleaned(text(1)?).ok()?.into(),
            levels,
            created: text(3)?.into(),
            side,
        })
    }

    /// Whether the library holds this curve afterwards. One with the same name or ID stays.
    fn store(&self, con: &Connection) -> Result<bool> {
        let id = self.id.to_string();
        let added = con.execute(
            "INSERT OR IGNORE INTO master_curves(id,name,levels,created_at,side) VALUES(?1,?2,?3,?4,?5)",
            params![
                id,
                self.name,
                serde_json::to_string(&self.levels)?,
                self.created,
                self.side
            ],
        )?;
        Ok(added == 1 || holds(con, self.id, &self.levels)? == Some(true))
    }
}

/// Take over all curves and the choices of the imported masters. Gives the number of curves that
/// stayed behind, damaged or because their name or ID is in use, as the songs matter more.
pub(crate) fn import(con: &Connection) -> Result<usize> {
    let mut stmt =
        con.prepare("SELECT id,name,levels,created_at,side FROM legacy.master_curves")?;
    let mut rows = stmt.query([])?;
    let mut skipped = 0;
    while let Some(row) = rows.next()? {
        let stored = match Record::read(row) {
            Some(record) => record.store(con)?,
            None => false,
        };
        skipped += usize::from(!stored);
    }
    if skipped > 0 {
        tracing::warn!(skipped, "Some target curves were not imported");
    }
    detach_foreign(con)?;
    Ok(skipped)
}

/// Whether the curve `id` of the library has `levels`, or nothing if there is no such curve.
fn holds(con: &Connection, id: Uuid, levels: &Curve) -> Result<Option<bool>> {
    let stored = con
        .query_row(
            "SELECT levels FROM master_curves WHERE id=?1",
            [id.to_string()],
            |row| row.get::<_, String>(0),
        )
        .optional()?;
    Ok(stored.map(|stored| {
        serde_json::from_str::<Curve>(&stored)
            .is_ok_and(|stored| stored.equals(levels, ROUNDING_DB))
    }))
}

/// Masters that name a curve of this library by accident, with other levels than they were made
/// with, get an ID that no curve has. They keep their own levels and count as made with a deleted
/// curve, so their next run never takes the wrong one.
fn detach_foreign(con: &Connection) -> Result<()> {
    let mut renamed = Vec::new();
    for (column, path) in [("options", "/curve"), ("result", "/options/curve")] {
        let mut stmt = con.prepare(&format!("SELECT rowid,{column} FROM song_masters"))?;
        let mut rows = stmt.query([])?;
        let mut changes = Vec::new();
        while let Some(row) = rows.next()? {
            let text = row.get_ref(1)?.as_bytes().unwrap_or_default();
            let Ok(value) = serde_json::from_slice(text) else {
                continue;
            };
            if let Some(value) = detached(con, value, path, &mut renamed)? {
                changes.push((row.get::<_, i64>(0)?, value));
            }
        }
        for (master, value) in changes {
            con.execute(
                &format!("UPDATE song_masters SET {column}=?2 WHERE rowid=?1"),
                params![master, value],
            )?;
        }
    }
    Ok(())
}

/// `value` with a new ID for the curve at `path`, if the library has another curve with its ID.
/// `renamed` holds the new IDs so far, as the same curve gets the same one everywhere.
fn detached(
    con: &Connection,
    mut value: Value,
    path: &str,
    renamed: &mut Vec<(Uuid, Curve, Uuid)>,
) -> Result<Option<String>> {
    let Some(curve) = value.pointer_mut(path) else {
        return Ok(None);
    };
    let Some(id) = curve["id"].as_str().and_then(|id| Uuid::parse_str(id).ok()) else {
        return Ok(None);
    };
    let levels = serde_json::from_value(curve["levels"].clone()).unwrap_or_default();
    if holds(con, id, &levels)? != Some(false) {
        return Ok(None);
    }
    let known = renamed
        .iter()
        .find(|(old, known, _)| *old == id && known.equals(&levels, ROUNDING_DB));
    let new = known.map_or_else(Uuid::new_v4, |(_, _, new)| *new);
    if known.is_none() {
        renamed.push((id, levels, new));
    }
    curve["id"] = json!(new);
    Ok(Some(value.to_string()))
}
