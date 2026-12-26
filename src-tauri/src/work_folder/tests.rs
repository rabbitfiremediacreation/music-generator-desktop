use super::*;
use std::fs;

fn leftover(data: &Path, name: &str) -> PathBuf {
    let folder = data.join(name);
    fs::create_dir_all(folder.join("nested")).unwrap();
    fs::write(folder.join("request.json"), b"lyrics").unwrap();
    folder
}

#[test]
fn removes_what_an_interrupted_run_left_behind() {
    let data = tempfile::tempdir().unwrap();
    let known = leftover(data.path(), "music-job-a1B2c3");
    let interrupted = create(data.path()).unwrap().keep();
    fs::write(interrupted.join("song.wav"), b"half").unwrap();

    assert!(claim(data.path()).is_some());

    assert!(!known.exists());
    assert!(!interrupted.exists());
}

#[test]
fn keeps_everything_with_another_name_type_or_place() {
    let data = tempfile::tempdir().unwrap();
    let folders = [
        "music-job-",
        "music-job-a1B2c",
        "music-job-a1B2c3d",
        "music-job-a1B2c3.bak",
        "music-job-a1-2c3",
        "music-job-ä1B2c",
        "Music-Job-a1B2c3",
        "my-music-job-a1B2c3",
        "songs/music-job-a1B2c3",
    ]
    .map(|name| leftover(data.path(), name));
    let file = data.path().join("music-job-Z9y8X7");
    fs::write(&file, b"keep").unwrap();

    assert!(claim(data.path()).is_some());

    for folder in folders {
        assert!(folder.join("request.json").is_file(), "{folder:?}");
    }
    assert_eq!(fs::read(file).unwrap(), b"keep");
}

#[cfg(unix)]
#[test]
fn keeps_links_and_their_targets() {
    use std::os::unix::fs::symlink;

    let data = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let target = leftover(outside.path(), "music-job-a1B2c3");
    let link = data.path().join("music-job-Z9y8X7");
    symlink(&target, &link).unwrap();
    let abandoned = leftover(data.path(), "music-job-a1B2c3");
    symlink(&target, abandoned.join("model")).unwrap();

    assert!(claim(data.path()).is_some());

    assert!(link.is_symlink());
    assert!(!abandoned.exists());
    assert!(target.join("request.json").is_file());
}

#[cfg(unix)]
#[test]
fn cleans_a_data_folder_that_was_moved_behind_a_link() {
    let root = tempfile::tempdir().unwrap();
    let abandoned = leftover(&root.path().join("moved"), "music-job-a1B2c3");
    let data = root.path().join("data");
    std::os::unix::fs::symlink(root.path().join("moved"), &data).unwrap();

    assert!(claim(&data).is_some());

    assert!(!abandoned.exists());
}

#[test]
fn keeps_folders_until_the_last_app_has_ended() {
    let data = tempfile::tempdir().unwrap();
    let first = claim(data.path()).unwrap();
    let work = create(data.path()).unwrap();

    let second = claim(data.path()).unwrap();
    assert!(work.path().is_dir());
    drop(first);
    let third = claim(data.path()).unwrap();
    assert!(work.path().is_dir());

    drop((second, third));
    assert!(claim(data.path()).is_some());
    assert!(!work.path().exists());
}

#[test]
fn keeps_folders_while_an_engine_is_running() {
    let data = tempfile::tempdir().unwrap();
    drop(claim(data.path()));
    let work = leftover(data.path(), "music-job-a1B2c3");

    let engine = hold(lock_variable(data.path()).1.into()).unwrap();
    assert!(claim(data.path()).is_some());
    assert!(work.is_dir());

    drop(engine);
    assert!(claim(data.path()).is_some());
    assert!(!work.exists());
}

#[test]
fn removes_nothing_without_a_lock() {
    let data = tempfile::tempdir().unwrap();
    let work = leftover(data.path(), "music-job-a1B2c3");
    fs::create_dir(data.path().join(LOCK)).unwrap();

    assert!(claim(data.path()).is_none());

    assert!(work.is_dir());
}

#[cfg(unix)]
#[test]
fn a_folder_that_cannot_be_removed_does_not_stop_the_others() {
    use std::os::unix::fs::PermissionsExt;

    let data = tempfile::tempdir().unwrap();
    let locked = leftover(data.path(), "music-job-a1B2c3");
    let other = leftover(data.path(), "music-job-Z9y8X7");
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o500)).unwrap();

    let claimed = claim(data.path());
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o700)).unwrap();

    assert!(claimed.is_some());
    assert!(locked.is_dir());
    assert!(!other.exists());
}
