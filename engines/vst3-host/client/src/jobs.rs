use crate::{
    failure::Failure,
    messages::{Broken, Effect, Event, PluginId, Request, State, Timing},
    service::file_path,
    worker::Worker,
};
use std::{
    fs::{remove_file, File},
    path::{Path, PathBuf},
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
    pub timing: Timing,
    /// The effect counts as hung after this time without progress, loading included.
    pub patience: Duration,
}

pub struct Check<'a> {
    pub bundle: &'a Path,
    /// Without dialogs of the plug-in, for tests.
    pub hidden: bool,
}

/// The host reports signs of life while a plug-in loads, even if the plug-in itself hangs. Only a
/// host that fails altogether stays silent for so long.
const SILENCE: Duration = Duration::from_secs(20);

/// Find all usable effects. Bundles that crash or hang end up in `Found::broken`.
pub fn scan(job: &Scan, stop: impl Fn() -> bool) -> Result<Found, Failure> {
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

/// Look at a single bundle, for example one a search has given up. A plug-in may ask for a login or
/// a licence, so there is no time limit. The user ends the wait with `stop`, which every job asks regularly.
pub fn check(job: &Check, stop: impl Fn() -> bool) -> Result<Found, Failure> {
    let request = Request::Check {
        bundle: job.bundle,
        hidden: job.hidden,
    };
    let mut found = Found::default();
    let checked = follow(Worker::start(&request, &[], SILENCE)?, stop, |event| {
        if let Event::Effect(effect) = event {
            found.effects.push(effect);
        }
    });
    match checked {
        Err(Failure::Effect { problem, detail }) => found.broken.push(Broken {
            bundle: job.bundle.to_owned(),
            problem,
            detail,
        }),
        checked => checked?,
    }
    Ok(found)
}

/// Send a whole file through an effect. The result has the same length and start. Without
/// success there is no output file.
pub fn render(
    job: &Render,
    stop: impl Fn() -> bool,
    mut on_progress: impl FnMut(f64),
) -> Result<(), Failure> {
    let input = File::open(job.input)?;
    let output = File::create(job.output)?;
    let request = Request::Render {
        plugin: job.plugin,
        state: job.state,
        input: &file_path(0, job.input),
        output: &file_path(1, job.output),
        timing: job.timing,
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

/// Pass on what the host reports until it has finished or the job is cancelled.
fn follow(
    mut worker: Worker,
    stop: impl Fn() -> bool,
    mut on_event: impl FnMut(Event),
) -> Result<(), Failure> {
    while !stop() {
        match worker.next()? {
            Some(Event::Finished) => return Ok(()),
            Some(event) => on_event(event),
            None => {}
        }
    }
    Err(Failure::Cancelled)
}
