use super::{
    measure::{create, curve, Progress, Reference},
    store::Entry,
    Curve, OwnCurve,
};
use crate::{
    db::Database,
    error::{Error, Result},
    mastering::{
        curve::BANDS,
        plan::{balance, stages},
        profile::Profile,
        render::measure,
        tests::{noise, RATE},
        work::Work,
        Amount, Options, Preset, Spectral, Style,
    },
    state::AppState,
    stems::{
        jobs::Work as Queued,
        wave::{header, WaveFormat},
    },
};
use std::{
    cell::RefCell,
    io::Write,
    path::{Path, PathBuf},
};
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

/// A mono file of `seconds` with noise at `gain`, darker the closer `dull` is to 1.
fn write(path: &Path, rate: u32, seconds: u32, gain: f64, dull: f64) {
    let (mut seed, mut last) = (7, 0.0);
    let frames = rate * seconds;
    let mut file = std::fs::File::create(path).unwrap();
    header(&mut file, WaveFormat::Float32, u64::from(frames), rate, 1).unwrap();
    let samples: Vec<u8> = (0..frames)
        .flat_map(|_| {
            last = dull * last + (1.0 - dull) * noise(&mut seed);
            ((gain * last) as f32).to_le_bytes()
        })
        .collect();
    file.write_all(&samples).unwrap();
}

fn work() -> Work {
    Work::new(CancellationToken::new())
}

fn levels(curve: &Curve) -> Vec<Option<f64>> {
    curve.bands().map(|(_, level)| level).collect()
}

/// How far two curves lie apart in the band where they differ most.
fn apart(one: &Curve, other: &Curve) -> f64 {
    let deviation = one.deviation(other);
    levels(&deviation)
        .into_iter()
        .map(|level| level.expect("both curves hold every band").abs())
        .fold(0.0, f64::max)
}

/// Three seconds of equally loud tones as a mono file.
fn write_tones(path: &Path, rate: u32, tones: &[f64]) {
    let frames = rate * 3;
    let mut file = std::fs::File::create(path).unwrap();
    header(&mut file, WaveFormat::Float32, u64::from(frames), rate, 1).unwrap();
    let samples: Vec<u8> = (0..frames)
        .flat_map(|frame| {
            let time = std::f64::consts::TAU * f64::from(frame) / f64::from(rate);
            let sum: f64 = tones.iter().map(|tone| (tone * time).sin()).sum();
            ((0.05 * sum) as f32).to_le_bytes()
        })
        .collect();
    file.write_all(&samples).unwrap();
}

/// "Balanced" at full strength towards `levels`, without the spectral filter.
fn towards(levels: Curve) -> Options {
    Options {
        spectral: Spectral::Off,
        style_amount: Amount(100),
        curve: Some(OwnCurve {
            id: Uuid::nil(),
            levels,
        }),
        ..Options::default()
    }
}

/// How far the filters of a master of `profile` change a quiet tone, in decibels.
fn response(profile: &Profile, options: Options, frequency: f64) -> f64 {
    let turn = std::f64::consts::TAU * frequency / f64::from(RATE);
    let tone: Vec<_> = (0..RATE)
        .map(|frame| [1e-3 * (turn * f64::from(frame)).sin(); 2])
        .collect();
    let mut block = tone.clone();
    for stage in &mut stages(profile, options, f64::from(RATE)) {
        stage.process(&mut block);
    }
    let settled = |block: &[[f64; 2]]| -> f64 {
        let tail = &block[RATE as usize / 2..];
        tail.iter().map(|pair| pair[0] * pair[0]).sum()
    };
    10.0 * (settled(&block) / settled(&tone)).log10()
}

/// A library with one finished song.
fn studio() -> (tempfile::TempDir, AppState) {
    let root = tempfile::tempdir().unwrap();
    let db = Database::open(root.path()).unwrap();
    let songs = PathBuf::from(db.settings().unwrap().songs_dir);
    std::fs::create_dir_all(&songs).unwrap();
    write(&songs.join("song.wav"), RATE, 2, 0.1, 0.0);
    db.lock()
        .execute(
            "INSERT INTO songs(id,group_id,created_at,status,title,caption,seed,params,file)
             VALUES('song','group','2026-01-01','done','Harbour','piano',7,'{}','song.wav')",
            [],
        )
        .unwrap();
    (root, AppState::new(db, PathBuf::new()))
}

async fn compute(state: &AppState, name: &str, references: &[Reference]) -> Result<Entry> {
    create(state, name, references, &CancellationToken::new(), |_| {}).await
}

fn aiming_for(id: Uuid) -> Options {
    Options {
        curve: Some(OwnCurve {
            id,
            levels: Curve::default(),
        }),
        ..Options::default()
    }
}

#[test]
fn every_song_counts_the_same_however_loud_or_long_it_is() {
    let folder = tempfile::tempdir().unwrap();
    let measured = |name: &str, seconds, gain, dull| {
        let path = folder.path().join(name);
        write(&path, RATE, seconds, gain, dull);
        curve(&path, &work()).unwrap()
    };
    let bright = measured("bright.wav", 5, 0.1, 0.0);
    let dark = measured("dark.wav", 5, 0.1, 0.8);
    let louder_and_longer = measured("long.wav", 40, 0.8, 0.8);
    assert!(apart(&bright, &dark) > 6.0);
    let even = Curve::mean(&[bright, dark]);
    let uneven = Curve::mean(&[bright, louder_and_longer]);
    assert!(apart(&even, &uneven) < 1.0);
    for (center, level) in even.bands() {
        let at = |curve: &Curve| curve.level((center, center)).unwrap();
        let step = level.unwrap() - (at(&bright) + at(&dark)) / 2.0;
        assert!(step.abs() < 1.5, "{center} Hz: {step}");
    }
}

#[test]
fn a_band_that_one_song_lacks_leaves_no_step_in_the_curve() {
    let full = Curve::from_fn(|_| Some(0.0));
    let half = Curve::from_fn(|frequency| (frequency < 9_000.0).then_some(-4.0));
    let mean = Curve::mean(&[full, half]);
    for (center, level) in mean.bands() {
        assert_eq!(level.is_some(), center < 9_000.0, "{center} Hz");
        assert!(level.unwrap_or_default().abs() < 1e-9, "{center} Hz");
    }
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("telephone.wav");
    write(&path, 16_000, 5, 0.1, 0.0);
    let telephone = levels(&curve(&path, &work()).unwrap());
    assert!(telephone[0].is_some() && telephone[BANDS - 1].is_none());
    let residue = Curve::from_fn(|frequency| Some(if frequency < 9_000.0 { 0.0 } else { -80.0 }));
    assert_eq!(levels(&residue.above(-60.0))[BANDS - 1], None);
    assert_eq!(Curve::mean(&[]), Curve::default());
}

#[test]
fn a_song_measured_as_its_own_curve_stays_unchanged_at_any_strength() {
    let folder = tempfile::tempdir().unwrap();
    for (rate, dull) in [(44_100, 0.0), (48_000, 0.0), (48_000, 0.8), (16_000, 0.5)] {
        let path = folder.path().join("song.wav");
        write(&path, rate, 5, 0.1, dull);
        let levels = curve(&path, &work()).unwrap();
        let profile = measure(&path, &work()).unwrap();
        for amount in (0..=100).map(Amount) {
            let options = Options {
                style_amount: amount,
                curve: Some(OwnCurve {
                    id: Uuid::nil(),
                    levels,
                }),
                ..Options::default()
            };
            let gains = balance(&profile, Preset::Balanced, &options.goal(&profile.spectrum));
            assert!(
                gains.iter().all(|gain| gain.abs() < 1e-9),
                "{rate} {dull} {amount:?} {gains:?}"
            );
        }
    }
}

#[test]
fn a_song_of_few_tones_stays_unchanged_with_its_own_mean() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("tones.wav");
    for tones in [&[281.25, 750.0][..], &[60.0, 1_000.0, 6_000.0]] {
        write_tones(&path, 48_000, tones);
        let mean = Curve::mean(&[curve(&path, &work()).unwrap()]);
        let profile = measure(&path, &work()).unwrap();
        let options = towards(mean);
        let gains = balance(&profile, Preset::Balanced, &options.goal(&profile.spectrum));
        assert!(
            gains.iter().all(|gain| gain.abs() < 1e-9),
            "{tones:?} {gains:?}"
        );
    }
}

#[test]
fn a_range_the_curve_does_not_know_is_not_filtered() {
    let folder = tempfile::tempdir().unwrap();
    let (reference, song) = (
        folder.path().join("low.wav"),
        folder.path().join("song.wav"),
    );
    write(&reference, 16_000, 5, 0.1, 0.0);
    write(&song, RATE, 5, 0.1, 0.9);
    let levels = Curve::mean(&[curve(&reference, &work()).unwrap()]);
    let profile = measure(&song, &work()).unwrap();
    for preset in [Preset::Balanced, Preset::Warm, Preset::Clear] {
        let options = Options {
            preset,
            ..towards(levels)
        };
        for frequency in [10_000.0, 12_000.0, 16_000.0] {
            let change = response(&profile, options, frequency);
            assert!(change.abs() < 0.1, "{preset:?} {frequency} Hz: {change} dB");
        }
    }
    write(&reference, RATE, 5, 0.1, 0.0);
    let full = Curve::mean(&[curve(&reference, &work()).unwrap()]);
    assert!(response(&profile, towards(full), 12_000.0) > 3.0);
}

#[tokio::test]
async fn songs_and_files_become_one_curve_and_leave_no_trace() {
    let (root, state) = studio();
    let outside = tempfile::tempdir().unwrap();
    let file = outside.path().join("Secret Reference.wav");
    write(&file, 44_100, 5, 0.5, 0.8);
    let steps = RefCell::new(Vec::new());
    let entry = create(
        &state,
        "  Mine ",
        &[
            Reference::Song("song".into()),
            Reference::File(file.clone()),
        ],
        &CancellationToken::new(),
        |update| steps.borrow_mut().push(update),
    )
    .await
    .unwrap();
    assert_eq!(entry.name, "Mine");
    let expected = [0, 1].map(|done| Progress { done, total: 2 });
    assert_eq!(*steps.borrow(), expected);
    let song = root.path().join("songs/song.wav");
    let mean = Curve::mean(&[&song, &file].map(|path| curve(path, &work()).unwrap()));
    let stored = state.db.resolve_curve(aiming_for(entry.id)).unwrap();
    assert!(apart(&stored.curve.unwrap().levels, &mean) < 1e-9);
    let desks = std::fs::read_dir(root.path().join("stems/masters")).unwrap();
    assert_eq!(desks.count(), 0);
    let row: String = state
        .db
        .lock()
        .query_row(
            "SELECT id||name||levels||created_at FROM master_curves",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert!(!row.contains("Secret") && !row.contains("song"));
}

#[tokio::test]
async fn songs_without_common_ranges_make_no_curve() {
    let (_root, state) = studio();
    let outside = tempfile::tempdir().unwrap();
    let files = [("low.wav", 550.0), ("high.wav", 2_000.0)].map(|(name, tone)| {
        let path = outside.path().join(name);
        write_tones(&path, RATE, &[tone]);
        Reference::File(path)
    });
    for file in &files {
        let Reference::File(path) = file else {
            unreachable!()
        };
        curve(path, &work()).unwrap();
    }
    let error = compute(&state, "Mine", &files).await.unwrap_err();
    assert_eq!(error.to_string(), "master_curve_disjoint");
    assert!(state.db.master_curves().unwrap().is_empty());
}

/// Replace the audio of the song in `studio` with a compressed file.
fn compress(root: &Path, state: &AppState) {
    std::fs::write(root.join("songs/song.mp3"), b"compressed").unwrap();
    let con = state.db.lock();
    con.execute("UPDATE songs SET file='song.mp3'", []).unwrap();
}

fn assert_no_working_files(root: &Path) {
    assert!(!root.join("export").exists());
    let desks = std::fs::read_dir(root.join("stems/masters")).unwrap();
    assert_eq!(desks.count(), 0);
}

#[tokio::test]
async fn an_undecodable_library_song_leaves_no_working_files() {
    let (root, state) = studio();
    compress(root.path(), &state);
    let songs = [Reference::Song("song".into())];
    let error = compute(&state, "Mine", &songs).await.unwrap_err();
    assert_eq!(error.to_string(), "audio_read");
    assert_no_working_files(root.path());
}

/// A codec that hands out a finished WAV file runs below the real supervisor.
#[cfg(unix)]
#[tokio::test]
#[ignore = "requires MUSIC_ENGINE_QA_SUPERVISOR, the path of the built app"]
async fn a_decoded_library_song_leaves_no_working_files() {
    use std::os::unix::fs::PermissionsExt;
    let (root, mut state) = studio();
    compress(root.path(), &state);
    let resources = tempfile::tempdir().unwrap();
    let codec = crate::audio_export::codec_path(resources.path());
    std::fs::create_dir_all(codec.parent().unwrap()).unwrap();
    let wav = root.path().join("songs/song.wav");
    let script = format!("#!/bin/sh\ncp '{}' \"$4\"\n", wav.display());
    std::fs::write(&codec, script).unwrap();
    std::fs::set_permissions(&codec, std::fs::Permissions::from_mode(0o755)).unwrap();
    state.resources = resources.path().into();
    let songs = [Reference::Song("song".into())];
    compute(&state, "Mine", &songs).await.unwrap();
    assert_no_working_files(root.path());
}

#[test]
fn an_import_takes_only_curves_the_app_could_have_written() {
    let (_root, state) = studio();
    let con = state.db.lock();
    con.execute_batch(
        "ATTACH ':memory:' AS legacy;
         CREATE TABLE legacy.master_curves(id,name,levels,created_at);",
    )
    .unwrap();
    let flat = serde_json::to_string(&Curve::from_fn(|_| Some(0.0))).unwrap();
    let id = "4d2b6e0a-0000-4000-8000-00000000000";
    let extreme = flat.replacen("0.0", "500.0", 1);
    let silent = flat.replace("0.0", "null");
    for (id, name, levels) in [
        (format!("{id}1"), "Good", flat.as_str()),
        ("broken".into(), "Bad id", &flat),
        (format!("{id}2"), "Two\nlines", &flat),
        (format!("{id}3"), "Short", "[0.0]"),
        (format!("{id}4"), "Extreme", &extreme),
        (format!("{id}5"), "No body", &silent),
        (format!("{id}6"), "No numbers", "{}"),
    ] {
        con.execute(
            "INSERT INTO legacy.master_curves VALUES(?1,?2,?3,'2026-01-01')",
            [&id, name, levels],
        )
        .unwrap();
    }
    con.execute(
        "INSERT INTO legacy.master_curves VALUES(NULL,'No id',?1,'2026-01-01')",
        [&flat],
    )
    .unwrap();
    super::store::import(&con).unwrap();
    drop(con);
    let curves = state.db.master_curves().unwrap();
    assert_eq!(curves.len(), 1);
    assert_eq!(curves[0].name, "Good");
}

#[tokio::test]
async fn unsuitable_songs_are_refused_without_naming_a_path() {
    let (root, state) = studio();
    let outside = tempfile::tempdir().unwrap();
    let file = |name: &str| Reference::File(outside.path().join(name));
    write(&outside.path().join("silent.wav"), RATE, 2, 0.0, 0.0);
    std::fs::write(outside.path().join("broken.wav"), b"no audio").unwrap();
    std::fs::write(outside.path().join("notes.txt"), b"text").unwrap();
    std::fs::write(outside.path().join("broken.flac"), b"fLaC").unwrap();
    let huge = std::fs::File::create(outside.path().join("huge.wav")).unwrap();
    huge.set_len(251 * 1024 * 1024).unwrap();
    let mut long = std::fs::File::create(outside.path().join("long.wav")).unwrap();
    header(&mut long, WaveFormat::Pcm16, 8_000 * 1_801, 8_000, 1).unwrap();
    long.set_len(44 + 8_000 * 1_801 * 2).unwrap();
    for (name, code) in [
        ("silent.wav", Some("master_curve_silent")),
        ("notes.txt", Some("audio_type")),
        ("huge.wav", Some("master_curve_size")),
        ("long.wav", Some("master_curve_length")),
        ("missing.wav", Some("audio_read")),
        ("broken.wav", None),
        ("broken.flac", None),
    ] {
        let error = compute(&state, "Mine", &[file(name)]).await.unwrap_err();
        let text = error.to_string();
        assert!(!text.contains(&*outside.path().to_string_lossy()), "{text}");
        assert!(!text.contains(name), "{text}");
        if let Some(code) = code {
            assert_eq!(text, code, "{name}");
        }
    }
    let many: Vec<_> = (0..21).map(|_| Reference::Song("song".into())).collect();
    for references in [&many[..], &[]] {
        let error = compute(&state, "Mine", references).await.unwrap_err();
        assert_eq!(error.to_string(), "master_curve_songs");
    }
    assert!(compute(&state, "Mine", &[Reference::Song("gone".into())])
        .await
        .is_err());
    assert!(state.db.master_curves().unwrap().is_empty());
    drop(root);
}

#[tokio::test]
async fn a_cancelled_measurement_stores_nothing() {
    let (_root, state) = studio();
    let cancel = CancellationToken::new();
    let songs = [
        Reference::Song("song".into()),
        Reference::Song("song".into()),
    ];
    let stop = |update: Progress| {
        if update.done == 1 {
            cancel.cancel();
        }
    };
    let result = create(&state, "Mine", &songs, &cancel, stop).await;
    assert!(matches!(result, Err(Error::Cancelled)));
    assert!(state.db.master_curves().unwrap().is_empty());
}

#[test]
fn curves_keep_unique_names_through_renaming_and_deleting() {
    let (_root, state) = studio();
    let db = &state.db;
    let flat = Curve::from_fn(|_| Some(0.0));
    let first = db.add_master_curve("Warm", &flat).unwrap();
    let second = db.add_master_curve("Club", &flat).unwrap();
    let refused = |result: Result<()>| result.unwrap_err().to_string();
    let added = db.add_master_curve("Warm ", &flat).map(|_| ());
    assert_eq!(refused(added), "master_curve_name_taken");
    assert_eq!(
        refused(db.check_curve_name("Warm")),
        "master_curve_name_taken"
    );
    let taken = db.rename_master_curve(second.id, "Warm");
    assert_eq!(refused(taken), "master_curve_name_taken");
    for name in ["", "  ", "a\nb", &"a".repeat(61)] {
        let invalid = db.rename_master_curve(first.id, name);
        assert_eq!(refused(invalid), "master_curve_name");
    }
    db.rename_master_curve(first.id, "WARM").unwrap();
    db.rename_master_curve(second.id, "Night").unwrap();
    // Every script is compared the same way, letter by letter.
    for name in ["Über", "über", "night"] {
        let extra = db.add_master_curve(name, &flat).unwrap();
        db.delete_master_curve(extra.id).unwrap();
    }
    let names = || -> Vec<String> {
        let curves = db.master_curves().unwrap();
        curves.into_iter().map(|curve| curve.name).collect()
    };
    assert_eq!(names(), ["Night", "WARM"]);
    db.delete_master_curve(first.id).unwrap();
    assert_eq!(names(), ["Night"]);
    let gone = db.rename_master_curve(first.id, "Back");
    assert_eq!(refused(gone), "master_curve_unknown");
}

#[test]
fn a_queued_master_keeps_its_curve_after_it_was_renamed_and_deleted() {
    let (root, state) = studio();
    let levels = Curve::from_fn(|frequency| Some(-(frequency / 1_000.0).log2()));
    let entry = state.db.add_master_curve("Mine", &levels).unwrap();
    let options = aiming_for(entry.id);
    state.db.enqueue_master("song", options).unwrap();
    state.db.rename_master_curve(entry.id, "Yours").unwrap();
    state.db.delete_master_curve(entry.id).unwrap();
    drop(state);

    let restored = Database::open(root.path()).unwrap();
    let Some(Queued::Master(id)) = restored.claim_work().unwrap() else {
        panic!("the master was not queued");
    };
    let job = restored.master_job(&id).unwrap();
    assert!(apart(&job.options.curve.unwrap().levels, &levels) < 1e-9);
    let known = job.options.for_song(&job.song);
    assert_eq!((known.style, known.curve), (None, job.options.curve));

    restored.cancel_master(&id).unwrap();
    let again = restored.enqueue_master("song", options).unwrap_err();
    assert_eq!(again.to_string(), "master_curve_unknown");
}

#[test]
fn a_master_takes_either_a_style_or_a_stored_curve() {
    let (_root, state) = studio();
    let entry = state
        .db
        .add_master_curve("Mine", &Curve::from_fn(|_| Some(0.0)))
        .unwrap();
    let both = Options {
        style: Some(Style::Pop),
        ..aiming_for(entry.id)
    };
    let refused = state.db.enqueue_master("song", both).unwrap_err();
    assert_eq!(refused.to_string(), "master_curve_style");
    assert!(!aiming_for(entry.id).valid());
    let old: Options = serde_json::from_str(r#"{"style":"pop","tracks":false}"#).unwrap();
    assert_eq!((old.style, old.curve), (Some(Style::Pop), None));
}
