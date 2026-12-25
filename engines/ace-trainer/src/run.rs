//! One training from the request to its result.
use crate::{
    accelerator, adapter,
    base::Base,
    cache::{self, Cache},
    checkpoints::Checkpoints,
    events::{progress, report, Event, Phase},
    failure::Result,
    files,
    request::Request,
    stop::Stop,
    training::Training,
    Engine,
};
use std::{collections::BTreeMap, time::Instant};

/// Train as the request says. An earlier run with the same request is continued.
pub fn train(engine: &Engine, request: &Request, stop: &Stop) -> Result<()> {
    progress(Phase::Prepare, 0, request.items.len() as u32);
    accelerator::find()?;
    let base = Base::find(&request.base)?;
    let mut clock = Clock::start();
    let songs = cache::identify(request, stop)?;
    let checkpoints = Checkpoints::open(&request.work, &songs, &request.options)?;
    clock.finish(Phase::Prepare);

    let run = request.work.join("run");
    files::empty_folder(&run)?;
    let cache = Cache::new(&request.work);
    let preparation = cache.fill(engine, &base, &songs, &run, stop)?;
    clock.finish(Phase::Cache);

    let training = Training::new(
        engine,
        &base,
        &request.options,
        &checkpoints,
        stop,
        &run,
        (&cache, &songs),
    )?;
    let peak = training.finish()?.max(preparation);
    checkpoints.publish(request.options.steps, &request.output)?;
    checkpoints.remove_states(None)?;
    files::remove_folder(&run)?;
    clock.finish(Phase::Train);
    report(&Event::Result {
        weights: &request.output.join(adapter::WEIGHTS),
        config: &request.output.join(adapter::CONFIG),
        peak_memory_bytes: peak,
        seconds: &clock.seconds,
    });
    Ok(())
}

/// The time each phase took in this run.
struct Clock {
    since: Instant,
    seconds: BTreeMap<Phase, f64>,
}

impl Clock {
    fn start() -> Self {
        Self {
            since: Instant::now(),
            seconds: BTreeMap::new(),
        }
    }

    fn finish(&mut self, phase: Phase) {
        let elapsed = std::mem::replace(&mut self.since, Instant::now()).elapsed();
        self.seconds.insert(phase, elapsed.as_secs_f64());
    }
}
