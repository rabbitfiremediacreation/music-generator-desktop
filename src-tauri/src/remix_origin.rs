//! The model behind the recording a remix or extension builds on.

use crate::{catalog::Selection, error::Result};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// A remix and every library song it was made from. `UNION` ends the walk if the links form a loop.
const SOURCES: &str = "WITH RECURSIVE source(id) AS (
        VALUES(?1)
        UNION SELECT json_extract(params,'$.remix.source_song_id') FROM songs JOIN source USING(id)
    ) SELECT engine,params,result_meta FROM source JOIN songs USING(id)";

/// Stored with the new song, because its source can be deleted. Remixes always run on ACE-Step,
/// so a chain of them has at most one other model: the one at its beginning.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemixOrigin {
    #[serde(skip_serializing_if = "Option::is_none")]
    engine: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    model_selection: Option<Selection>,
    /// Terms recorded with the source, in the form `audio_provenance` stores them.
    #[serde(skip_serializing_if = "Option::is_none")]
    output_usage: Option<Value>,
}

impl RemixOrigin {
    /// Follow the source songs until one names a model other than ACE-Step. Imported recordings,
    /// deleted sources and songs without a known model yield nothing.
    pub(crate) fn find(con: &Connection, source: &str) -> Result<Option<Self>> {
        let mut statement = con.prepare_cached(SOURCES)?;
        let mut rows = statement.query([source])?;
        while let Some(row) = rows.next()? {
            let params = crate::db::parse_json(row.get("params")?)?;
            let meta = row
                .get::<_, Option<String>>("result_meta")?
                .map(crate::db::parse_json)
                .transpose()?;
            let origin = Self::of(row.get("engine")?, &params, meta);
            if origin.is_some() {
                return Ok(origin);
            }
        }
        Ok(None)
    }

    /// Complete a remix saved before origins were stored, as long as its source still exists.
    pub(crate) fn restore(con: &Connection, params: &mut Value) -> Result<()> {
        if !params["remix"]["origin"].is_null() {
            return Ok(());
        }
        let Some(source) = params["remix"]["source_song_id"].as_str() else {
            return Ok(());
        };
        if let Some(origin) = Self::find(con, source)? {
            params["remix"]["origin"] = serde_json::to_value(origin)?;
        }
        Ok(())
    }

    fn of(engine: Option<String>, params: &Value, meta: Option<Value>) -> Option<Self> {
        if let Ok(saved) = Self::deserialize(&params["remix"]["origin"]) {
            return Some(saved);
        }
        let model_selection = Selection::deserialize(&params["model_selection"]).ok();
        let provider = model_selection
            .as_ref()
            .map(|selection| selection.provider.as_str())
            .or(engine.as_deref())?;
        if matches!(provider, "ace-step" | "acestep_cpp") {
            return None;
        }
        Some(Self {
            engine,
            model_selection,
            output_usage: meta
                .map(|mut meta| meta["output_usage"].take())
                .filter(|usage| !usage.is_null()),
        })
    }
}

#[cfg(test)]
mod tests;
