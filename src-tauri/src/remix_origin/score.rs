//! The model behind the score that a recording follows.

use super::RemixOrigin;
use crate::{error::Result, types::GenerateRequest};
use rusqlite::{Connection, OptionalExtension};
use serde::Deserialize;
use serde_json::Value;

/// Stored with the new song, because the song with the score can be deleted. Set by the backend only.
pub(crate) const SCORE_ORIGIN: &str = "score_origin";

/// Another song that follows the score of the same source and still knows its origin.
const SIBLING: &str =
    "SELECT json_extract(params,'$.score_origin') FROM main.songs WHERE CASE WHEN json_valid(params) THEN
        json_type(params,'$.score_origin')='object' AND
        ?1 IN (json_extract(params,'$.yue2.source_song_id'), json_extract(params,'$.flash.source_song_id'))
    END LIMIT 1";

/// The song a request names as the source of its score.
fn source(request: &GenerateRequest) -> Option<&str> {
    let yue2 = request.yue2.as_ref().filter(|options| options.has_score());
    let flash = request.flash.as_ref();
    yue2.and_then(|options| options.source_song_id.as_deref())
        .or_else(|| {
            flash
                .filter(|options| options.score().is_some())?
                .source_song_id
                .as_deref()
        })
}

/// Store the origin of the score with the parameters of a new song, unless `provider` wrote it itself.
pub(crate) fn store(
    con: &Connection,
    request: &GenerateRequest,
    provider: &str,
    params: &mut Value,
) -> Result<()> {
    let Some(source) = source(request) else {
        return Ok(());
    };
    let origin = match RemixOrigin::of_song(con, source)? {
        Some(song) => song.behind_score(provider),
        None => of_sibling(con, source)?.and_then(|origin| origin.behind_score(provider)),
    };
    if let Some(origin) = origin {
        params[SCORE_ORIGIN] = serde_json::to_value(origin)?;
    }
    Ok(())
}

fn of_sibling(con: &Connection, source: &str) -> Result<Option<RemixOrigin>> {
    let saved: Option<String> = con
        .query_row(SIBLING, [source], |row| row.get(0))
        .optional()?;
    Ok(saved.and_then(|text| serde_json::from_str(&text).ok()))
}

/// The origin stored with the parameters of a song. Unusable values count as missing.
pub(crate) fn read(params: &Value) -> Option<RemixOrigin> {
    RemixOrigin::deserialize(&params[SCORE_ORIGIN]).ok()
}

impl RemixOrigin {
    /// The other model behind the score of a song by this one. A song by `provider` itself passes
    /// on what it knows about its own score.
    fn behind_score(mut self, provider: &str) -> Option<Self> {
        let score = self.score.take();
        if self.provider() == Some(provider) {
            return score.map(|origin| *origin);
        }
        Some(self)
    }
}

#[cfg(test)]
mod tests;
