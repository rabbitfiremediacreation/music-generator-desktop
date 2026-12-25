//! A stop by the app: SIGTERM, or a closed standard input where the app holds its other end.
use signal_hook::consts::{SIGINT, SIGTERM};
use std::{
    io::{self, Read},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
};

const LIFELINE: &str = "MUSIC_TRAINING_LIFELINE";

#[derive(Clone, Default)]
pub struct Stop(Arc<AtomicBool>);

impl Stop {
    pub fn listen() -> io::Result<Self> {
        let stop = Self::default();
        for signal in [SIGTERM, SIGINT] {
            signal_hook::flag::register(signal, stop.0.clone())?;
        }
        if std::env::var_os(LIFELINE).is_some_and(|value| value == "1") {
            let lifeline = stop.clone();
            std::thread::spawn(move || {
                let _ = io::copy(&mut io::stdin().lock().by_ref(), &mut io::sink());
                lifeline.0.store(true, Ordering::Relaxed);
            });
        }
        Ok(stop)
    }

    pub fn requested(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }

    /// Leave now, if a stop was requested.
    pub fn check(&self) -> crate::Result<()> {
        if self.requested() {
            return Err(crate::Ending::Stopped);
        }
        Ok(())
    }
}
