use super::{
    convert,
    library::{self, Files, Kind},
    models, recording, title, Conversion, Request,
};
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
use std::{path::PathBuf, sync::Arc};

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
        library::import(&self.state.db.media().unwrap(), &request, files)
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

/// Resources with files where the engine package has its launcher and the model descriptions.
fn engine_files() -> tempfile::TempDir {
    let resources = tempfile::tempdir().unwrap();
    let engine = resources.path().join("engine/providers/audio.cpp");
    std::fs::create_dir_all(engine.join("model_specs")).unwrap();
    std::fs::write(engine.join("audiocpp_cli"), b"").unwrap();
    for family in Kind::ALL.map(Kind::family) {
        let description = format!("model_specs/{family}.json");
        std::fs::write(engine.join(description), b"{}").unwrap();
    }
    resources
}

#[tokio::test]
async fn conversion_needs_the_labs_switch_and_an_engine_with_both_families() {
    let fixture = Fixture::new(PathBuf::new(), b"vocals", 1);
    let error = fixture.convert("voice", 0, "").await.err().unwrap();
    assert_eq!(error.to_string(), "labs_disabled");
    fixture.enable();
    let error = fixture.convert("voice", 0, "").await.err().unwrap();
    assert_eq!(error.to_string(), "stem_voice_engine");
}

#[tokio::test]
async fn conversion_refuses_a_missing_model_wrong_pitch_and_unknown_voice() {
    let engine = engine_files();
    let fixture = Fixture::new(engine.path().into(), b"vocals", 1);
    fixture.enable();
    let error = fixture.convert("voice", 25, "").await.err().unwrap();
    assert_eq!(error.to_string(), "stem_voice_pitch");
    let unknown = "0".repeat(32);
    let error = fixture.convert(&unknown, 0, "").await.err().unwrap();
    assert_eq!(error.to_string(), "stem_voice_missing");
    let files = tempfile::tempdir().unwrap();
    let wav = files.path().join("voice.wav");
    recording::tests::write(&wav, 44_100, [0, 9, 0]);
    let voice = fixture.import(&[wav]);
    models::tests::install(&fixture.state, Kind::Rvc);
    let error = fixture.convert(&voice, 0, "").await.err().unwrap();
    assert_eq!(error.to_string(), "stem_voice_model");
}

#[tokio::test]
async fn a_cancelled_conversion_leaves_only_the_untouched_original() {
    let engine = engine_files();
    let fixture = Fixture::new(engine.path().into(), b"vocals", 1);
    fixture.enable();
    models::tests::install(&fixture.state, Kind::Rvc);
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

fn arguments(voice: Files<PathBuf>) -> Vec<String> {
    Conversion {
        model: models::Staged {
            model: "model".into(),
            description: "description.json".into(),
        },
        voice,
        semitones: -3,
        source: "vocals.wav".into(),
        output: "converted.wav".into(),
    }
    .arguments()
    .into_iter()
    .map(|argument| argument.into_string().unwrap())
    .collect()
}

fn has(arguments: &[String], flag: &str, value: &str) -> bool {
    arguments.windows(2).any(|pair| pair == [flag, value])
}

#[test]
fn retrieval_options_depend_on_an_index() {
    let rvc = |index: Option<PathBuf>| {
        arguments(Files::Rvc {
            checkpoint: "voice.pth".into(),
            index,
        })
    };
    let plain = rvc(None);
    assert!(has(&plain, "--family", "rvc") && has(&plain, "--task", "vc"));
    assert!(has(
        &plain,
        "--request-option",
        "voice_model_path=voice.pth"
    ));
    assert!(has(&plain, "--request-option", "semitone_shift=-3"));
    assert_eq!(plain.iter().filter(|a| *a == "--request-option").count(), 2);
    let indexed = rvc(Some("voice.index".into()));
    let index = "retrieval_index_file=voice.index";
    assert!(has(&indexed, "--request-option", index));
    assert!(has(&indexed, "--request-option", "retrieval_blend=0.5"));
}

#[test]
fn a_recording_is_handed_over_as_the_reference_voice() {
    let arguments = arguments(Files::Recording("voice.wav".into()));
    assert!(has(&arguments, "--family", "soulx_singer") && has(&arguments, "--task", "svc"));
    assert!(has(&arguments, "--voice-ref", "voice.wav"));
    assert!(has(&arguments, "--request-option", "pitch_shift=-3"));
}

/// Convert the real track `vocals.wav` (float32, 44.1 kHz, stereo) of the folder `MUSIC_VOICE_QA`
/// with the model and voice files next to it. `MUSIC_VOICE_QA_RESOURCES` holds the engine.
async fn converts_a_real_track(kind: Kind, model: &str, voice: &[&str]) {
    let qa = PathBuf::from(std::env::var_os("MUSIC_VOICE_QA").unwrap());
    let resources = std::env::var_os("MUSIC_VOICE_QA_RESOURCES").unwrap();
    let vocals = std::fs::read(qa.join("vocals.wav")).unwrap();
    let (facts, _) = crate::audio_facts::float_data(&mut std::io::Cursor::new(&vocals)).unwrap();
    let fixture = Fixture::new(resources.into(), &vocals, facts.frames);
    fixture.enable();
    models::tests::install_real(&fixture.state, kind, &qa.join(model)).await;
    let files: Vec<_> = voice.iter().map(|file| qa.join(file)).collect();
    let voice = fixture.import(&files);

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
    let name = format!("converted-{}.wav", kind.family());
    std::fs::write(qa.join(name), converted).unwrap();
}

#[tokio::test]
#[ignore = "requires `rvc-base.safetensors`, `voice.pth`, `voice.index` and a packaged audio.cpp runtime"]
async fn converts_a_real_track_with_a_trained_voice() {
    let voice = ["voice.pth", "voice.index"];
    converts_a_real_track(Kind::Rvc, "rvc-base.safetensors", &voice).await;
}

#[tokio::test]
#[ignore = "requires `soulx-singer-svc-q8_0.gguf`, `voice.wav` and a packaged audio.cpp runtime"]
async fn converts_a_real_track_with_a_recording() {
    let model = "soulx-singer-svc-q8_0.gguf";
    converts_a_real_track(Kind::Recording, model, &["voice.wav"]).await;
}
