//! What people and agents ask for around a master, with the same checks for both.
use super::{
    effect::{ensure_usable, Recipe},
    separation, song_tracks,
};
use crate::{
    error::{message, Result},
    state::AppState,
    stems::jobs::tracks,
};

/// Queue a master for the file the song uses now. Tracks that neither exist nor can be separated
/// are reported here, because the job itself would fall back to the stereo mix.
pub(crate) async fn start(state: &AppState, song: &str, recipe: impl Into<Recipe>) -> Result<()> {
    let recipe = recipe.into();
    if recipe.options.tracks {
        ensure_tracks(state, song).await?;
    }
    if let Some(effect) = &recipe.effect {
        ensure_usable(&state.db, effect)?;
    }
    state
        .runtime
        .enqueue(|| state.db.enqueue_master(song, recipe))
}

/// Check that the song has its separated tracks or could get them without installing anything.
/// A song whose tracks cannot be looked up counts as one without.
async fn ensure_tracks(state: &AppState, song: &str) -> Result<()> {
    let Err(missing) = tracks::ensure_available(state) else {
        return Ok(());
    };
    match song_tracks::exist(state, song, state.runtime.cancellation()).await {
        Ok(true) => Ok(()),
        Ok(false) => Err(missing),
        Err(error) => {
            tracing::warn!(%error, "Separated tracks could not be looked up");
            Err(missing)
        }
    }
}

pub(crate) fn cancel(state: &AppState, master: &str) -> Result<bool> {
    state
        .runtime
        .cancel_song(master, || state.db.cancel_master(master))
}

/// Delete a master together with the separated tracks that only it needed.
pub(crate) fn remove(state: &AppState, song: &str, master: &str) -> Result<()> {
    state.runtime.update_preferences(|| {
        state.db.remove_master(song, master)?;
        separation::discard_unused(&state.db)
    })
}

/// Choose whether playback and export use the master or the original.
pub(crate) fn select(state: &AppState, song: &str, master: bool) -> Result<()> {
    state.runtime.update_preferences(|| {
        if master && state.db.song(song)?.master_path.is_none() {
            return Err(message("The active quality of this song has no master"));
        }
        state.db.select_master(song, master)
    })
}
