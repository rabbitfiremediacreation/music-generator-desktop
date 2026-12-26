//! The window of an effect, next to a passage of the song that plays in a loop.
use super::{
    host::{error, PATIENCE},
    Effect,
};
use crate::{
    error::Result,
    mastering::{preview, song_tracks::with_song, Options},
    state::AppState,
};
use tokio_util::sync::CancellationToken;
use vst3_host_client::{Change, Edit, State, Timing};

/// Open the window of `effect` until the user closes it or `close` is cancelled. It plays the
/// loudest passage of song `id` as the effect gets it in a master with `options`. Without
/// separated tracks that is the passage shaped as a whole. `on_change` hears of new settings, and the
/// last ones are the result.
pub(super) async fn open(
    state: &AppState,
    id: &str,
    options: Options,
    effect: Effect,
    close: CancellationToken,
    mut on_change: impl FnMut(Change) + Send + 'static,
) -> Result<Option<State>> {
    let options = state.db.master_options(id, options)?;
    let tempo = state.db.song(id)?.tempo();
    with_song(
        state,
        id,
        close.clone(),
        move |audio, tracks, folder, work| {
            let tracks = tracks.filter(|_| options.tracks);
            let (excerpt, start) = preview::before_effect(audio, tracks, folder, options, work)?;
            let job = Edit {
                plugin: &effect.id,
                state: effect.state.as_ref(),
                excerpt: &excerpt,
                title: &effect.name,
                timing: Timing { tempo, start },
                hidden: false,
                patience: PATIENCE,
            };
            let mut last = None;
            let keep = |change| {
                if let Change::Settings(state) = &change {
                    last = Some(state.clone());
                }
                on_change(change);
            };
            vst3_host_client::edit(&job, || close.is_cancelled(), keep).map_err(error)?;
            Ok(last)
        },
    )
    .await
}
