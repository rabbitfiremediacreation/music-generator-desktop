//! A persistent stereo insert. A single owner serializes the packets, window and snapshots.
//! It runs on its own thread, never the app's audio thread.
use crate::{
    messages::{Event, Request},
    worker::Worker,
    Failure, PluginId, Problem, State, Timing,
};
use serde::Serialize;
use std::time::{Duration, Instant};

pub struct Live<'a> {
    pub plugin: &'a PluginId,
    pub state: Option<&'a State>,
    pub title: &'a str,
    pub hidden: bool,
    pub rate: u32,
    pub tempo: f64,
    pub patience: Duration,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LiveChange {
    /// Latency in frames, on opening and after a processor restart.
    Ready(u32),
    Opened,
    Closed,
    NoWindow,
    Settings(State),
}

#[derive(Serialize)]
struct Packet<'a> {
    position: u64,
    reset: bool,
    samples: &'a str,
}

pub struct Stream<'a> {
    worker: Worker,
    cancelled: Box<dyn Fn() -> bool + 'a>,
    report: Box<dyn FnMut(LiveChange) + 'a>,
}

impl<'a> Stream<'a> {
    pub fn open(
        job: &Live,
        cancelled: impl Fn() -> bool + 'a,
        report: impl FnMut(LiveChange) + 'a,
    ) -> Result<Self, Failure> {
        let request = Request::Live {
            plugin: job.plugin,
            state: job.state,
            title: job.title,
            hidden: job.hidden,
            rate: job.rate,
            timing: Timing {
                tempo: job.tempo,
                start: 0,
            },
        };
        let mut stream = Self {
            worker: Worker::start(&request, &[], job.patience)?,
            cancelled: Box::new(cancelled),
            report: Box::new(report),
        };
        while !matches!(stream.next(false)?, Some(Event::Ready(_))) {}
        Ok(stream)
    }

    /// Base64-encoded planar Float32, left then right. Only one packet is ever in flight.
    pub fn process(
        &mut self,
        position: u64,
        reset: bool,
        samples: &str,
    ) -> Result<String, Failure> {
        self.worker.send(&Packet {
            position,
            reset,
            samples,
        });
        match self.answer()? {
            Event::Samples(data) => Ok(data),
            _ => Err(Failure::silent(Problem::Processing)),
        }
    }

    pub fn window(&mut self, show: bool) {
        self.worker.send(&if show { "show" } else { "hide" });
    }

    /// Also includes the last edit made just before the user clicked Master.
    pub fn snapshot(&mut self) -> Result<State, Failure> {
        self.worker.send(&"snapshot");
        match self.answer()? {
            Event::Snapshot(state) => Ok(state),
            _ => Err(Failure::silent(Problem::Settings)),
        }
    }

    /// Forward window changes and check for a lost host even when playback is paused.
    pub fn poll(&mut self) -> Result<(), Failure> {
        while self.next(true)?.is_some() {}
        Ok(())
    }

    /// A responsive editor can still have a hung audio processor.
    fn answer(&mut self) -> Result<Event, Failure> {
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(5) {
            if let Some(answer @ (Event::Samples(_) | Event::Snapshot(_))) = self.next(false)? {
                return Ok(answer);
            }
        }
        Err(Failure::silent(Problem::Hung))
    }

    fn next(&mut self, poll: bool) -> Result<Option<Event>, Failure> {
        if (self.cancelled)() {
            return Err(Failure::Cancelled);
        }
        let event = if poll {
            self.worker.wait(Duration::ZERO)?
        } else {
            self.worker.next()?
        };
        let change = match &event {
            Some(Event::Ready(latency)) => LiveChange::Ready(*latency),
            Some(Event::Open) => LiveChange::Opened,
            Some(Event::Closed) => LiveChange::Closed,
            Some(Event::NoWindow) => LiveChange::NoWindow,
            Some(Event::State(settings)) => LiveChange::Settings(settings.clone()),
            Some(Event::Finished) => return Err(Failure::silent(Problem::Crashed)),
            _ => return Ok(event),
        };
        (self.report)(change);
        Ok(event)
    }
}
