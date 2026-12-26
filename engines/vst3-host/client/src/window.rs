use crate::{
    failure::Failure,
    messages::{Event, PluginId, Problem, Request, State, Timing},
    service::file_path,
    worker::Worker,
};
use serde::Serialize;
use std::{
    fs::File,
    path::Path,
    time::{Duration, Instant},
};

pub struct Edit<'a> {
    pub plugin: &'a PluginId,
    pub state: Option<&'a State>,
    /// A Float32 WAV file that plays in a loop.
    pub excerpt: &'a Path,
    pub title: &'a str,
    pub timing: Timing,
    /// Without window and sound, for tests.
    pub hidden: bool,
    /// The effect counts as hung after this time without a sign of life. Loading does not count,
    /// as the plug-in may be asking for a login or a licence.
    pub patience: Duration,
}

/// What happens while the window of an effect is open.
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Change {
    /// The effect has loaded, and its window is open.
    Opened,
    /// The excerpt cannot be played. The window works without it.
    Silent,
    /// The settings after a change, and once more at the end.
    Settings(State),
}

/// A window that is asked to close gets this long to hand over its last settings.
const CLOSING: Duration = Duration::from_secs(5);

/// Open the window of an effect and play the excerpt through it, until the user closes the window
/// or `close` becomes true. While the effect is still loading, `close` cancels the job. If the
/// effect crashes, the settings reported last are still good.
pub fn edit(
    job: &Edit,
    close: impl Fn() -> bool,
    mut on_change: impl FnMut(Change),
) -> Result<(), Failure> {
    let excerpt = File::open(job.excerpt)?;
    let request = Request::Edit {
        plugin: job.plugin,
        state: job.state,
        input: &file_path(0, job.excerpt),
        title: job.title,
        hidden: job.hidden,
        timing: job.timing,
    };
    let mut worker = Worker::start(&request, &[&excerpt], job.patience)?;
    let (mut open, mut closing) = (false, None);
    loop {
        if closing.is_none() && close() {
            if !open {
                return Err(Failure::Cancelled);
            }
            worker.close();
            closing = Some(Instant::now());
        }
        if closing.is_some_and(|since: Instant| since.elapsed() > CLOSING) {
            return Err(Failure::silent(Problem::Hung));
        }
        match worker.next()? {
            Some(Event::Open) => {
                open = true;
                on_change(Change::Opened);
            }
            Some(Event::Silent) => on_change(Change::Silent),
            Some(Event::State(state)) => on_change(Change::Settings(state)),
            Some(Event::Finished) => return Ok(()),
            _ => {}
        }
    }
}
