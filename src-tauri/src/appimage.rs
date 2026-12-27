use std::{
    env,
    ffi::{OsStr, OsString},
    path::{Path, PathBuf},
    process::Command,
};

const LIBRARY_PATH: &str = "LD_LIBRARY_PATH";

/// Let a program from outside the AppImage load the libraries of the system again.
///
/// The launcher of the AppImage puts the bundled libraries in front, and they are older than those
/// of current distributions. Paths that were set before the app started are kept.
pub(crate) fn use_system_libraries(command: &mut Command) {
    let folder = env::var_os("APPDIR").map(PathBuf::from);
    // The launcher resolves symbolic links before it writes the paths.
    let folder = folder.map(|folder| folder.canonicalize().unwrap_or(folder));
    restore(command, folder.as_deref(), env::var_os(LIBRARY_PATH));
}

fn restore(command: &mut Command, folder: Option<&Path>, paths: Option<OsString>) {
    let (Some(folder), Some(paths)) = (folder, paths) else {
        return;
    };
    match outside(folder, &paths) {
        Some(paths) => command.env(LIBRARY_PATH, paths),
        None => command.env_remove(LIBRARY_PATH),
    };
}

/// The paths that do not belong to `folder`. An empty entry would mean the working directory, and
/// the launcher leaves one behind if the variable was not set before.
fn outside(folder: &Path, paths: &OsStr) -> Option<OsString> {
    let paths = env::split_paths(paths)
        .filter(|path| !path.as_os_str().is_empty() && !path.starts_with(folder));
    env::join_paths(paths)
        .ok()
        .filter(|paths| !paths.is_empty())
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    const FOLDER: &str = "/tmp/.mount_Music-X";
    const BUNDLED: &str = "/tmp/.mount_Music-X/usr/lib/:/tmp/.mount_Music-X/lib64/:";

    /// What the child gets: `None` if it inherits the variable, `Some(None)` if it is removed.
    fn restored(folder: Option<&str>, paths: Option<&str>) -> Option<Option<String>> {
        let mut command = Command::new("python3.12");
        restore(&mut command, folder.map(Path::new), paths.map(Into::into));
        let change = command.get_envs().next();
        change.map(|(name, value)| {
            assert_eq!(name, LIBRARY_PATH);
            value.map(|value| value.to_string_lossy().into_owned())
        })
    }

    #[test]
    fn a_missing_variable_stays_missing() {
        assert_eq!(restored(Some(FOLDER), None), None);
    }

    #[test]
    fn bundled_paths_alone_remove_the_variable() {
        assert_eq!(restored(Some(FOLDER), Some(BUNDLED)), Some(None));
    }

    #[test]
    fn earlier_paths_survive_in_their_order() {
        let paths = format!("{BUNDLED}/opt/cuda/lib:/opt/rocm/lib");
        let expected = Some(Some("/opt/cuda/lib:/opt/rocm/lib".into()));
        assert_eq!(restored(Some(FOLDER), Some(&paths)), expected);
    }

    #[test]
    fn a_folder_with_the_same_beginning_is_not_bundled() {
        let other = "/tmp/.mount_Music-XY/lib";
        let paths = format!("{BUNDLED}{other}");
        assert_eq!(
            restored(Some(FOLDER), Some(&paths)),
            Some(Some(other.into()))
        );
    }

    #[test]
    fn nothing_changes_outside_an_appimage() {
        assert_eq!(restored(None, Some("/opt/cuda/lib:")), None);
    }
}
