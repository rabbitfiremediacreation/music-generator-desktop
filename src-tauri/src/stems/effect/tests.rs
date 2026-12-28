use super::*;
use crate::{
    db::Database,
    error::Error,
    media_folder,
    stems::{
        export, mix,
        tests::{
            project_management::{insert_job, insert_source},
            state,
        },
        wave::{header, WaveFormat},
    },
};
use rusqlite::params;
use serde_json::json;
use std::{path::PathBuf, sync::Arc};
use tempfile::TempDir;

mod real;

const FRAMES: u64 = 25 * RATE as u64;

/// A finished project with one vocal track that is loud from its fourth second on.
struct Studio {
    root: TempDir,
    state: Arc<AppState>,
    project: String,
}

impl Studio {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let state = Arc::new(state(root.path(), PathBuf::new()));
        let source = insert_source(&state, "gone");
        let project = insert_job(&state, &source, "done", false, "2026-01-01");
        state.db.lock().execute(
            "UPDATE stem_jobs SET result=json_set(result,'$.frames',?1,'$.source_frames',?1,'$.source_start_frame',?2) WHERE id=?3",
            params![FRAMES, RATE, project],
        ).unwrap();
        let folder = root.path().join("stems/projects").join(&project);
        std::fs::create_dir_all(&folder).unwrap();
        let mut wave = Vec::new();
        header(&mut wave, WaveFormat::Float32, FRAMES, RATE, 2).unwrap();
        for frame in 0..FRAMES {
            let level = if frame < 4 * u64::from(RATE) {
                0.1
            } else {
                0.5
            };
            let sample = level * (frame as f32 * 0.05).sin();
            wave.extend([sample, -sample].into_iter().flat_map(f32::to_le_bytes));
        }
        std::fs::write(folder.join("vocals.wav"), wave).unwrap();
        Self {
            root,
            state,
            project,
        }
    }

    fn audio(&self, role: &str) -> Vec<f32> {
        let job = jobs::get(&self.state, &self.project).unwrap();
        samples(&layer::audio_path(&self.state, &job, role).unwrap())
    }

    /// Send the vocals through something that halves them like an effect would.
    fn halved(&self) -> TrackEffect {
        self.apply("vocals", halve).unwrap()
    }

    fn apply(
        &self,
        source: &str,
        render: impl FnOnce(&Effect, &Path, &Path, Timing) -> Result<()>,
    ) -> Result<TrackEffect> {
        let cancel = CancellationToken::new();
        apply(&self.state, &self.project, origin(source), &cancel, render)
    }

    /// Save a mix that plays `layer` instead of the vocals.
    fn save(&self, layer: &str) -> mix::Version {
        let job = jobs::get(&self.state, &self.project).unwrap();
        let mut mix = mix::Mix::defaults(job.complete().unwrap());
        mix.tracks[0].replacement = Some(layer.into());
        mix::save(&self.state, &self.project, None, "Mix", mix).unwrap()
    }

    fn roles(&self) -> Vec<String> {
        let effects = list(&self.state, &self.project).unwrap();
        effects.into_iter().map(|effect| effect.role).collect()
    }

    /// The folders of all layers that still exist.
    fn folders(&self) -> usize {
        let layers = self.state.db.media().unwrap().stems().join("layers");
        std::fs::read_dir(layers).unwrap().count()
    }

    async fn move_media(&self, folder: &Path) -> Result<()> {
        let request = media_folder::Request {
            media_dir: folder.to_string_lossy().into(),
        };
        media_folder::change(self.state.clone(), request, |_| Ok(()), |_| {}).await?;
        Ok(())
    }

    /// Export the saved `mix` and read the result.
    async fn exported(&self, mix: &mix::Mix) -> Vec<f32> {
        let request = json!({"project_id": self.project, "kind": "mix", "mix": mix, "format": "wav", "wav_format": "float32"});
        let id = export::start(&self.state, serde_json::from_value(request).unwrap()).unwrap();
        assert!(self.state.db.claim_work().unwrap().is_some());
        export::run(&self.state, &id, &CancellationToken::new(), || {}).await;
        let export = export::get(&self.state, &id).unwrap();
        assert_eq!(export.status, "done", "{:?}", export.error);
        samples(&export::path(&self.state, &id, 0).unwrap())
    }
}

fn origin(source: &str) -> Origin {
    let effect = json!({"bundle": "/a.vst3", "class_id": "AB", "name": "Tape", "vendor": "Maker", "state": "c3RhdGU="});
    Origin {
        source: source.into(),
        effect: serde_json::from_value(effect).unwrap(),
    }
}

fn halve(_: &Effect, input: &Path, output: &Path, _: Timing) -> Result<()> {
    let mut wave = Vec::new();
    header(&mut wave, WaveFormat::Float32, FRAMES, RATE, 2)?;
    wave.extend(
        samples(input)
            .into_iter()
            .flat_map(|sample| (sample * 0.5).to_le_bytes()),
    );
    std::fs::write(output, wave)?;
    Ok(())
}

fn samples(path: &Path) -> Vec<f32> {
    let bytes = std::fs::read(path).unwrap();
    let (_, start) = crate::audio_facts::float_data(&mut std::io::Cursor::new(&bytes)).unwrap();
    bytes[start as usize..]
        .as_chunks::<4>()
        .0
        .iter()
        .map(|sample| f32::from_le_bytes(*sample))
        .collect()
}

#[test]
fn the_whole_track_becomes_a_layer_that_knows_where_it_comes_from() {
    let studio = Studio::new();
    let dry = studio.audio("vocals");
    let rendered = studio
        .apply("vocals", |effect, input, output, timing| {
            assert_eq!(samples(input), dry);
            assert_eq!((timing.tempo, timing.start), (120.0, u64::from(RATE)));
            halve(effect, input, output, timing)
        })
        .unwrap();
    assert_eq!(studio.audio("vocals"), dry);
    let halved: Vec<_> = dry.iter().map(|sample| sample * 0.5).collect();
    assert_eq!(studio.audio(&rendered.role), halved);
    let folder = layer::path(&studio.state, &studio.project, &rendered.role).unwrap();
    assert_eq!(folder.parent().unwrap().read_dir().unwrap().count(), 1);
    assert_eq!(rendered.origin, origin("vocals"));
    assert_eq!(
        json!(rendered),
        json!({"role": rendered.role, "source": "vocals", "bundle": "/a.vst3", "class_id": "AB",
            "name": "Tape", "vendor": "Maker", "state": "c3RhdGU="})
    );
    assert_eq!(
        list(&studio.state, &studio.project).unwrap(),
        [rendered],
        "the settings survive a restart"
    );
}

#[test]
fn a_repair_stays_below_the_effect() {
    let studio = Studio::new();
    let repair = json!({"whole_track": true, "low_hz": 300, "high_hz": 400, "reduction_db": 12});
    let repaired = crate::stems::spectral::apply(
        &studio.state,
        &studio.project,
        "vocals",
        &serde_json::from_value(repair).unwrap(),
        &CancellationToken::new(),
    )
    .unwrap();
    let rendered = studio.apply(&repaired.role, halve).unwrap();
    assert_eq!(rendered.origin.source, repaired.role);
    let halved: Vec<_> = studio
        .audio(&repaired.role)
        .iter()
        .map(|sample| sample * 0.5)
        .collect();
    assert_eq!(studio.audio(&rendered.role), halved);
    clean(&studio.state, &studio.project).unwrap();
    assert!(studio.roles().is_empty());
    assert_eq!(studio.folders(), 1, "only the effect is gone");
}

#[test]
fn a_failed_or_cancelled_effect_leaves_nothing_behind() {
    let studio = Studio::new();
    let failed = studio.apply("vocals", |_, _, _, _| Err(message("effect_crashed")));
    assert_eq!(failed.unwrap_err().to_string(), "effect_crashed");
    let cancelled = studio.apply("vocals", |_, _, _, _| Err(Error::Cancelled));
    assert!(matches!(cancelled, Err(Error::Cancelled)));
    let short = studio.apply("vocals", |_, _, output, _| {
        let mut wave = Vec::new();
        header(&mut wave, WaveFormat::Float32, 1, RATE, 2)?;
        wave.extend([0; 8]);
        Ok(std::fs::write(output, wave)?)
    });
    assert_eq!(short.unwrap_err().to_string(), "stem_output_alignment");
    assert!(studio.roles().is_empty());
    assert_eq!(studio.folders(), 0);
}

#[test]
fn only_results_without_a_mix_or_a_waiting_export_disappear() {
    let studio = Studio::new();
    let [saved, exported, undone] = [(); 3].map(|()| studio.halved().role);
    studio.save(&saved);
    let request = json!({"mix": {"tracks": [{"replacement": exported}]}}).to_string();
    let export = |status: &str| {
        studio.state.db.lock().execute(
            "INSERT OR REPLACE INTO stem_exports(id,project_id,request,status,created_at) VALUES('export',?1,?2,?3,'2026')",
            params![studio.project, request, status],
        ).unwrap()
    };
    export("queued");
    clean(&studio.state, &studio.project).unwrap();
    assert_eq!(studio.roles(), [saved.clone(), exported]);
    assert!(layer::path(&studio.state, &studio.project, &undone).is_err());
    export("done");
    clean(&studio.state, &studio.project).unwrap();
    assert_eq!(studio.roles(), [saved]);
    assert_eq!(studio.folders(), 1);
}

/// A mix from an agent can put the result of one track on another one, which then gets its own effect.
#[test]
fn a_result_stays_while_another_effect_was_made_from_it() {
    let studio = Studio::new();
    let inner = studio.halved().role;
    let outer = studio.apply(&inner, halve).unwrap().role;
    let version = studio.save(&outer);
    clean(&studio.state, &studio.project).unwrap();
    crate::stems::recover(&studio.state.db).unwrap();
    assert_eq!(studio.roles(), [inner.clone(), outer]);
    assert_eq!(studio.audio(&inner).len() as u64, FRAMES * 2);

    let forget = "DELETE FROM stem_mixes WHERE id=?1";
    let connection = studio.state.db.lock();
    connection.execute(forget, [version.id]).unwrap();
    drop(connection);
    for _ in 0..2 {
        clean(&studio.state, &studio.project).unwrap();
    }
    assert!(studio.roles().is_empty());
    assert_eq!(studio.folders(), 0);
}

#[test]
fn a_start_after_a_crash_removes_what_the_undo_history_needed() {
    let studio = Studio::new();
    let [saved, undone] = [(); 2].map(|()| studio.halved().role);
    studio.save(&saved);
    assert_eq!(studio.roles(), [saved.clone(), undone]);
    crate::stems::recover(&studio.state.db).unwrap();
    crate::stems::discard_leftovers(&studio.state.db).unwrap();
    assert_eq!(studio.roles(), [saved]);
    assert_eq!(studio.folders(), 1);
}

#[test]
fn a_song_in_the_trash_keeps_its_effects_and_their_tempo() {
    let studio = Studio::new();
    studio.state.db.lock().execute(
        "INSERT INTO main.songs(id,group_id,created_at,status,caption,seed,params) VALUES('gone','group','2026','done','Prompt',1,'{\"bpm\":90}')",
        [],
    ).unwrap();
    let tempo = |role: &str| {
        let mut tempo = 0.0;
        let render = |effect: &Effect, input: &Path, output: &Path, timing: Timing| {
            tempo = timing.tempo;
            halve(effect, input, output, timing)
        };
        studio.apply(role, render).unwrap();
        tempo
    };
    assert_eq!(tempo("vocals"), 90.0);
    let kept = studio.halved().role;
    studio.save(&kept);
    let before = (studio.audio(&kept), list(&studio.state, &studio.project));
    let song = |db: &Database| serde_json::to_value(db.song("gone").unwrap()).unwrap();
    let song_before = song(&studio.state.db);

    studio.state.db.trash_song("gone").unwrap();
    assert_eq!(tempo("vocals"), 90.0);
    clean(&studio.state, &studio.project).unwrap();
    let reopened = Database::open(studio.root.path()).unwrap();
    crate::stems::discard_leftovers(&reopened).unwrap();
    assert_eq!(studio.roles(), std::slice::from_ref(&kept));
    assert_eq!(studio.folders(), 1);

    reopened.restore_song("gone").unwrap();
    assert_eq!(song(&reopened), song_before);
    assert_eq!(song_before["stem_mix_count"], 1);
    assert_eq!(studio.audio(&kept), before.0);
    let mixes = mix::versions(&studio.state, &studio.project).unwrap();
    assert_eq!(mixes[0].mix.tracks[0].replacement, Some(kept));
}

#[test]
fn a_running_generation_keeps_every_result() {
    let studio = Studio::new();
    studio.halved();
    let state = studio.state.runtime.clone();
    let operation = state.try_begin(crate::runtime::OperationKind::StemGeneration);
    let busy = studio.apply("vocals", halve).unwrap_err();
    assert_eq!(busy.to_string(), "effect_busy");
    assert!(clean(&studio.state, &studio.project).is_err());
    assert_eq!(studio.roles().len(), 1);
    drop(operation);
    clean(&studio.state, &studio.project).unwrap();
    assert!(studio.roles().is_empty());
}

#[test]
fn the_window_plays_the_loudest_passage_of_the_track() {
    let studio = Studio::new();
    let target = studio.root.path().join("excerpt.wav");
    let cancel = CancellationToken::new();
    let timing = passage(&studio.state, &studio.project, "vocals", &target, &cancel).unwrap();
    let start = timing.start as usize / RATE as usize - 1;
    assert!((4..=5).contains(&start), "{start}");
    let first = start * RATE as usize * 2;
    let length = 20 * RATE as usize * 2;
    assert_eq!(
        samples(&target),
        studio.audio("vocals")[first..first + length]
    );
}

/// Without Labs, and without the plug-in, everything that was rendered still plays and exports.
#[tokio::test]
async fn a_finished_effect_is_exported_without_its_plug_in() {
    let studio = Studio::new();
    let rendered = studio.halved().role;
    let mix = studio.save(&rendered).mix;
    assert!(!studio.state.db.settings().unwrap().labs_vst3);
    assert_eq!(studio.exported(&mix).await, studio.audio(&rendered));
}

/// Everything about an effect happens in the folder the user chose, and nothing in the data folder.
#[tokio::test]
async fn effects_follow_the_media_folder() {
    let studio = Studio::new();
    let before = studio.halved().role;
    let expected = studio.audio(&before);
    let drive = tempfile::tempdir().unwrap();
    studio.move_media(drive.path()).await.unwrap();

    let after = studio.halved().role;
    let mix = studio.save(&after).mix;
    for role in [&before, &after] {
        let path = layer::path(&studio.state, &studio.project, role).unwrap();
        assert!(path.starts_with(drive.path().canonicalize().unwrap()));
        assert_eq!(studio.audio(role), expected);
    }
    assert_eq!(studio.exported(&mix).await, expected);
    let excerpt = studio.root.path().join("excerpt.wav");
    let cancel = CancellationToken::new();
    passage(&studio.state, &studio.project, &after, &excerpt, &cancel).unwrap();

    clean(&studio.state, &studio.project).unwrap();
    assert_eq!((studio.roles(), studio.folders()), (vec![after.clone()], 1));
    let undone = studio.halved().role;
    crate::stems::recover(&studio.state.db).unwrap();
    crate::stems::discard_leftovers(&studio.state.db).unwrap();
    assert!(layer::path(&studio.state, &studio.project, &undone).is_err());
    assert_eq!((studio.roles(), studio.folders()), (vec![after], 1));
    assert!(!studio.root.path().join("stems/layers").exists());
}

#[tokio::test(flavor = "multi_thread")]
async fn the_media_folder_stays_while_an_effect_is_rendered() {
    let studio = Studio::new();
    let drive = tempfile::tempdir().unwrap();
    let runtime = tokio::runtime::Handle::current();
    let rendered = tokio::task::block_in_place(|| {
        studio.apply("vocals", |effect, input, output, timing| {
            let refused = runtime.block_on(studio.move_media(drive.path()));
            assert!(refused.is_err());
            assert!(clean(&studio.state, &studio.project).is_err());
            halve(effect, input, output, timing)
        })
    });
    assert!(layer::path(&studio.state, &studio.project, &rendered.unwrap().role).is_ok());
}

/// Without its drive an unused result is forgotten, and its files go once the drive is back.
#[tokio::test]
async fn cleaning_up_works_without_the_drive() {
    let studio = Studio::new();
    let folder = tempfile::tempdir().unwrap();
    let (drive, unplugged) = (folder.path().join("drive"), folder.path().join("unplugged"));
    studio.move_media(&drive).await.unwrap();
    studio.halved();
    std::fs::rename(&drive, &unplugged).unwrap();
    clean(&studio.state, &studio.project).unwrap();
    assert!(studio.roles().is_empty());
    std::fs::rename(&unplugged, &drive).unwrap();
    assert_eq!(studio.folders(), 1);
    crate::stems::discard_leftovers(&studio.state.db).unwrap();
    assert_eq!(studio.folders(), 0);
}
