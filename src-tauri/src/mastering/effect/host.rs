//! The only way from the app to foreign effects: who may use them, and what their failures mean.
use super::{found::Effects, Effect};
use crate::{
    db::Database,
    error::{message, Error, Result},
    mastering::{audio::Source, work::Work},
    types::Settings,
};
use serde_json::json;
use std::{path::Path, time::Duration};
use tokio_util::sync::CancellationToken;
use vst3_host_client::{Failure, Render, Timing};

/// An effect counts as hung after this time without a sign of life.
pub(super) const PATIENCE: Duration = Duration::from_secs(60);

/// The host exists for Macs with Apple Silicon and for Windows on x64.
pub(super) const OFFERED: bool = cfg!(any(
    all(target_os = "macos", target_arch = "aarch64"),
    all(windows, target_arch = "x86_64")
));

/// Effects need a host for this system and the switch under Settings → Labs.
pub(super) fn ensure_enabled(settings: &Settings) -> Result<()> {
    if !OFFERED {
        return Err(message("effect_unavailable"));
    }
    if !settings.labs_vst3 {
        return Err(message("effect_disabled"));
    }
    Ok(())
}

/// Only effects from a search of this user may be loaded, whatever a library from elsewhere names.
pub(crate) fn ensure_usable(db: &Database, effect: &Effect) -> Result<()> {
    ensure_enabled(&db.settings()?)?;
    if !Effects::load(&db.root).has(&effect.id) {
        return Err(message("effect_missing"));
    }
    Ok(())
}

/// A failure under a code the interface has a text for. The English detail goes to the log.
pub(super) fn error(failure: Failure) -> Error {
    match failure {
        Failure::Cancelled => Error::Cancelled,
        Failure::Effect { problem, detail } => {
            tracing::warn!(?problem, detail, "A VST 3 effect failed");
            let code = json!(problem);
            message(format!("effect_{}", code.as_str().unwrap_or("internal")))
        }
        Failure::ServiceLost => message("effect_service_lost"),
        Failure::File(error) => error.into(),
    }
}

type Send = dyn Fn(&Path, &Path, Timing, &Work) -> Result<()> + std::marker::Send;

/// An effect on the way of a song to its loudness.
pub(crate) struct Insert {
    pub name: String,
    tempo: f64,
    send: Box<Send>,
}

impl Insert {
    /// `effect` for a song with `tempo` in quarter notes per minute.
    pub fn new(effect: Effect, tempo: f64) -> Self {
        Self {
            name: effect.name.clone(),
            tempo,
            send: Box::new(move |input, output, timing, work| {
                send(&effect, input, output, timing, work)
            }),
        }
    }

    /// Something that behaves like an effect, for tests without a host.
    #[cfg(test)]
    pub fn fake(
        send: impl Fn(&Path, &Path, Timing, &Work) -> Result<()> + std::marker::Send + 'static,
    ) -> Self {
        Self {
            name: "Fake".into(),
            tempo: 90.0,
            send: Box::new(send),
        }
    }

    /// Write `input`, which begins at the frame `start` of the song, through the effect into a
    /// stereo file of the same length. Counts as one pass over the file.
    pub fn send(&self, input: &Path, output: &Path, start: u64, work: &Work) -> Result<()> {
        let tempo = self.tempo;
        (self.send)(input, output, Timing { tempo, start }, work)
    }
}

/// Write `input` through the effect into a stereo file of the same length. `on_progress` hears the
/// finished part from 0 to 1.
pub(crate) fn render(
    effect: &Effect,
    input: &Path,
    output: &Path,
    timing: Timing,
    cancel: &CancellationToken,
    on_progress: impl FnMut(f64),
) -> Result<()> {
    let job = Render {
        plugin: &effect.id,
        state: effect.state.as_ref(),
        input,
        output,
        timing,
        patience: PATIENCE,
    };
    vst3_host_client::render(&job, || cancel.is_cancelled(), on_progress).map_err(error)
}

fn send(effect: &Effect, input: &Path, output: &Path, timing: Timing, work: &Work) -> Result<()> {
    let frames = Source::open(input)?.frames;
    let mut sent = 0;
    let mut advance = |until: u64| {
        // A cancelled job ends with the next look at `work`.
        let _ = work.advance((until - sent) as usize);
        sent = until;
    };
    render(effect, input, output, timing, &work.cancel, |done| {
        advance((done * frames as f64) as u64);
    })?;
    advance(frames);
    work.check()
}
