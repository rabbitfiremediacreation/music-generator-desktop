//! What a running master shares with the job that started it.
use crate::error::{Error, Result};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use tokio::sync::watch;
use tokio_util::sync::CancellationToken;

/// Stops a master on request and tells how much of the audio it has processed.
pub(crate) struct Work {
    pub(super) cancel: CancellationToken,
    frames: AtomicU64,
    processed: AtomicU64,
    percent: watch::Sender<u8>,
}

impl Work {
    pub(crate) fn new(cancel: CancellationToken) -> Self {
        Self {
            cancel,
            frames: AtomicU64::new(0),
            processed: AtomicU64::new(0),
            percent: watch::Sender::new(0),
        }
    }

    /// Follows the progress in percent until the work is dropped.
    pub(crate) fn progress(&self) -> watch::Receiver<u8> {
        self.percent.subscribe()
    }

    /// Announce how many frames all passes will read together.
    pub(super) fn expect(&self, frames: u64) {
        self.frames.store(frames, Relaxed);
    }

    /// Take back announced frames that turned out to need no reading, and publish the progress
    /// this leaves.
    pub(super) fn skip(&self, frames: u64) {
        self.frames.fetch_sub(frames, Relaxed);
        self.publish(self.processed.load(Relaxed));
    }

    /// How many announced frames are still missing. Negative if more were processed than announced.
    #[cfg(test)]
    pub(super) fn remaining(&self) -> i64 {
        self.frames.load(Relaxed) as i64 - self.processed.load(Relaxed) as i64
    }

    /// Fail if the listener has cancelled the work.
    pub(super) fn check(&self) -> Result<()> {
        if self.cancel.is_cancelled() {
            return Err(Error::Cancelled);
        }
        Ok(())
    }

    /// Count processed frames, or fail if the listener has cancelled the master.
    pub(super) fn advance(&self, frames: usize) -> Result<()> {
        self.check()?;
        let processed = self.processed.fetch_add(frames as u64, Relaxed) + frames as u64;
        self.publish(processed);
        Ok(())
    }

    /// Send the percentage of `processed` frames, if it changed.
    fn publish(&self, processed: u64) {
        let percent = (processed * 100 / self.frames.load(Relaxed).max(1)).min(100) as u8;
        self.percent
            .send_if_modified(|last| std::mem::replace(last, percent) != percent);
    }
}
