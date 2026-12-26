//! One host process with its standard input and output, started in the way of each system.

#[cfg_attr(target_os = "macos", path = "service/mac.rs")]
#[cfg_attr(windows, path = "service/windows.rs")]
#[cfg_attr(
    not(any(target_os = "macos", windows)),
    path = "service/unsupported.rs"
)]
mod system;

use std::io::{PipeReader, PipeWriter};
pub(crate) use system::{file_path, Process};

/// How the host process ended.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum End {
    Exited,
    Crashed,
    ServiceLost,
}

/// A started process with the ends of its standard input and output that belong to the app.
pub(crate) struct Started {
    pub process: Process,
    pub input: PipeWriter,
    pub output: PipeReader,
}
