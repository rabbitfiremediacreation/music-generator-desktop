use crate::{
    failure::Failure,
    messages::{Broken, Effect, Event, PluginId, Request, State},
    service::file_path,
    worker::Worker,
};
use std::{
    fs::{remove_file, File},
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};

pub struct Scan<'a> {
    /// Searched in addition to the usual folders. A bundle itself is fine, too.
    pub folders: &'a [PathBuf],
    /// A bundle that takes longer to load is reported as hung.
    pub limit: Duration,
}

/// The result of a search.
#[derive(Debug, Default)]
pub struct Found {
    pub effects: Vec<Effect>,
    pub broken: Vec<Broken>,
}

pub struct Render<'a> {
    pub plugin: &'a PluginId,
    pub state: Option<&'a State>,
    /// A mono or stereo Float32 WAV file.
    pub input: &'a Path,
    /// Becomes a stereo Float32 WAV file of the same length.
    pub output: &'a Path,
    /// The effect counts as hung after this time without progress, loading included.
    pub patience: Duration,
}

pub struct Edit<'a> {
    pub plugin: &'a PluginId,
    pub state: Option<&'a State>,
    /// A Float32 WAV file that plays in a loop.
    pub excerpt: &'a Path,
    pub title: &'a str,
    /// Without window and sound, for tests.
    pub hidden: bool,
    /// The effect counts as hung after this time without a sign of life.
    pub patience: Duration,
}

/// Find all usable effects. Bundles that crash or hang end up in `Found::broken`.
pub fn scan(job: &Scan, stop: &AtomicBool) -> Result<Found, Failure> {
    // The host itself waits for each bundle. This only covers a host that no longer does.
    const MARGIN: Duration = Duration::from_secs(10);
    let request = Request::Scan {
        folders: job.folders,
        seconds_per_bundle: job.limit.as_secs_f64(),
    };
    let worker = Worker::start(&request, &[], job.limit + MARGIN)?;
    let mut found = Found::default();
    follow(worker, stop, |event| match event {
        Event::Effect(effect) => found.effects.push(effect),
        Event::Failed(broken) => found.broken.push(broken),
        _ => {}
    })?;
    Ok(found)
}

/// Send a whole file through an effect. The result has the same length and start. Without
/// success there is no output file.
pub fn render(
    job: &Render,
    stop: &AtomicBool,
    mut on_progress: impl FnMut(f64),
) -> Result<(), Failure> {
    let input = File::open(job.input)?;
    let output = File::create(job.output)?;
    let request = Request::Render {
        plugin: job.plugin,
        state: job.state,
        input: &file_path(0),
        output: &file_path(1),
    };
    let result = Worker::start(&request, &[&input, &output], job.patience).and_then(|worker| {
        follow(worker, stop, |event| {
            if let Event::Progress(done) = event {
                on_progress(done);
            }
        })
    });
    if result.is_err() {
        let _ = remove_file(job.output);
    }
    result
}

/// Open the window of an effect and play the excerpt through it, until the user closes the window
/// or `close` becomes true. `on_state` receives the settings after changes and at the end. If the
/// effect crashes, those it received last are still good.
pub fn edit(
    job: &Edit,
    close: &AtomicBool,
    mut on_state: impl FnMut(State),
) -> Result<(), Failure> {
    let excerpt = File::open(job.excerpt)?;
    let request = Request::Edit {
        plugin: job.plugin,
        state: job.state,
        input: &file_path(0),
        title: job.title,
        hidden: job.hidden,
    };
    let mut worker = Worker::start(&request, &[&excerpt], job.patience)?;
    let mut closing = false;
    loop {
        if !closing && close.load(Ordering::Relaxed) {
            closing = true;
            worker.close();
        }
        match worker.next()? {
            Some(Event::State(state)) => on_state(state),
            Some(Event::Finished) => return Ok(()),
            _ => {}
        }
    }
}

/// Pass on what the host reports until it has finished or the job is cancelled.
fn follow(
    mut worker: Worker,
    stop: &AtomicBool,
    mut on_event: impl FnMut(Event),
) -> Result<(), Failure> {
    while !stop.load(Ordering::Relaxed) {
        match worker.next()? {
            Some(Event::Finished) => return Ok(()),
            Some(event) => on_event(event),
            None => {}
        }
    }
    Err(Failure::Cancelled)
}
