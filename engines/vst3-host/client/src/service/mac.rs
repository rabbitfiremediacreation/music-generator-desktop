//! Starts the host outside the sandbox of the app, through the XPC service in its bundle.

use super::{End, Started};
use std::{
    ffi::{c_char, c_int, CStr},
    fs::File,
    io::{self, pipe},
    os::fd::{AsRawFd, OwnedFd},
    os::unix::process::ExitStatusExt,
    path::{Path, PathBuf},
    process::ExitStatus,
};

const SERVICE: &CStr = c"de.alphatester.music-generator.vst3-host";

#[repr(C)]
struct ServiceConnection {
    private: [u8; 0],
}

extern "C" {
    fn vst3_service_start(
        name: *const c_char,
        files: *const c_int,
        count: usize,
    ) -> *mut ServiceConnection;
    fn vst3_service_wait(connection: *mut ServiceConnection) -> c_int;
    fn vst3_service_stop(connection: *mut ServiceConnection);
    fn vst3_service_free(connection: *mut ServiceConnection);
}

/// One running host process.
pub(crate) struct Process(*mut ServiceConnection);

// XPC connections and semaphores may be used from every thread.
unsafe impl Send for Process {}
unsafe impl Sync for Process {}

impl Process {
    /// The process finds the files under the paths of `file_path`.
    pub(crate) fn start(files: &[&File]) -> io::Result<Started> {
        let (host_input, input) = pipe()?;
        let (output, host_output) = pipe()?;
        let standard = [OwnedFd::from(host_input), OwnedFd::from(host_output)];
        let all: Vec<c_int> = standard
            .iter()
            .map(AsRawFd::as_raw_fd)
            .chain(files.iter().map(|file| file.as_raw_fd()))
            .collect();
        // The service receives duplicates, so the files only have to live during this call.
        let connection = unsafe { vst3_service_start(SERVICE.as_ptr(), all.as_ptr(), all.len()) };
        if connection.is_null() {
            return Err(io::ErrorKind::OutOfMemory.into());
        }
        Ok(Started {
            process: Self(connection),
            input,
            output,
        })
    }

    /// Block until the process has ended.
    pub(crate) fn wait(&self) -> End {
        match unsafe { vst3_service_wait(self.0) } {
            -1 => End::ServiceLost,
            status if ExitStatus::from_raw(status).code().is_some() => End::Exited,
            _ => End::Crashed,
        }
    }

    /// End the process now. Whoever waits for it is told that the service is lost.
    pub(crate) fn stop(&self) {
        unsafe { vst3_service_stop(self.0) }
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        unsafe { vst3_service_free(self.0) }
    }
}

/// Where the host process finds one of its files after the standard input and output. macOS opens
/// this path as a copy of the descriptor, without asking for access to the file behind it.
pub(crate) fn file_path(index: usize, _file: &Path) -> PathBuf {
    format!("/dev/fd/{}", index + 3).into()
}
