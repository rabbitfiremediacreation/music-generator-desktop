use music_generator::{db::Database, generation_limits::effective_steps, types::GenerateRequest};
use serde_json::json;

#[test]
fn metered_clips_store_derived_duration_and_reject_invalid_inputs() {
    use music_generator::{catalog, generation_limits::validate_request};
    let catalog = catalog::catalog();
    let profile = catalog
        .profiles
        .iter()
        .find(|profile| profile.selection.provider == "mimetic-a0")
        .unwrap();
    let caps = &profile.capabilities;
    let request = GenerateRequest {
        model_selection: Some(profile.selection.clone()),
        prompt: "bassline in C minor".into(),
        bars: Some(4),
        bpm: 60,
        duration: 600.0,
        seed: i64::from(u32::MAX),
        ..Default::default()
    };
    assert_eq!(validate_request(&request, caps).unwrap(), 16.0);
    let root = tempfile::tempdir().unwrap();
    let db = Database::open(root.path()).unwrap();
    let id = &db.enqueue(&request).unwrap()[0];
    let song = db.song(id).unwrap();
    assert_eq!(song.params["duration"], 16.0);
    assert_eq!(song.params["bars"], 4);
    assert_eq!(song.params["bpm"], 60);
    assert_eq!(song.params["seed"], u32::MAX);
    let loaded = serde_json::from_value(song.params).unwrap();
    assert_eq!(validate_request(&loaded, caps).unwrap(), 16.0);
    assert_eq!(
        validate_request(
            &GenerateRequest {
                bars: Some(1),
                bpm: 300,
                ..request.clone()
            },
            caps
        )
        .unwrap(),
        0.8,
    );
    for invalid in [
        GenerateRequest {
            bpm: 59,
            ..request.clone()
        },
        GenerateRequest {
            bpm: 0,
            ..request.clone()
        },
        GenerateRequest {
            bpm: 301,
            ..request.clone()
        },
        GenerateRequest {
            bars: Some(3),
            ..request.clone()
        },
        GenerateRequest {
            bars: None,
            ..request.clone()
        },
        GenerateRequest {
            prompt: " ".into(),
            ..request.clone()
        },
        GenerateRequest {
            prompt: "drums\0".into(),
            ..request.clone()
        },
        GenerateRequest {
            lyrics: "verse".into(),
            ..request.clone()
        },
        GenerateRequest {
            instrumental: false,
            ..request.clone()
        },
    ] {
        assert!(validate_request(&invalid, caps).is_err(), "{invalid:?}");
    }
    assert!(validate_request(&request, &catalog::GenerationCapabilities::ace_step()).is_err());
}

#[test]
fn metered_clips_queue_random_variants_as_separate_jobs_in_one_group() {
    use music_generator::{catalog, generation_limits::RANDOM_SEED_VARIANT_LIMIT};
    let catalog = catalog::catalog();
    let profile = catalog
        .profiles
        .iter()
        .find(|profile| profile.selection.provider == "mimetic-a0")
        .unwrap();
    let request = GenerateRequest {
        model_selection: Some(profile.selection.clone()),
        prompt: "bassline in C minor".into(),
        bars: Some(4),
        bpm: 60,
        variants: RANDOM_SEED_VARIANT_LIMIT,
        ..Default::default()
    };
    let root = tempfile::tempdir().unwrap();
    let db = Database::open(root.path()).unwrap();
    assert!(db
        .enqueue(&GenerateRequest {
            seed: 42,
            ..request.clone()
        })
        .is_err());
    assert!(db
        .enqueue(&GenerateRequest {
            variants: request.variants + 1,
            ..request.clone()
        })
        .is_err());
    let ids = db.enqueue(&request).unwrap();
    assert_eq!(ids.len() as u32, request.variants);
    let group_id = db.song(&ids[0]).unwrap().group_id;
    for id in ids {
        let song = db.song(&id).unwrap();
        assert_eq!(song.group_id, group_id);
        assert!((0..=i64::from(u32::MAX)).contains(&song.seed));
        assert_eq!(song.params["seed"], song.seed);
    }
}

#[test]
fn mimetic_jobs_persist_non_default_steps_and_cfg_and_restore_omitted_defaults() {
    use music_generator::{catalog, generation_limits::validate_request};
    let catalog = catalog::catalog();
    let profile = catalog
        .profiles
        .iter()
        .find(|profile| profile.selection.provider == "mimetic-a0")
        .unwrap();
    let caps = &profile.capabilities;
    let steps = caps
        .step_range()
        .expect("Mimetic A0 declares inference steps");
    let cfg = caps.cfg_range().expect("Mimetic A0 declares CFG scale");
    assert_eq!((steps.min, steps.max, steps.default), (1, 200, 50));
    assert_eq!(cfg.default, 6.0);
    let request = GenerateRequest {
        model_selection: Some(profile.selection.clone()),
        prompt: "house drums".into(),
        bars: Some(2),
        bpm: 100,
        inference_steps: 32,
        cfg_scale: Some(4.5),
        seed: 17,
        ..Default::default()
    };
    assert_eq!(validate_request(&request, caps).unwrap(), 4.8);
    let root = tempfile::tempdir().unwrap();
    let db = Database::open(root.path()).unwrap();
    let id = db.enqueue(&request).unwrap().remove(0);
    let song = db.song(&id).unwrap();
    assert_eq!(song.params["inference_steps"], 32);
    assert_eq!(song.params["cfg_scale"], 4.5);
    let omitted = GenerateRequest {
        inference_steps: 0,
        cfg_scale: None,
        ..request.clone()
    };
    assert!(validate_request(&omitted, caps).is_ok());
    let default_id = db.enqueue(&omitted).unwrap().remove(0);
    let restored = db.song(&default_id).unwrap().params;
    assert_eq!(restored["inference_steps"], 50);
    assert_eq!(restored["cfg_scale"], 6.0);
    for invalid in [
        GenerateRequest {
            inference_steps: 201,
            ..request.clone()
        },
        GenerateRequest {
            cfg_scale: Some(0.5),
            ..request.clone()
        },
        GenerateRequest {
            cfg_scale: Some(15.1),
            ..request.clone()
        },
    ] {
        assert!(validate_request(&invalid, caps).is_err(), "{invalid:?}");
    }
    assert!(validate_request(
        &GenerateRequest {
            cfg_scale: Some(4.5),
            ..Default::default()
        },
        &catalog::GenerationCapabilities::ace_step()
    )
    .is_ok());
}

#[test]
fn native_vocal_limits_apply_to_lyrics_tags_seeds_and_supported_controls() {
    use music_generator::{catalog::GenerationCapabilities, generation_limits::validate_request};
    let caps = GenerationCapabilities {
        min_duration: 5,
        max_duration: 30,
        max_variants: 1,
        prompt: false,
        style_description: false,
        lyrics: true,
        lyrics_required: true,
        instrumental: false,
        instrumental_experimental: false,
        bpm: false,
        advanced: false,
        analysis: false,
        reference_audio: false,
        yue2_options: false,
        flash_options: false,
        flash_service: false,
        sound_effects: false,
        max_seed: Some(u32::MAX),
        output_kind: Default::default(),
        bars: None,
        inference: None,
    };
    let request = GenerateRequest {
        style: "folk, mellow".into(),
        lyrics: "[Chorus]\nThe rain runs down the hill".into(),
        instrumental: false,
        duration: f64::from(caps.min_duration),
        seed: i64::from(u32::MAX),
        ..Default::default()
    };
    validate_request(&request, &caps).unwrap();
    assert!(validate_request(
        &GenerateRequest {
            prompt: "Write a ballad".into(),
            style: String::new(),
            ..request.clone()
        },
        &caps
    )
    .is_ok());
    for invalid in [
        GenerateRequest {
            duration: f64::from(caps.min_duration) - 0.1,
            ..request.clone()
        },
        GenerateRequest {
            duration: f64::from(caps.max_duration) + 0.1,
            ..request.clone()
        },
        GenerateRequest {
            seed: request.seed + 1,
            ..request.clone()
        },
        GenerateRequest {
            seed: -2,
            ..request.clone()
        },
        GenerateRequest {
            style: ", ,".into(),
            ..request.clone()
        },
        GenerateRequest {
            lyrics: "[Instrumental]".into(),
            ..request.clone()
        },
        GenerateRequest {
            lyrics: "lyrics\0after NUL".into(),
            ..request.clone()
        },
        GenerateRequest {
            lyrics: "ä".repeat(4096),
            ..request.clone()
        },
        GenerateRequest {
            instrumental: true,
            ..request.clone()
        },
        GenerateRequest {
            inference_steps: 8,
            ..request.clone()
        },
        GenerateRequest {
            lm_temperature: Some(0.7),
            ..request.clone()
        },
        GenerateRequest {
            bpm: 95,
            ..request.clone()
        },
        GenerateRequest {
            variants: caps.max_variants + 1,
            ..request.clone()
        },
    ] {
        assert!(validate_request(&invalid, &caps).is_err(), "{invalid:?}");
    }
    let random = GenerateRequest {
        seed: -1,
        duration: f64::from(caps.max_duration),
        ..request
    };
    validate_request(&random, &caps).unwrap();
}

#[test]
fn new_queue_snapshots_use_the_iterations_the_pinned_engine_can_execute() {
    let root = tempfile::tempdir().unwrap();
    let db = Database::open(root.path()).unwrap();
    for (requested, effective) in [
        (100, 100),
        (101, 101),
        (120, 120),
        (200, 200),
        (0, 50),
        (1, 1),
    ] {
        let request = GenerateRequest {
            title: "Iteration contract".into(),
            prompt: "quiet piano".into(),
            inference_steps: requested,
            ..Default::default()
        };
        let id = db.enqueue(&request).unwrap().remove(0);
        assert_eq!(db.song(&id).unwrap().params["inference_steps"], effective);
        assert_eq!(request.inference_steps, requested);
        let (_, execution) = db.claim_next().unwrap().unwrap();
        assert_eq!(execution["inference_steps"], effective);
        db.fail(&id, "fixture").unwrap();
    }
}

#[test]
fn new_requests_above_two_hundred_are_rejected_without_creating_songs() {
    let root = tempfile::tempdir().unwrap();
    let db = Database::open(root.path()).unwrap();
    for steps in [201, u32::MAX] {
        assert!(db
            .enqueue(&GenerateRequest {
                prompt: "quiet piano".into(),
                inference_steps: steps,
                ..Default::default()
            })
            .is_err());
    }
    assert!(db.songs(&Default::default()).unwrap().is_empty());
}

#[test]
fn legacy_engine_defaults_follow_the_selected_model_including_hybrid_turbo_models() {
    for synthesis in [
        "acestep-v15-turbo-Q8_0.gguf",
        "acestep-v15-sftturbo50-Q8_0.gguf",
    ] {
        let root = tempfile::tempdir().unwrap();
        let db = Database::open(root.path()).unwrap();
        let mut settings = db.settings().unwrap();
        settings.synthesis_model = synthesis.into();
        settings.lm_model = "acestep-5Hz-lm-0.6B-Q8_0.gguf".into();
        db.save_settings(&settings).unwrap();
        let id = db
            .enqueue(&GenerateRequest {
                prompt: "quiet piano".into(),
                ..Default::default()
            })
            .unwrap()
            .remove(0);
        assert_eq!(db.song(&id).unwrap().params["inference_steps"], 8);
        assert_eq!(effective_steps(None, synthesis), 8);
        assert_eq!(effective_steps(Some(0), synthesis), 8);
    }
    assert_eq!(effective_steps(None, "acestep-v15-sft-Q8_0.gguf"), 50);
    assert_eq!(effective_steps(Some(0), "acestep-v15-xl-sft-Q8_0.gguf"), 50);
    assert_eq!(effective_steps(Some(100), "sft.gguf"), 100);
    assert_eq!(effective_steps(Some(101), "sft.gguf"), 101);
    assert_eq!(effective_steps(Some(200), "sft.gguf"), 200);
    assert_eq!(effective_steps(Some(u64::MAX), "sft.gguf"), 200);
}

#[test]
fn retry_keeps_historical_requests_while_execution_uses_the_supported_limit() {
    let root = tempfile::tempdir().unwrap();
    let db = Database::open(root.path()).unwrap();
    let id = db
        .enqueue(&GenerateRequest {
            prompt: "legacy piano".into(),
            inference_steps: 80,
            ..Default::default()
        })
        .unwrap()
        .remove(0);
    let mut original = db.song(&id).unwrap().params;
    original["inference_steps"] = json!(120);
    let connection = rusqlite::Connection::open(root.path().join("music.db")).unwrap();
    connection
        .execute(
            "UPDATE songs SET params=?1 WHERE id=?2",
            rusqlite::params![original.to_string(), id],
        )
        .unwrap();
    let (_, queued) = db.claim_next().unwrap().unwrap();
    assert_eq!(queued, original);
    db.fail(&id, "historical fixture").unwrap();
    db.retry(&id).unwrap();
    let (_, retried) = db.claim_next().unwrap().unwrap();
    assert_eq!(retried, original);
    assert_eq!(
        effective_steps(retried["inference_steps"].as_u64(), "sft.gguf"),
        120
    );
    assert_eq!(db.song(&id).unwrap().params, original);
}

#[test]
fn historical_metadata_keeps_the_old_cap_without_explicit_new_runtime_evidence() {
    use music_generator::generation_limits::enrich_metadata;
    let params = json!({"inference_steps": 120});
    for (mut metadata, expected) in [
        (json!({"inference_steps":120}), 100),
        (json!({"effective_inference_steps":100}), 100),
        (json!({"effective_inference_steps":120}), 100),
        (
            json!({"inference_steps":200,"inference_steps_limit":200}),
            200,
        ),
        (
            json!({"effective_inference_steps":200,"inference_steps_limit":200}),
            200,
        ),
    ] {
        let original = params.clone();
        enrich_metadata(&params, &mut metadata);
        assert_eq!(metadata["effective_inference_steps"], expected);
        assert_eq!(params, original);
    }
}
