use super::*;

/// The deepest folder the publisher's setup created before it failed, below its own folder.
const DEEPEST: &str = r"project\build\bdist.win-amd64\wheel\.\acemusic\backend\pytorch\vllm_plugins\acemusic_loop-0.1.dist-info";
/// `CreateDirectory` refuses longer paths unless Windows allows long ones.
const LIMIT: usize = 247;

fn windows_layout(user: &str) -> Layout {
    let local = format!(r"C:\Users\{user}\AppData\Local");
    let data = Path::new(&local).join("de.alphatester.music-generator");
    let short = short_folder::locate(true, Some(local.into()), &data);
    assert!(short.is_some());
    Layout::with_short(&data, short)
}

/// The path as Windows writes it, whatever system runs the test.
fn written(path: &Path) -> String {
    path.to_string_lossy().replace('/', "\\")
}

fn deepest_folder(layout: &Layout) -> usize {
    let hash = "0".repeat(64);
    format!(r"{}\{hash}\{DEEPEST}", written(&layout.environment())).len()
}

#[test]
fn the_deepest_folder_of_the_setup_stays_within_the_limit_of_windows() {
    let layout = windows_layout("frank");
    let expected = format!(
        r"C:\Users\frank\AppData\Local\mg-flash\{}",
        release::VERSION
    );
    assert_eq!(written(&layout.environment()), expected);
    assert_eq!(deepest_folder(&layout), 212);
    assert_eq!(deepest_folder(&windows_layout(&"x".repeat(20))), 227);

    let before = Layout::with_short(layout.data(), None);
    assert_eq!(deepest_folder(&before), 260);
    assert!(deepest_folder(&before) > LIMIT);
}

#[test]
fn only_the_runtime_moves_to_the_short_folder() {
    let layout = windows_layout("frank");
    for path in [layout.service(), layout.uv(), layout.ready_file()] {
        assert!(path.starts_with(layout.runtime()));
        assert!(!path.starts_with(layout.data()));
    }
    for path in [
        layout.consent(),
        layout.sessions(),
        layout.native_sessions(),
        layout.jobs(),
        layout.config(),
        layout.cache(),
        layout.work(),
    ] {
        assert!(path.starts_with(layout.root()), "{}", path.display());
    }
    assert!(layout.log("flash.log").starts_with(layout.data()));
    assert_eq!(layout.folders().len(), 2);
}

#[test]
fn without_a_short_folder_everything_stays_in_the_data_directory() {
    let data = tempfile::tempdir().unwrap();
    let layout = Layout::new(data.path());
    let runtime = data.path().join("flash/runtime").join(release::VERSION);
    assert_eq!(layout.runtime(), runtime);
    assert_eq!(layout.environment(), runtime.join("environment"));
    assert_eq!(layout.folders(), [layout.root()]);
}

#[test]
fn a_foreign_folder_of_the_same_name_is_left_alone() {
    let root = tempfile::tempdir().unwrap();
    let short = root.path().join("mg-flash");
    fs::create_dir_all(short.join("1.0")).unwrap();
    let layout = Layout::with_short(&root.path().join("data"), Some(short));
    assert!(layout.runtime().starts_with(layout.data()));
    assert!(layout.versions().is_empty());
}
