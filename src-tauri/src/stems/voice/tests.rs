use super::{base, convert, library, title, Conversion, Request};
use crate::{
    error::Result,
    runtime::OperationKind,
    state::AppState,
    stems::{
        layer::{self, Layer},
        tests::{
            project_management::{insert_job, insert_source},
            state,
        },
    },
};
use rusqlite::params;
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

struct Fixture {
    root: tempfile::TempDir,
    state: Arc<AppState>,
    project: String,
    vocals: PathBuf,
}

impl Fixture {
    /// A finished separation whose vocal track is `vocals`.
    fn new(resources: PathBuf, vocals: &[u8], frames: u64) -> Self {
        let root = tempfile::tempdir().unwrap();
        let state = Arc::new(state(root.path(), resources));
        let source = insert_source(&state, "song");
        let project = insert_job(&state, &source, "done", false, "2026-01-01");
        state.db.lock().execute(
            "UPDATE stem_jobs SET result=json_set(result,'$.frames',?1,'$.source_frames',?1) WHERE id=?2",
            params![frames, project],
        ).unwrap();
        let path = root.path().join("stems/projects").join(&project);
        std::fs::create_dir_all(&path).unwrap();
        let path = path.join("vocals.wav");
        std::fs::write(&path, vocals).unwrap();
        Self {
            root,
            state,
            project,
            vocals: path,
        }
    }

    fn enable(&self) {
        let mut settings = self.state.db.settings().unwrap();
        settings.labs_voices = true;
        self.state.db.save_settings(&settings).unwrap();
    }

    fn import(&self, files: &[PathBuf]) -> String {
        let request = library::Import {
            name: "Zoe".into(),
            confirmed: true,
        };
        library::import(self.root.path(), &request, files)
            .unwrap()
            .id
    }

    async fn convert(&self, voice: &str, semitones: i8, cancel_at: &str) -> Result<Layer> {
        let operation = self
            .state
            .runtime
            .try_begin(OperationKind::StemGeneration)?;
        let request = Request {
            voice: voice.into(),
            source: "vocals".into(),
            semitones,
        };
        convert(&self.state, &self.project, request, &operation, |update| {
            if update.progress.phase == cancel_at {
                self.state.runtime.cancel_stem_generation(None);
            }
        })
        .await
    }

    fn layers(&self) -> u64 {
        let db = self.state.db.lock();
        db.query_row("SELECT COUNT(*) FROM stem_layers", [], |row| row.get(0))
            .unwrap()
    }
}

/// Resources with files where the engine package has its launcher and the RVC description.
fn engine_files() -> tempfile::TempDir {
    let resources = tempfile::tempdir().unwrap();
    let engine = resources.path().join("engine/providers/audio.cpp");
    std::fs::create_dir_all(engine.join("model_specs")).unwrap();
    std::fs::write(engine.join("audiocpp_cli"), b"").unwrap();
    std::fs::write(engine.join("model_specs/rvc.json"), b"{}").unwrap();
    resources
}

#[tokio::test]
async fn conversion_needs_the_labs_switch_and_an_engine_with_rvc() {
    let fixture = Fixture::new(PathBuf::new(), b"vocals", 1);
    let error = fixture.convert("voice", 0, "").await.err().unwrap();
    assert_eq!(error.to_string(), "labs_disabled");
    fixture.enable();
    let error = fixture.convert("voice", 0, "").await.err().unwrap();
    assert_eq!(error.to_string(), "stem_voice_engine");
}

#[tokio::test]
async fn conversion_refuses_a_missing_base_model_wrong_pitch_and_unknown_voice() {
    let engine = engine_files();
    let fixture = Fixture::new(engine.path().into(), b"vocals", 1);
    fixture.enable();
    let error = fixture.convert("voice", 0, "").await.err().unwrap();
    assert_eq!(error.to_string(), "stem_voice_base");
    base::tests::install(&fixture.state);
    let error = fixture.convert("voice", 25, "").await.err().unwrap();
    assert_eq!(error.to_string(), "stem_voice_pitch");
    let unknown = "0".repeat(32);
    let error = fixture.convert(&unknown, 0, "").await.err().unwrap();
    assert_eq!(error.to_string(), "stem_voice_missing");
}

#[tokio::test]
async fn a_cancelled_conversion_leaves_only_the_untouched_original() {
    let engine = engine_files();
    let fixture = Fixture::new(engine.path().into(), b"vocals", 1);
    fixture.enable();
    base::tests::install(&fixture.state);
    let files = tempfile::tempdir().unwrap();
    let voice = fixture.import(&[library::tests::checkpoint(files.path())]);
    let error = fixture.convert(&voice, 0, "starting").await.err().unwrap();
    assert_eq!(error.to_string(), "Operation cancelled");
    assert_eq!(fixture.layers(), 0);
    assert_eq!(std::fs::read(&fixture.vocals).unwrap(), b"vocals");
    let layers = fixture.root.path().join("stems/layers");
    assert_eq!(std::fs::read_dir(layers).unwrap().count(), 0);
}

#[test]
fn track_names_tell_shifted_results_apart() {
    assert_eq!(title("Zoe", 0), "Zoe");
    assert_eq!(title("Zoe", 2), "Zoe +2");
    assert_eq!(title("Zoe", -12), "Zoe -12");
}

#[test]
fn retrieval_options_depend_on_an_index() {
    let arguments = |index: Option<PathBuf>| {
        Conversion {
            description: "rvc.json".into(),
            models: Path::new("models"),
            voice: library::Files {
                name: "Zoe".into(),
                checkpoint: "voice.pth".into(),
                index,
            },
            semitones: -3,
            source: "vocals.wav".into(),
            output: "converted.wav".into(),
        }
        .arguments()
    };
    let has = |arguments: &[std::ffi::OsString], value: &str| {
        arguments
            .windows(2)
            .any(|pair| pair == ["--request-option", value])
    };
    let plain = arguments(None);
    assert!(has(&plain, "voice_model_path=voice.pth"));
    assert!(has(&plain, "semitone_shift=-3"));
    assert_eq!(plain.iter().filter(|a| *a == "--request-option").count(), 2);
    let indexed = arguments(Some("voice.index".into()));
    assert!(has(&indexed, "retrieval_index_file=voice.index"));
    assert!(has(&indexed, "retrieval_blend=0.5"));
}

/// `MUSIC_VOICE_QA` holds `rvc-base.safetensors`, `vocals.wav` (float32, 44.1 kHz, stereo),
/// `voice.pth` and `voice.index`. `MUSIC_VOICE_QA_RESOURCES` is the engine's resource folder.
#[tokio::test]
#[ignore = "requires the base model, a real voice and a packaged audio.cpp runtime"]
async fn converts_a_real_track_and_can_be_cancelled_while_the_engine_works() {
    let qa = PathBuf::from(std::env::var_os("MUSIC_VOICE_QA").unwrap());
    let resources = std::env::var_os("MUSIC_VOICE_QA_RESOURCES").unwrap();
    let vocals = std::fs::read(qa.join("vocals.wav")).unwrap();
    let (facts, _) = crate::audio_facts::float_data(&mut std::io::Cursor::new(&vocals)).unwrap();
    let fixture = Fixture::new(resources.into(), &vocals, facts.frames);
    fixture.enable();
    base::tests::install_real(&fixture.state, &qa.join("rvc-base.safetensors")).await;
    let voice = fixture.import(&[qa.join("voice.pth"), qa.join("voice.index")]);

    let error = fixture
        .convert(&voice, 0, "converting")
        .await
        .err()
        .unwrap();
    assert_eq!(error.to_string(), "Operation cancelled");
    assert_eq!(fixture.layers(), 0);

    let layer = fixture.convert(&voice, 2, "").await.unwrap();
    assert_eq!(layer.name, "Zoe +2");
    assert_eq!(fixture.layers(), 1);
    assert_eq!(std::fs::read(&fixture.vocals).unwrap(), vocals);
    let output = layer::path(&fixture.state, &fixture.project, &layer.role).unwrap();
    let converted = std::fs::read(output).unwrap();
    let (aligned, _) =
        crate::audio_facts::float_data(&mut std::io::Cursor::new(&converted)).unwrap();
    assert_eq!(aligned.frames, facts.frames);
    assert_ne!(converted, vocals);
    std::fs::write(qa.join("converted.wav"), converted).unwrap();
}
