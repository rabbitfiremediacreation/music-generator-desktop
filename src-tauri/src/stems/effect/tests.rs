use super::*;
use crate::{
    error::Error,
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
use std::path::PathBuf;
use tempfile::TempDir;

mod real;

const FRAMES: u64 = 25 * RATE as u64;

/// A finished project with one vocal track that is loud from its fourth second on.
struct Studio {
    root: TempDir,
    state: AppState,
    project: String,
}

impl Studio {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let state = state(root.path(), PathBuf::new());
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
        std::fs::read_dir(self.root.path().join("stems/layers"))
            .unwrap()
            .count()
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
    assert_eq!(studio.roles(), [saved]);
    assert_eq!(studio.folders(), 1);
}

#[test]
fn a_running_generation_keeps_every_result() {
    let studio = Studio::new();
    studio.halved();
    let state = studio.state.runtime.clone();
    let operation = state.try_begin(crate::runtime::OperationKind::StemGeneration);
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
    let request = json!({"project_id": studio.project, "kind": "mix", "mix": mix, "format": "wav", "wav_format": "float32"});
    let request = serde_json::from_value(request).unwrap();
    let id = export::start(&studio.state, request).unwrap();
    assert!(studio.state.db.claim_work().unwrap().is_some());
    export::run(&studio.state, &id, &CancellationToken::new(), || {}).await;
    let export = export::get(&studio.state, &id).unwrap();
    assert_eq!(export.status, "done", "{:?}", export.error);
    assert_eq!(
        samples(&export::path(&studio.state, &id, 0).unwrap()),
        studio.audio(&rendered)
    );
}
