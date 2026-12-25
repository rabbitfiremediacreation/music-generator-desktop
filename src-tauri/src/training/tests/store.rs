use super::*;
use crate::training::{dataset::DatasetChange, readiness::Issue, sections::sections};

#[tokio::test]
async fn a_new_recording_waits_for_the_decisions_of_the_user() {
    let studio = Studio::new();
    assert_eq!(studio.dataset().issues, [Issue::NoTrainingClip]);

    studio.add(&studio.file("Rain.wav", 200, 2)).await.unwrap();
    let dataset = studio.dataset();
    let recording = &dataset.recordings[0];
    assert!(dataset.issues.is_empty() && !dataset.ready);
    assert_eq!(recording.name, "Rain");
    assert_eq!(recording.usage_right, None);
    assert_eq!(recording.issues, [Issue::UsageRight]);
    assert_eq!(recording.clips.len(), 1);
    assert_eq!(
        (recording.clips[0].start, recording.clips[0].end),
        (0.0, 2.0)
    );
    assert_eq!(recording.clips[0].issues, [Issue::Caption]);

    assert!(Studio::ready(1, 2).await.dataset().ready);
}

#[tokio::test]
async fn the_length_of_a_clip_is_judged_where_it_is_cut() {
    let studio = Studio::ready(1, 3).await;
    let clip = studio.dataset().recordings[0].clips[0].id.clone();
    let cut = |start, end| {
        let change = ClipChange {
            start: Some(start),
            end: Some(end),
            ..Default::default()
        };
        studio.db().update_training_clip(&clip, &change)
    };
    for (start, end, issues) in [
        (0.1, 1.1, vec![]),
        (1.0, 1.9, vec![Issue::TooShort]),
        (2.0, 1.0, vec![Issue::TooShort]),
    ] {
        cut(start, end).unwrap();
        assert_eq!(studio.dataset().recordings[0].clips[0].issues, issues);
    }
    for (start, end) in [(-0.1, 2.0), (0.0, 3.1), (f64::NAN, 2.0)] {
        assert_eq!(cut(start, end).unwrap_err().to_string(), "training_range");
    }
}

#[tokio::test]
async fn a_clip_beyond_ten_minutes_is_too_long_until_it_is_split() {
    let studio = Studio::ready(1, 601).await;
    let recording = &studio.dataset().recordings[0];
    assert_eq!(recording.clips[0].issues, [Issue::TooLong]);

    studio
        .db()
        .split_training_clip(&recording.clips[0].id, 30.0)
        .unwrap();
    let dataset = studio.dataset();
    let clips = &dataset.recordings[0].clips;
    assert!(dataset.ready);
    assert_eq!(clips.len(), 20);
    assert_eq!((clips[19].start, clips[19].end), (570.0, 601.0));
    assert!(clips.iter().all(|clip| clip.caption == "Take 0"));
}

#[test]
fn a_short_rest_joins_the_section_before_it() {
    let ends = |start, end| -> Vec<f64> {
        let sections = sections(start, end, 30.0).unwrap();
        sections.into_iter().map(|(_, end)| end).collect()
    };
    assert_eq!(ends(0.0, 64.9), [30.0, 64.9]);
    assert_eq!(ends(0.0, 65.0), [30.0, 60.0, 65.0]);
    assert_eq!(ends(10.0, 70.0), [40.0, 70.0]);
    assert_eq!(ends(0.0, 12.0), [12.0]);
    for seconds in [0.0, 4.9, 300.1, f64::NAN] {
        assert!(sections(0.0, 60.0, seconds).is_err(), "{seconds}");
    }
}

#[tokio::test]
async fn every_fifth_recording_is_proposed_for_the_listening_test() {
    use Split::{HeldOut, Train};
    let studio = Studio::ready(4, 1).await;
    assert_eq!(splits(&studio.dataset()), [Train; 4]);

    for index in 4..10 {
        let path = studio.file("More.wav", 200 + index, 1);
        studio.add(&path).await.unwrap();
    }
    let proposed = [
        Train, Train, Train, Train, HeldOut, Train, Train, Train, Train, HeldOut,
    ];
    assert_eq!(splits(&studio.dataset()), proposed);
}

#[tokio::test]
async fn the_user_decides_about_the_split_and_all_clips_follow() {
    let studio = Studio::ready(1, 2).await;
    let recording = studio.dataset().recordings[0].id.clone();
    studio.db().add_training_clip(&recording).unwrap();
    let held_out = RecordingChange {
        split: Some(Split::HeldOut),
        ..Default::default()
    };
    studio
        .db()
        .update_training_recording(&recording, &held_out)
        .unwrap();
    let dataset = studio.dataset();
    assert_eq!(dataset.recordings[0].clips.len(), 2);
    assert_eq!(dataset.issues, [Issue::NoTrainingClip]);
}

#[tokio::test]
async fn changing_one_field_keeps_all_others() {
    let studio = Studio::ready(1, 2).await;
    let db = studio.db();
    let id = &studio.dataset().recordings[0].id;
    let facts = RecordingChange {
        language: Some("de".into()),
        bpm: Some(92),
        key: Some("A minor".into()),
        ..Default::default()
    };
    db.update_training_recording(id, &facts).unwrap();
    let name = RecordingChange {
        name: Some("  Night train ".into()),
        ..Default::default()
    };
    db.update_training_recording(id, &name).unwrap();
    let trigger = DatasetChange {
        trigger_word: Some("nightsong".into()),
        ..Default::default()
    };
    db.update_training_dataset(&studio.dataset, &trigger)
        .unwrap();

    let dataset = studio.dataset();
    let recording = &dataset.recordings[0];
    assert_eq!(
        (&*dataset.name, &*dataset.trigger_word),
        ("Night songs", "nightsong")
    );
    assert_eq!(recording.name, "Night train");
    assert_eq!(
        (&*recording.language, recording.bpm, &*recording.key),
        ("de", 92, "A minor")
    );
    assert_eq!(recording.usage_right, Some(UsageRight::Own));
}

#[tokio::test]
async fn impossible_values_are_refused_with_a_reason() {
    let studio = Studio::ready(1, 2).await;
    let recording = &studio.dataset().recordings[0];
    let change = |change: RecordingChange| {
        let result = studio
            .db()
            .update_training_recording(&recording.id, &change);
        result.unwrap_err().to_string()
    };
    let named = |name: &str| RecordingChange {
        name: Some(name.into()),
        ..Default::default()
    };
    assert_eq!(change(named(" ")), "training_name");
    assert_eq!(change(named(&"a".repeat(121))), "training_text_length");
    let fast = RecordingChange {
        bpm: Some(301),
        ..Default::default()
    };
    assert_eq!(change(fast), "training_tempo_range");
    let last = studio.db().remove_training_clip(&recording.clips[0].id);
    assert_eq!(last.unwrap_err().to_string(), "training_last_clip");
}

#[tokio::test]
async fn the_list_sums_up_every_dataset() {
    let studio = Studio::ready(2, 3).await;
    studio.db().create_training_dataset("Empty").unwrap();
    let list = studio.db().training_datasets().unwrap();
    let facts: Vec<_> = list
        .iter()
        .map(|item| (&*item.name, item.recordings, item.seconds, item.ready))
        .collect();
    assert_eq!(
        facts,
        [("Empty", 0, 0.0, false), ("Night songs", 2, 6.0, true)]
    );
}

#[tokio::test]
async fn deleting_a_dataset_forgets_everything_in_it() {
    let studio = Studio::ready(2, 1).await;
    let removed = studio
        .db()
        .delete_training_dataset(&studio.dataset)
        .unwrap();
    assert_eq!(removed.recordings.len(), 2);
    assert!(studio.db().training_recording_ids().unwrap().is_empty());
    let clips: i64 = studio
        .db()
        .lock()
        .query_row("SELECT COUNT(*) FROM training_clips", [], |row| row.get(0))
        .unwrap();
    assert_eq!(clips, 0);
}
