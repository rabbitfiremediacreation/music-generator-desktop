//! Bands of the dynamic equalizer that suit a song. The listener or an agent decides whether a
//! master uses them.
use super::{proposal::propose, DynamicEq, DynamicEqBands};
use crate::{
    error::Result,
    mastering::{song_tracks::with_song, track_plan::Role},
    state::AppState,
};
use std::sync::Arc;
use tauri::State;
use tokio_util::sync::CancellationToken;

/// The proposal for song `id`. With `tracks` it covers the voice and the accompaniment, which is
/// where a range gets too loud, or the whole song while no separated tracks exist. The bass has the
/// control of its low end, and drums are meant to stand out.
pub(crate) async fn proposal(
    state: &AppState,
    id: &str,
    tracks: bool,
    cancel: CancellationToken,
) -> Result<DynamicEq> {
    let sung = !state.db.song(id)?.is_instrumental();
    with_song(state, id, tracks, cancel, move |song, tracks, _, work| {
        let Some(tracks) = tracks else {
            return Ok(DynamicEq {
                song: propose(song, work)?,
                ..DynamicEq::OFF
            });
        };
        let track = |role: Role| propose(&role.file(tracks), work);
        Ok(DynamicEq {
            vocals: if sung {
                track(Role::Vocals)?
            } else {
                DynamicEqBands::NONE
            },
            other: track(Role::Other)?,
            ..DynamicEq::OFF
        })
    })
    .await
}

#[tauri::command]
pub(crate) async fn propose_master_dynamic_eq(
    state: State<'_, Arc<AppState>>,
    id: String,
    tracks: bool,
) -> Result<DynamicEq> {
    proposal(&state, &id, tracks, state.runtime.cancellation()).await
}
