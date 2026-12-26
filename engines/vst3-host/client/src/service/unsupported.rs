//! There is no host for this system yet. The app builds without one and hides the effects.

use super::{End, Started};
use std::{fs::File, io, path::PathBuf};

/// Never exists here.
pub(crate) enum Process {}

impl Process {
    pub(crate) fn start(_files: &[&File]) -> io::Result<Started> {
        Err(io::ErrorKind::Unsupported.into())
    }

    pub(crate) fn wait(&self) -> End {
        match *self {}
    }

    pub(crate) fn stop(&self) {
        match *self {}
    }
}

pub(crate) fn file_path(_index: usize) -> PathBuf {
    PathBuf::new()
}
