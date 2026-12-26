//! Starts the host, which lies in a folder next to the app. The app has no sandbox on Windows, so
//! no service is needed. The host gets the rights of the app and no others.

use super::{End, Started};
use std::{
    env::current_exe,
    fs::File,
    io::{self, pipe},
    mem::zeroed,
    os::windows::{
        io::{AsRawHandle, FromRawHandle, OwnedHandle},
        process::CommandExt,
    },
    path::{Path, PathBuf},
    process::{Command, Stdio},
    ptr::null,
};
use windows_sys::Win32::System::{
    JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
        SetInformationJobObject, TerminateJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
        JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE, JOB_OBJECT_LIMIT_SILENT_BREAKAWAY_OK,
    },
    Threading::{WaitForSingleObject, CREATE_NO_WINDOW, INFINITE},
};

/// How long the end of a stopped host may take, in milliseconds.
const ENDING: u32 = 5_000;

/// One running host process.
pub(crate) struct Process {
    host: OwnedHandle,
    job: OwnedHandle,
}

impl Process {
    /// The host opens its files itself, by the paths of `file_path`.
    pub(crate) fn start(_files: &[&File]) -> io::Result<Started> {
        let folder = host_folder()?;
        let job = create_job()?;
        let (host_input, input) = pipe()?;
        let (output, host_output) = pipe()?;
        let host = Command::new(folder.join("vst3-host.exe"))
            .current_dir(&folder)
            .stdin(host_input)
            .stdout(host_output)
            .stderr(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()?;
        // The host loads nothing before its first message, so the job is always in time.
        succeeded(unsafe { AssignProcessToJobObject(job.as_raw_handle(), host.as_raw_handle()) })?;
        Ok(Started {
            process: Self {
                host: host.into(),
                job,
            },
            input,
            output,
        })
    }

    /// Block until the process has ended. A crash also counts as an end here, `Worker` notices it
    /// by the missing last message.
    pub(crate) fn wait(&self) -> End {
        unsafe { WaitForSingleObject(self.host.as_raw_handle(), INFINITE) };
        End::Exited
    }

    /// End the process now. Its files are closed when this returns, so they can be deleted.
    pub(crate) fn stop(&self) {
        unsafe {
            TerminateJobObject(self.job.as_raw_handle(), 1);
            WaitForSingleObject(self.host.as_raw_handle(), ENDING);
        }
    }
}

/// Where the installer puts the host and its licences.
fn host_folder() -> io::Result<PathBuf> {
    Ok(current_exe()?.with_file_name("vst3-host"))
}

/// A job ends its process when the last handle closes, so also when the app crashes. Programs that
/// a plug-in starts, such as a browser for a login, do not belong to it.
fn create_job() -> io::Result<OwnedHandle> {
    let job = unsafe { CreateJobObjectW(null(), null()) };
    if job.is_null() {
        return Err(io::Error::last_os_error());
    }
    let job = unsafe { OwnedHandle::from_raw_handle(job) };
    let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { zeroed() };
    limits.BasicLimitInformation.LimitFlags =
        JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE | JOB_OBJECT_LIMIT_SILENT_BREAKAWAY_OK;
    succeeded(unsafe {
        SetInformationJobObject(
            job.as_raw_handle(),
            JobObjectExtendedLimitInformation,
            (&raw const limits).cast(),
            size_of_val(&limits) as u32,
        )
    })?;
    Ok(job)
}

/// The error behind a result of Windows that is zero.
fn succeeded(result: i32) -> io::Result<()> {
    if result == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

/// Where the host finds one of its files. It may open everything the app may open.
pub(crate) fn file_path(_index: usize, file: &Path) -> PathBuf {
    file.to_owned()
}
