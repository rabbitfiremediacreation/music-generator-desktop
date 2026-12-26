use super::*;
use crate::db::Database;

const SESSION: &str = "flash/native-sessions/versions/a/session.json";
const TRACK: &str = "stems/projects/0123456789abcdef0123456789abcdef/vocals.wav";
const UNFINISHED: &str = "stems/projects/.project-x/vocals.wav";
const VOICE: &str = "stems/voices/0123456789abcdef0123456789abcdef/voice.json";
const RUNTIME: &str = "flash/runtime/1/ready.json";

struct Fixture {
    directory: tempfile::TempDir,
    state: Arc<AppState>,
}

impl Fixture {
    fn new() -> Self {
        let directory = tempfile::tempdir().unwrap();
        let db = Database::open(&directory.path().join("data")).unwrap();
        let state = Arc::new(AppState::new(db, directory.path().join("resources")));
        for file in [SESSION, TRACK, VOICE, UNFINISHED, RUNTIME] {
            write(&state.db.root.join(file));
        }
        Self { directory, state }
    }

    fn data(&self) -> &Path {
        &self.state.db.root
    }

    fn drive(&self) -> PathBuf {
        self.directory.path().join("drive")
    }

    fn media(&self) -> PathBuf {
        self.state.db.media().unwrap().path().to_owned()
    }

    async fn change(&self, folder: &str) -> Result<Settings> {
        let request = Request {
            media_dir: folder.into(),
        };
        change(self.state.clone(), request, |_| Ok(()), |_| {}).await
    }

    async fn refused(&self, folder: &Path) -> String {
        let error = self.change(folder.to_str().unwrap()).await.unwrap_err();
        error.to_string()
    }
}

fn write(path: &Path) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, b"media").unwrap();
}

#[tokio::test]
async fn sessions_and_tracks_move_out_and_back_while_everything_else_stays() {
    let fixture = Fixture::new();
    assert_eq!(fixture.media(), fixture.data());
    let drive = fixture.drive();
    let folder = drive.to_str().unwrap();
    let preview = preview(&fixture.state, folder).unwrap();
    assert_eq!((preview.files, preview.bytes), (3, 15));

    fixture.change(folder).await.unwrap();
    assert_eq!(fixture.media(), drive);
    for file in [SESSION, TRACK, VOICE] {
        assert!(drive.join(file).is_file(), "{file}");
        assert!(!fixture.data().join(file).exists(), "{file}");
    }
    for file in [UNFINISHED, RUNTIME] {
        assert!(fixture.data().join(file).is_file(), "{file}");
    }
    let flash = crate::flash::Layout::for_library(&fixture.state.db).unwrap();
    assert!(flash.native_sessions().starts_with(&drive));
    assert!(flash.runtime().starts_with(fixture.data()));

    fixture.change("").await.unwrap();
    assert_eq!(fixture.media(), fixture.data());
    for file in [SESSION, TRACK, VOICE, RUNTIME] {
        assert!(fixture.data().join(file).is_file(), "{file}");
    }
    fixture.change(folder).await.unwrap();
    assert!(drive.join(SESSION).is_file());
}

#[tokio::test]
async fn a_folder_of_another_library_is_never_shared() {
    let fixture = Fixture::new();
    for used in [STEMS, FLASH] {
        let folder = fixture.directory.path().join(format!("used-{used}"));
        std::fs::create_dir_all(folder.join(used)).unwrap();
        assert_eq!(fixture.refused(&folder).await, "media_folder_used");
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 1);
    }
    assert_eq!(fixture.media(), fixture.data());
    assert!(fixture.data().join(TRACK).is_file());
}

#[tokio::test]
async fn unsuitable_folders_leave_the_setting_alone() {
    let fixture = Fixture::new();
    assert_eq!(
        fixture.refused(Path::new("relative")).await,
        "Select an absolute data folder"
    );
    assert_eq!(
        fixture.refused(fixture.data()).await,
        "media_folder_unchanged"
    );
    assert_eq!(
        fixture
            .refused(&fixture.data().join("stems/projects/new"))
            .await,
        "media_folder_used"
    );
    assert_eq!(fixture.media(), fixture.data());
}

#[tokio::test]
async fn a_cancelled_move_restores_the_old_folder_and_can_be_repeated() {
    let fixture = Fixture::new();
    let request = Request {
        media_dir: fixture.drive().to_string_lossy().into(),
    };
    let state = fixture.state.clone();
    let stop = move |progress: ImportProgress| {
        if progress.files == 1 {
            state.runtime.cancel_configuration();
        }
    };
    let error = change(fixture.state.clone(), request, |_| Ok(()), stop).await;
    assert!(matches!(error, Err(Error::Cancelled)));
    assert_eq!(fixture.media(), fixture.data());
    assert!(fixture.data().join(TRACK).is_file());
    assert!(fixture.data().join(SESSION).is_file());
    let drive = fixture.drive();
    fixture.change(drive.to_str().unwrap()).await.unwrap();
    assert!(drive.join(TRACK).is_file());
}

#[tokio::test]
async fn without_its_drive_only_the_way_back_stays_open() {
    let fixture = Fixture::new();
    let drive = fixture.drive();
    fixture.change(drive.to_str().unwrap()).await.unwrap();
    let unplugged = fixture.directory.path().join("unplugged");
    std::fs::rename(&drive, &unplugged).unwrap();

    let media = fixture.state.db.media().unwrap();
    let error = media.create(&media.stems()).unwrap_err();
    assert_eq!(error.to_string(), "media_folder_missing");
    let other = fixture.directory.path().join("other");
    assert_eq!(fixture.refused(&other).await, "media_folder_missing");
    crate::stems::discard_leftovers(&fixture.state.db).unwrap();

    fixture.change("").await.unwrap();
    assert_eq!(fixture.media(), fixture.data());
    assert!(unplugged.join(TRACK).is_file());
}

#[test]
fn startup_cleans_up_in_the_chosen_folder() {
    let fixture = Fixture::new();
    let drive = fixture.drive();
    let mut settings = fixture.state.db.settings().unwrap();
    settings.media_dir = drive.to_string_lossy().into();
    fixture.state.db.save_settings(&settings).unwrap();
    write(&drive.join(TRACK));
    write(&drive.join(UNFINISHED));
    write(&drive.join(VOICE));
    let unfinished_voice = drive.join("stems/voices/.voice-x/voice.json");
    write(&unfinished_voice);
    crate::stems::discard_leftovers(&fixture.state.db).unwrap();
    assert!(!drive.join(TRACK).exists());
    assert!(!drive.join(UNFINISHED).exists());
    assert!(!unfinished_voice.exists());
    assert!(drive.join(VOICE).is_file());
    assert!(fixture.data().join(TRACK).is_file());
}

#[cfg(unix)]
#[test]
fn links_are_never_part_of_a_move() {
    let fixture = Fixture::new();
    let foreign = fixture.directory.path().join("foreign.wav");
    write(&foreign);
    let link = fixture.data().join("stems/projects/link.wav");
    std::os::unix::fs::symlink(&foreign, &link).unwrap();
    let files = fixture.state.db.media().unwrap().files().unwrap();
    assert!(!files.contains(&PathBuf::from("stems/projects/link.wav")));
    assert_eq!(files.len(), 3);
}
