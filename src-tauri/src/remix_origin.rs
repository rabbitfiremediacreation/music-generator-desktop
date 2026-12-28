//! The model behind the recording a remix or extension builds on, or behind the score a song follows.

use crate::{catalog::Selection, error::Result};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[cfg(test)]
pub(crate) mod fixture;
pub(crate) mod score;
#[cfg(test)]
mod tests;

/// The songs that already use a stored recording. Their sources say where it came from.
const USERS: &str = "SELECT id FROM main.songs WHERE CASE WHEN json_valid(params) THEN
    json_extract(params,'$.reference_audio')=?1 AND json_type(params,'$.remix')='object' END";

/// Walk from the first songs to their sources until an origin was stored, which may be `null`.
/// `UNION` ends the walk if the links form a loop. `CASE` keeps damaged JSON away from the JSON functions.
fn walk(first: &str) -> String {
    format!(
        "WITH RECURSIVE source(id) AS (
            {first}
            UNION SELECT CASE WHEN json_valid(params) THEN
                CASE WHEN json_type(params,'$.remix.origin') IS NULL
                    THEN json_extract(params,'$.remix.source_song_id') END END
            FROM main.songs JOIN source USING(id)
        ) SELECT engine,params,result_meta FROM source JOIN main.songs USING(id)"
    )
}

/// Stored with the new song, because its source can be deleted. Remixes always run on ACE-Step,
/// so a chain of them has at most one other model: the one at its beginning.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemixOrigin {
    #[serde(skip_serializing_if = "Option::is_none")]
    engine: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    model_selection: Option<Selection>,
    #[serde(skip_serializing_if = "Option::is_none")]
    output_usage: Option<OutputUsage>,
    /// The model behind the score of that recording, if another one wrote it.
    #[serde(skip_serializing_if = "Option::is_none")]
    score: Option<Box<RemixOrigin>>,
}

/// The terms `audio_provenance` recorded with the source.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct OutputUsage {
    text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    text_de: Option<String>,
    source_urls: Vec<String>,
}

impl RemixOrigin {
    /// The model behind a library song. Imported recordings, deleted songs and songs without
    /// a known model other than ACE-Step yield nothing.
    pub(crate) fn of_song(con: &Connection, id: &str) -> Result<Option<Self>> {
        Self::find(con, "VALUES(?1)", id)
    }

    /// The model behind a stored recording, as far as another song made from it still knows.
    pub(crate) fn of_recording(con: &Connection, id: &str) -> Result<Option<Self>> {
        Self::find(con, USERS, id)
    }

    /// The model itself, without the terms recorded with it.
    pub(crate) fn model(self) -> Option<Selection> {
        self.model_selection
            .or_else(|| self.engine.map(Selection::of_provider))
    }

    fn provider(&self) -> Option<&str> {
        let saved = self.model_selection.as_ref();
        saved
            .map(|selection| selection.provider.as_str())
            .or(self.engine.as_deref())
    }

    /// The model that wrote the score of the recording, if another one did.
    pub(crate) fn score_model(&self) -> Option<Selection> {
        self.score.clone().and_then(|origin| origin.model())
    }

    /// Complete a remix saved before origins were stored, as long as its source still exists.
    pub(crate) fn restore(con: &Connection, params: &mut Value) -> Result<()> {
        let remix = &params["remix"];
        if remix.get("origin").is_some() {
            return Ok(());
        }
        let Some(source) = remix["source_song_id"].as_str() else {
            return Ok(());
        };
        if let Some(origin) = Self::of_song(con, source)? {
            params["remix"]["origin"] = serde_json::to_value(origin)?;
        }
        Ok(())
    }

    fn find(con: &Connection, first: &str, id: &str) -> Result<Option<Self>> {
        let mut statement = con.prepare_cached(&walk(first))?;
        let mut rows = statement.query([id])?;
        while let Some(row) = rows.next()? {
            let json = |column| {
                row.get::<_, String>(column)
                    .ok()
                    .and_then(|text| serde_json::from_str(&text).ok())
                    .unwrap_or(Value::Null)
            };
            let engine = row.get("engine").ok();
            let origin = Self::read(engine, &json("params"), &json("result_meta"));
            if origin.is_some() {
                return Ok(origin);
            }
        }
        Ok(None)
    }

    /// Read what a song says about its model. Unusable fields count as missing.
    fn read(engine: Option<String>, params: &Value, meta: &Value) -> Option<Self> {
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
            output_usage: OutputUsage::deserialize(&meta["output_usage"]).ok(),
            score: score::read(params).map(Box::new),
        })
    }
}
