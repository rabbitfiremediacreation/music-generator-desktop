//! Own curves in the library.
use super::{Curve, OwnCurve};
use crate::{
    db::Database,
    error::{message, Result},
    mastering::Options,
    types::now,
};
use rusqlite::{params, OptionalExtension};
use serde::Serialize;
use uuid::Uuid;

const LONGEST_NAME: usize = 60;

/// An own curve as people and agents see it.
#[derive(Debug, Serialize, PartialEq)]
pub(crate) struct Entry {
    pub id: Uuid,
    pub name: String,
    /// Whether masters also follow the width of its songs.
    pub width: bool,
}

/// `name` without surrounding spaces, if it fits on one line.
pub(super) fn cleaned(name: &str) -> Result<&str> {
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
        let mut stmt = con.prepare(
            "SELECT id,name,side IS NOT NULL FROM master_curves ORDER BY name COLLATE NOCASE,name",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get(1)?, row.get(2)?))
        })?;
        rows.map(|row| {
            let (id, name, width) = row?;
            let id = Uuid::parse_str(&id).map_err(|error| message(error.to_string()))?;
            Ok(Entry { id, name, width })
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

    pub(super) fn add_master_curve(
        &self,
        name: &str,
        levels: &Curve,
        side: Option<f64>,
    ) -> Result<Entry> {
        let (id, name) = (Uuid::new_v4(), cleaned(name)?);
        let added = self.lock().execute(
            "INSERT INTO master_curves(id,name,levels,created_at,side) VALUES(?1,?2,?3,?4,?5)
             ON CONFLICT(name) DO NOTHING",
            params![
                id.to_string(),
                name,
                serde_json::to_string(levels)?,
                now(),
                side
            ],
        )?;
        if added == 0 {
            return Err(message("master_curve_name_taken"));
        }
        Ok(Entry {
            id,
            name: name.into(),
            width: side.is_some(),
        })
    }

    pub(crate) fn rename_master_curve(&self, id: Uuid, name: &str) -> Result<()> {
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
    pub(crate) fn delete_master_curve(&self, id: Uuid) -> Result<()> {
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
        let (levels, side): (String, _) = self
            .lock()
            .query_row(
                "SELECT levels,side FROM master_curves WHERE id=?1",
                [id.to_string()],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?
            .ok_or_else(|| message("master_curve_unknown"))?;
        let levels = serde_json::from_str(&levels)?;
        Ok(Options {
            curve: Some(OwnCurve { id, levels, side }),
            ..options
        })
    }
}
