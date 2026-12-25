//! Which build of the app's own MLX engines fits the running system.
use std::path::{Path, PathBuf};

const VERSION_FILE: &str = "/System/Library/CoreServices/SystemVersion.plist";
/// Folder of the build for this system and later, next to the plug-in for older ones.
const NEWER_BUILD: (&str, (u32, u32)) = ("macos26", (26, 2));

/// Major and minor version from the system's own description of itself.
fn version_in(plist: &str) -> Option<(u32, u32)> {
    let (_, after) = plist.split_once("<key>ProductVersion</key>")?;
    let (_, value) = after.split_once("<string>")?;
    let mut parts = value.split_once("</string>")?.0.split('.');
    let major = parts.next()?.parse().ok()?;
    Some((
        major,
        parts
            .next()
            .and_then(|minor| minor.parse().ok())
            .unwrap_or(0),
    ))
}

fn newer_build(program: &Path, system: Option<(u32, u32)>) -> Option<PathBuf> {
    let (folder, minimum) = NEWER_BUILD;
    let build = program.parent()?.join(folder).join(program.file_name()?);
    (system? >= minimum && build.is_file()).then_some(build)
}

/// MLX has kernels for M5-class GPUs only in a build for macOS 26.2 and later. The publisher's
/// runtime for ACE Music v1 Flash uses them there too. That build of `program` is preferred where
/// the system runs it.
pub(crate) fn native_program(program: &Path) -> PathBuf {
    let system = std::fs::read_to_string(VERSION_FILE).ok();
    newer_build(program, system.as_deref().and_then(version_in)).unwrap_or_else(|| program.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_system_version_is_read_from_its_description() {
        let plist = "<dict><key>ProductName</key><string>macOS</string>\n\t<key>ProductVersion</key>\n\t<string>26.2.1</string></dict>";
        assert_eq!(version_in(plist), Some((26, 2)));
        assert_eq!(version_in(&plist.replace("26.2.1", "27")), Some((27, 0)));
        assert_eq!(version_in("<dict/>"), None);
    }

    #[test]
    fn the_newer_build_needs_its_system_and_its_file() {
        let root = tempfile::tempdir().unwrap();
        let program = root.path().join("flash-mlx");
        let newer = root.path().join("macos26/flash-mlx");
        assert_eq!(newer_build(&program, Some((26, 2))), None);
        std::fs::create_dir_all(newer.parent().unwrap()).unwrap();
        std::fs::write(&newer, b"x").unwrap();
        assert_eq!(newer_build(&program, Some((26, 2))), Some(newer.clone()));
        assert_eq!(newer_build(&program, Some((27, 0))), Some(newer));
        assert_eq!(newer_build(&program, Some((26, 1))), None);
        assert_eq!(newer_build(&program, None), None);
    }
}
