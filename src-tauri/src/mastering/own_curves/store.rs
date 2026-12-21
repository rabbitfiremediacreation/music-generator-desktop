//! Own curves in the library.
use super::{usable, Curve, OwnCurve};
use crate::{
    db::Database,
    error::{message, Result},
    mastering::Options,
    types::now,
};
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use uuid::Uuid;

const LONGEST_NAME: usize = 60;

/// An own curve as people and agents see it.
#[derive(Debug, Serialize, PartialEq)]
pub(crate) struct Entry {
    pub id: Uuid,
    pub name: String,
}

/// `name` without surrounding spaces, if it fits on one line.
fn cleaned(name: &str) -> Result<&str> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > LONGEST_NAME || name.contains(char::is_control) {
        return Err(message("master_curve_name"));
    }
    Ok(name)
}

impl Database {
    /// All own curves by name.
    pub(crate) fn master_curves(&self) -> Result<Vec<Entry>> {
        let con = self.lock();
        let mut stmt =
            con.prepare("SELECT id,name FROM master_curves ORDER BY name COLLATE NOCASE,name")?;
        let rows = stmt.query_map([], |row| Ok((row.get::<_, String>(0)?, row.get(1)?)))?;
        rows.map(|row| {
            let (id, name) = row?;
            let id = Uuid::parse_str(&id).map_err(|error| message(error.to_string()))?;
            Ok(Entry { id, name })
        })
        .collect()
    }

    /// Refuse a name that a new curve could not get, before its songs are measured.
    pub(super) fn check_curve_name(&self, name: &str) -> Result<()> {
        let taken: bool = self.lock().query_row(
            "SELECT EXISTS(SELECT 1 FROM master_curves WHERE name=?1)",
            [cleaned(name)?],
            |row| row.get(0),
        )?;
        if taken {
            return Err(message("master_curve_name_taken"));
        }
        Ok(())
    }

    pub(super) fn add_master_curve(&self, name: &str, levels: &Curve) -> Result<Entry> {
        let (id, name) = (Uuid::new_v4(), cleaned(name)?);
        let added = self.lock().execute(
            "INSERT INTO master_curves(id,name,levels,created_at) VALUES(?1,?2,?3,?4)
             ON CONFLICT(name) DO NOTHING",
            params![id.to_string(), name, serde_json::to_string(levels)?, now()],
        )?;
        if added == 0 {
            return Err(message("master_curve_name_taken"));
        }
        Ok(Entry {
            id,
            name: name.into(),
        })
    }

    pub(super) fn rename_master_curve(&self, id: Uuid, name: &str) -> Result<()> {
        let (id, name) = (id.to_string(), cleaned(name)?);
        let con = self.lock();
        let taken: bool = con.query_row(
            "SELECT EXISTS(SELECT 1 FROM master_curves WHERE name=?1 AND id<>?2)",
            [name, &id],
            |row| row.get(0),
        )?;
        if taken {
            return Err(message("master_curve_name_taken"));
        }
        match con.execute("UPDATE master_curves SET name=?1 WHERE id=?2", [name, &id])? {
            0 => Err(message("master_curve_unknown")),
            _ => Ok(()),
        }
    }

    /// Forget a curve. Masters and queued jobs made with it keep its values.
    pub(super) fn delete_master_curve(&self, id: Uuid) -> Result<()> {
        self.lock()
            .execute("DELETE FROM master_curves WHERE id=?1", [id.to_string()])?;
        Ok(())
    }

    /// `options` with the stored values of the own curve they name, whatever values came along.
    pub(crate) fn resolve_curve(&self, options: Options) -> Result<Options> {
        let Some(OwnCurve { id, .. }) = options.curve else {
            return Ok(options);
        };
        if options.style.is_some() {
            return Err(message("master_curve_style"));
        }
        let levels: String = self
            .lock()
            .query_row(
                "SELECT levels FROM master_curves WHERE id=?1",
                [id.to_string()],
                |row| row.get(0),
            )
            .optional()?
            .ok_or_else(|| message("master_curve_unknown"))?;
        let levels = serde_json::from_str(&levels)?;
        Ok(Options {
            curve: Some(OwnCurve { id, levels }),
            ..options
        })
    }
}

/// Take over the curves of the attached library `legacy`. A curve that is damaged, or whose name is
/// already in use here, stays behind, because the songs matter more.
pub(crate) fn import(con: &Connection) -> Result<()> {
    let mut stmt = con.prepare(
        "SELECT CAST(id AS TEXT),CAST(name AS TEXT),CAST(levels AS TEXT),CAST(created_at AS TEXT)
         FROM legacy.master_curves",
    )?;
    let mut rows = stmt.query([])?;
    while let Some(row) = rows.next()? {
        let text = |column| {
            row.get::<_, Option<String>>(column)
                .map(Option::unwrap_or_default)
        };
        let (id, name, levels, created) = (text(0)?, text(1)?, text(2)?, text(3)?);
        let Some((id, name)) = checked(&id, &name, &levels) else {
            tracing::warn!("A damaged target curve was not imported");
            continue;
        };
        con.execute(
            "INSERT OR IGNORE INTO master_curves(id,name,levels,created_at) VALUES(?1,?2,?3,?4)",
            params![id.to_string(), name, levels, created],
        )?;
    }
    Ok(())
}

/// ID and name of a stored curve, if the app could have written it.
fn checked<'a>(id: &str, name: &'a str, levels: &str) -> Option<(Uuid, &'a str)> {
    let id = Uuid::parse_str(id).ok()?;
    let name = cleaned(name).ok()?;
    let levels = serde_json::from_str(levels).ok()?;
    usable(&levels).then_some((id, name))
}
