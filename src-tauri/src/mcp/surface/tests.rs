mod mastering;

use super::*;
use std::collections::BTreeMap;

fn definitions() -> BTreeMap<String, Value> {
    tools()
        .into_iter()
        .map(|tool| (tool["name"].as_str().unwrap().to_string(), tool))
        .collect()
}

#[test]
fn public_vocabulary_has_unique_tools_and_no_superseded_aliases() {
    let all = definitions();
    assert_eq!(tools().len(), all.len());
    assert_eq!(all.len(), 33 + crate::mcp::operations::stems::NAMES.len());
    for name in crate::mcp::operations::stems::NAMES {
        assert!(all.contains_key(*name), "{name}");
    }
    for removed in [
        "get_status",
        "get_settings",
        "get_generation_policy",
        "get_queue",
        "list_folders",
        "create_variants",
        "wait_song",
        "get_operation",
        "list_operations",
        "select_models",
        "install_models",
        "cancel_song",
        "cancel_operation",
    ] {
        assert!(!all.contains_key(removed), "{removed}");
    }
    for tool in all.values() {
        jsonschema::validator_for(&tool["inputSchema"]).unwrap();
        assert_eq!(tool["inputSchema"]["additionalProperties"], false);
    }
}

#[test]
fn variant_mapping_inherits_omitted_values_and_keeps_cpu_choice_outside_overrides() {
    let (name, args) = generation_request(
        json!({"source_song_id":"song","style":"jazz","cpu_iteration_decision":"continue"}),
    )
    .unwrap();
    assert_eq!(name, "create_variants");
    assert_eq!(
        args,
        json!({"id":"song","variants":1,"overrides":{"style":"jazz"},"cpu_iteration_decision":"continue"})
    );
    let (name, args) = generation_request(json!({"prompt":"piano"})).unwrap();
    assert_eq!(name, "generate_music");
    assert_eq!(args, json!({"prompt":"piano"}));
    for name in ["instrumental", "keep_caption", "seed"] {
        assert!(
            definitions()["generate_music"]["inputSchema"]["properties"][name]
                .get("default")
                .is_none()
        );
    }
}

#[test]
fn generation_schema_accepts_only_staged_reference_ids() {
    let schema =
        jsonschema::validator_for(&definitions()["generate_music"]["inputSchema"]).unwrap();
    assert!(schema.is_valid(&json!({"reference_audio": "a".repeat(64)})));
    assert!(schema.is_valid(&json!({"source_song_id":"song","reference_audio":null})));
    assert!(!schema.is_valid(&json!({"reference_audio":"/tmp/reference.wav"})));
}

#[test]
fn flash_options_describe_themselves_without_references() {
    let schema = &definitions()["generate_music"]["inputSchema"];
    let flash = &schema["properties"]["flash"];
    assert_eq!(flash["additionalProperties"], false);
    assert!(flash["description"]
        .as_str()
        .unwrap()
        .contains("https://acemusic.ai"));
    assert!(!flash.to_string().contains("$ref"));
    let schema = jsonschema::validator_for(schema).unwrap();
    for valid in [
        json!(null),
        json!({}),
        json!({"bpm": 300, "language": "de", "redo": 32, "score_semitones": -12}),
        json!({"sampler": "ab3", "sampling": {"music": {"temperature": 0.05, "top_k": 1000}}}),
        json!({"retake": {"song_id": "song", "seconds": 12.5, "extend": true}}),
    ] {
        assert!(schema.is_valid(&json!({"flash": valid})), "{valid}");
    }
    for invalid in [
        json!({"bpm": 301}),
        json!({"language": "German"}),
        json!({"redo": 24}),
        json!({"plan_caption": "a".repeat(2049)}),
        json!({"score_octaves": 3}),
        json!({"sampling": {"music": {"temperature": 2.1}}}),
        json!({"retake": {"song_id": "song"}}),
        json!({"tempo": 90}),
    ] {
        assert!(!schema.is_valid(&json!({"flash": invalid})), "{invalid}");
    }
}

#[test]
fn version_tools_take_their_values_from_the_types_of_the_app() {
    let tools = definitions();
    let valid = |name: &str, args: Value| {
        jsonschema::validator_for(&tools[name]["inputSchema"])
            .unwrap()
            .is_valid(&args)
    };
    let defaults = json!(crate::mastering::Options::default());
    let options = &tools["master_song"]["inputSchema"]["properties"];
    for name in [
        "preset",
        "style_amount",
        "low_end",
        "spectral",
        "maximizer",
        "loudness",
        "tiktok",
        "mix",
    ] {
        assert_eq!(options[name]["default"], defaults[name], "{name}");
    }
    assert_eq!(options["style"]["default"], Value::Null);
    assert!(!options.to_string().contains("$ref"));
    assert!(valid("master_song", json!({"id": "s", "tracks": false})));
    assert!(valid(
        "master_song",
        json!({"id": "s", "tracks": true, "preset": "warm", "spectral": "strong",
            "maximizer": "bands", "loudness": "apple", "mix": {"vocals": -3, "drums": 1.5}})
    ));
    for style in [
        "neutral",
        "pop",
        "electronic",
        "rock",
        "hip_hop",
        "acoustic",
    ] {
        assert!(valid(
            "master_song",
            json!({"id": "s", "tracks": false, "style": style})
        ));
    }
    assert!(valid(
        "master_song",
        json!({"id": "s", "tracks": false, "style": null})
    ));
    for level in ["off", "full_stereo", "mono_highs", "mono"] {
        assert!(valid(
            "master_song",
            json!({"id": "s", "tracks": false, "tiktok": level})
        ));
    }
    for amount in [0, 50, 100] {
        assert!(valid(
            "master_song",
            json!({"id": "s", "tracks": false, "style": "rock", "style_amount": amount})
        ));
    }
    for invalid in [
        json!({"id": "s"}),
        json!({"tracks": true}),
        json!({"id": "s", "tracks": true, "preset": "loud"}),
        json!({"id": "s", "tracks": true, "mix": {"vocals": 3.1}}),
        json!({"id": "s", "tracks": true, "mix": {"guitar": 1}}),
        json!({"id": "s", "tracks": true, "maximiser": "clip"}),
        json!({"id": "s", "tracks": true, "loudness": "quiet"}),
        json!({"id": "s", "tracks": true, "tiktok": true}),
        json!({"id": "s", "tracks": true, "style": "jazz"}),
        json!({"id": "s", "tracks": true, "curve": "mine"}),
        json!({"id": "s", "tracks": true, "style_amount": 101}),
        json!({"id": "s", "tracks": true, "style_amount": -1}),
        json!({"id": "s", "tracks": true, "style_amount": 0.5}),
        json!({"id": "s", "tracks": true, "low_end": 101}),
        json!({"id": "s", "tracks": true, "low_end": -1}),
        json!({"id": "s", "tracks": true, "low_end": 0.5}),
        json!({"id": "s", "tracks": true, "exciter": 101}),
        json!({"id": "s", "tracks": true, "transients": {"attack": 4.5}}),
        json!({"id": "s", "tracks": true, "fade_out": 15.5}),
        json!({"id": "s", "tracks": true, "fade_out": -1}),
        json!({"id": "s", "tracks": true, "transients": {"release": 1}}),
    ] {
        assert!(!valid("master_song", invalid.clone()), "{invalid}");
    }
    for steps in [16, 24, 31, 32, 47, 48, 63, 64, 100] {
        assert!(valid("rerender_song", json!({"id": "s", "steps": steps})));
    }
    assert!(!valid("rerender_song", json!({"id": "s", "steps": 50})));
    assert!(valid("select_song_version", json!({"id": "s", "steps": 8})));
    assert!(valid(
        "select_song_version",
        json!({"id": "s", "master": false})
    ));
    for invalid in [
        json!({"id": "s"}),
        json!({"id": "s", "steps": 16, "master": true}),
    ] {
        assert!(!valid("select_song_version", invalid));
    }
    assert!(!valid(
        "remove_master",
        json!({"id": "s", "master_id": "m", "confirm": false})
    ));
    assert!(!valid("remove_master", json!({"id": "s"})));
    for name in ["master_song", "remove_master"] {
        assert_eq!(tools[name]["annotations"]["destructiveHint"], true);
    }
}

#[test]
fn public_generation_accepts_metered_clip_inputs_without_duration() {
    let tools = definitions();
    let schema = jsonschema::validator_for(&tools["generate_music"]["inputSchema"]).unwrap();
    let clip = json!({"prompt":"house drums","bpm":124,"bars":2,"seed":42});
    assert!(schema.is_valid(&clip));
    assert!(schema.is_valid(&json!({"prompt":"drums","bpm":300,"bars":1,"duration":0.8})));
    assert!(!schema.is_valid(&json!({"prompt":"house drums","bpm":124,"bars":3})));
    assert_eq!(
        generation_request(clip.clone()).unwrap(),
        ("generate_music", clip)
    );
    let (_, variant) =
        generation_request(json!({"source_song_id":"clip","bpm":125,"bars":1})).unwrap();
    assert_eq!(variant["overrides"], json!({"bpm":125,"bars":1}));
}

#[test]
fn direct_song_poll_is_not_a_timeout_and_waited_shape_is_the_same() {
    let result = json!({"song":{"id":"song","status":"running","lyrics":"words"},"completed":false,"timed_out":true,"progress":{"phase":"synthesis"}});
    let immediate = flatten_song(result.clone(), 0).unwrap();
    let waited = flatten_song(result, 10).unwrap();
    assert_eq!(immediate["status"], "running");
    assert_eq!(immediate["timed_out"], false);
    assert_eq!(waited["timed_out"], true);
    assert!(immediate.get("song").is_none());
    assert_eq!(
        immediate.as_object().unwrap().keys().collect::<Vec<_>>(),
        waited.as_object().unwrap().keys().collect::<Vec<_>>()
    );
}

#[test]
fn schemas_express_selective_context_and_broad_model_cancellation_effects() {
    let tools = definitions();
    let schema = jsonschema::validator_for(&tools["get_context"]["inputSchema"]).unwrap();
    assert!(schema.is_valid(&json!({"sections":["queue"]})));
    for invalid in [
        json!({"sections":[]}),
        json!({"sections":["queue","queue"]}),
        json!({"sections":["generation_policy"]}),
    ] {
        assert!(!schema.is_valid(&invalid));
    }
    assert_eq!(
        tools["set_models"]["inputSchema"]["properties"]["download_missing"]["default"],
        false
    );
    assert_eq!(tools["set_models"]["annotations"]["openWorldHint"], true);
    assert_eq!(tools["cancel_job"]["annotations"]["destructiveHint"], true);
    assert_eq!(tools["cancel_job"]["annotations"]["idempotentHint"], true);
    for name in [
        "update_song",
        "save_folder",
        "update_settings",
        "rename_master_curve",
    ] {
        assert_eq!(tools[name]["annotations"]["destructiveHint"], true);
    }
}

#[test]
fn cancellation_targets_remain_distinct_and_async_results_name_public_polling() {
    assert_eq!(
        cancellation_request(json!({"target":"song","id":"s"})).unwrap(),
        ("cancel_song", json!({"id":"s"}))
    );
    assert_eq!(
        cancellation_request(json!({"target":"operation","id":"o"})).unwrap(),
        ("cancel_operation", json!({"operation_id":"o"}))
    );
    for (target, tool) in [
        ("rendition", "cancel_rendition"),
        ("master", "cancel_master"),
    ] {
        assert_eq!(
            cancellation_request(json!({"target":target,"id":"v"})).unwrap(),
            (tool, json!({"id":"v"}))
        );
    }
    assert!(cancellation_request(json!({"target":"all","id":"x"})).is_err());
    assert_eq!(
        public_operation_result(json!({"operation_id":"o","poll_tool":"get_operation"}))
            ["poll_tool"],
        "get_operations"
    );
}

#[test]
fn separation_and_mixer_schemas_describe_inputs_and_reject_typos() {
    let tools = definitions();
    let separate = jsonschema::validator_for(&tools["separate_song"]["inputSchema"]).unwrap();
    assert!(separate.is_valid(&json!({"song_id":"song","model_id":"htdemucs"})));
    assert!(
        separate.is_valid(&json!({"path":"/music/beat.wav","model_id":"htdemucs",
        "preview":true,"quality":"fast","outputs":["drums"],"start":2,"end":8,"overlap":0.1}))
    );
    assert!(!separate
        .is_valid(&json!({"path":"/music/beat.wav","song_id":"song","model_id":"htdemucs"})));
    assert!(!separate.is_valid(&json!({"song_id":"song","model_id":"htdemucs","overlap":1})));

    let save = jsonschema::validator_for(&tools["save_stem_mix"]["inputSchema"]).unwrap();
    let track = json!({"role":"vocals","name":"Voice","gain_db":12,"pan":0,
        "mute":false,"solo":true,"fade_in":0,"fade_out":0});
    let mut args = json!({"id":"project","name":"Main","mix":{
        "tracks":[track],"master_db":0,"first":0,"end":100,"looping":false}});
    assert!(save.is_valid(&args), "legacy mixes are supported");
    args["mix"]["tracks"][0]["fx"] = json!({"comp":42,"width":175,"filter":-58});
    assert!(save.is_valid(&args));
    args["mix"]["tracks"][0]["fx"]["low_db"] = json!(13);
    assert!(!save.is_valid(&args));
    args["mix"]["tracks"][0]["fx"] = json!({"widht":25});
    assert!(!save.is_valid(&args));
}

#[test]
fn export_accepts_a_saved_mix_or_an_inline_snapshot() {
    let tools = definitions();
    let export = jsonschema::validator_for(&tools["export_stems"]["inputSchema"]).unwrap();
    let mut args = json!({"request":{"project_id":"project","kind":"mix","version_id":"mix-id",
        "format":"wav","wav_format":"pcm24"}});
    assert!(export.is_valid(&args));
    args["request"]["channels"] = json!(3);
    assert!(!export.is_valid(&args));
    args["request"]["channels"] = json!(1);
    args["request"]["mix"] = json!({});
    assert!(!export.is_valid(&args));
}

#[test]
fn every_public_tool_has_a_distinct_title() {
    let titles: std::collections::HashSet<_> = tools()
        .iter()
        .map(|tool| tool["title"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(titles.len(), tools().len());
}
