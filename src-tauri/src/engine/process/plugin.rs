use std::{
    ffi::{c_char, CString, OsStr, OsString},
    io::Read,
    os::unix::ffi::OsStrExt,
    path::{Path, PathBuf},
    process::Command,
};

pub(crate) const ACE_PLUGIN: &str = "libace-server-plugin.dylib";
const ENTRY: &[u8] = b"music_generator_engine_main_v1\0";
const RUN: &str = "--engine-plugin";
const SUPERVISE: &str = "--supervise-engine-plugin";
const MEDIA_BOOKMARK: &str = "MUSIC_MEDIA_BOOKMARK";

pub(super) fn is_plugin(path: &Path) -> bool {
    matches!(
        path.file_name().and_then(|name| name.to_str()),
        Some(
            ACE_PLUGIN
                | "audiocpp_cli"
                | "yue-plan"
                | "yue-synth"
                | "mimetic-synth"
                | "audiocraft-synth"
                | "mrt2-record"
                | "flash-mlx"
                | "flash-service"
                | "flash-python"
                | "text2midi-runner"
                | "stem-runner"
                | "trainer"
        )
    )
}

pub(super) fn command(host: PathBuf, path: &Path, supervised: bool) -> Command {
    let mut command = Command::new(host);
    command
        .arg(if supervised { SUPERVISE } else { RUN })
        .arg(path)
        .envs(crate::sandbox::shared_access().map(|grant| (MEDIA_BOOKMARK, grant)));
    command
}

/// Open the media folder of the app, before the plug-in reads or writes songs there.
fn open_media_folder() {
    let Ok(grant) = std::env::var(MEDIA_BOOKMARK) else {
        return;
    };
    if let Err(error) = crate::sandbox::accept(&grant) {
        eprintln!("[Desktop Sandbox] Media folder access: {error}");
    }
}

/// The packaged Python for every command line that does not name a mode of this helper.
fn python(mode: &OsStr, plugin: Option<OsString>) -> Option<PathBuf> {
    let known = mode.to_str().is_some_and(|mode| mode.starts_with("--"));
    plugin.filter(|_| !known).map(PathBuf::from)
}

pub(super) fn cli() -> Option<i32> {
    let mut args = std::env::args_os().skip(1);
    let mode = args.next()?;
    if let Some(path) = python(&mode, std::env::var_os(super::PYTHON_PLUGIN)) {
        return Some(run(&path, std::iter::once(mode).chain(args)));
    }
    if mode != RUN && mode != SUPERVISE {
        return None;
    }
    let path = PathBuf::from(args.next().unwrap_or_default());
    let _lock = (mode == SUPERVISE).then(crate::work_folder::hold_for_engine);
    if mode == SUPERVISE {
        // The model server lives in this process. Closing the control pipe must
        // stop it even when it is stuck in native code.
        std::thread::spawn(|| {
            let _ = std::io::stdin().read(&mut [0u8; 1]);
            unsafe { libc::_exit(0) }
        });
    }
    Some(run(&path, args))
}

/// Returns only when the plug-in did not start.
fn run(path: &Path, args: impl Iterator<Item = OsString>) -> i32 {
    if !path.is_absolute() || !is_plugin(path) {
        eprintln!("Invalid engine plug-in path");
        return 2;
    }
    open_media_folder();
    if let Err(error) = load(path, args) {
        eprintln!("Engine plug-in {}: {error}", path.display());
    }
    1
}

fn load(
    path: &Path,
    args: impl Iterator<Item = OsString>,
) -> Result<(), Box<dyn std::error::Error>> {
    type Entry = unsafe extern "C" fn(libc::c_int, *mut *mut c_char) -> libc::c_int;
    let mut arguments: Vec<Vec<u8>> = std::iter::once(path.as_os_str().to_owned())
        .chain(args)
        .map(|value| CString::new(value.as_bytes()).map(CString::into_bytes_with_nul))
        .collect::<Result<_, _>>()?;
    let argc = libc::c_int::try_from(arguments.len())?;
    let mut argv: Vec<_> = arguments
        .iter_mut()
        .map(|value| value.as_mut_ptr().cast::<c_char>())
        .chain(std::iter::once(std::ptr::null_mut()))
        .collect();
    // The signed library exports the versioned C entry point. It runs once in
    // this helper and stays loaded through process shutdown.
    unsafe {
        let library = libloading::Library::new(path)?;
        let entry = library.get::<Entry>(ENTRY)?;
        std::process::exit(entry(argc, argv.as_mut_ptr()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_foreign_command_line_reaches_the_packaged_python() {
        let plugin = || Some(OsString::from("/p/flash-python"));
        for mode in ["-m", "-c", "/p/self_test.py"] {
            assert_eq!(python(OsStr::new(mode), plugin()), plugin().map(Into::into));
        }
        for mode in [RUN, SUPERVISE, "--engine-supervisor"] {
            assert_eq!(python(OsStr::new(mode), plugin()), None);
        }
        assert_eq!(python(OsStr::new("-m"), None), None);
    }

    #[test]
    fn only_known_absolute_plugins_are_loaded() {
        for path in ["flash-python", "/p/other"] {
            assert_eq!(run(Path::new(path), std::iter::empty()), 2);
        }
    }
}
