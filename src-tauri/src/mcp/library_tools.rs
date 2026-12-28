use serde_json::{json, Value};

fn text(maximum: u32) -> Value {
    json!({"type": "string", "maxLength": maximum})
}

pub(in crate::mcp) fn id() -> Value {
    json!({"type": "string", "minLength": 1, "maxLength": 200})
}

pub(in crate::mcp) fn confirm() -> Value {
    json!({"type": "boolean", "const": true, "description": "The user's explicit agreement. Without it, elicitation-capable clients ask the user and others receive an error."})
}

fn cpu_choice() -> Value {
    json!({"type": "string", "enum": ["limit_30", "continue"], "description": "One-call choice for more than 30 CPU/unknown-backend iterations when the saved behavior is Ask. Omit it when the client supports elicitation so the user decides. Saved limit_30/continue preferences take precedence."})
}

fn yue2_options() -> Value {
    let sampling = json!({"type": "object", "additionalProperties": false, "properties": {
        "temperature": {"type": "number", "minimum": 0, "maximum": 5},
        "top_p": {"type": "number", "exclusiveMinimum": 0, "maximum": 1},
        "top_k": {"type": "integer", "minimum": 1, "maximum": i32::MAX},
        "repetition_penalty": {"type": "number", "exclusiveMinimum": 0},
        "penalty_window": {"type": "integer", "minimum": 1, "maximum": 100},
        "min_tokens": {"type": "integer", "minimum": 0, "maximum": 32768},
        "max_tokens": {"type": "integer", "minimum": 1, "maximum": 32768}
    }});
    json!({"type": ["object", "null"], "additionalProperties": false,
        "description": "YuE2 score planning, token sampling and audio synthesis settings. Omit a field to use the model default. Use null to clear inherited options.",
        "properties": {
            "lm_seed": {"type": "integer", "minimum": -1, "maximum": u32::MAX, "description": "Omit to use the audio seed, -1 for an independent random seed, or fix a planning seed across versions."},
            "steps": {"type": "integer", "minimum": 1, "maximum": crate::generation_limits::MAX_INFERENCE_STEPS},
            "cot": {"enum": ["full", "melody", "off"], "description": "Instrumental mode and custom ABC require full or melody."},
            "cfg_scale": {"anyOf": [{"const": -1}, {"type": "number", "minimum": 0, "maximum": 10}]},
            "peak_clip": {"type": "integer", "minimum": 0, "maximum": 999},
            "abc": text(16384),
            "source_song_id": {"type": "string", "maxLength": 200, "description": "The song whose score abc holds. The new song then names the model behind that score."},
            "abc_sampling": sampling,
            "semantic_sampling": sampling,
        }
    })
}

/// The app's own option types describe themselves, so schema and checks share their limits.
pub(in crate::mcp) fn described<T: schemars::JsonSchema>() -> Value {
    schemars::generate::SchemaSettings::draft2020_12()
        .with(|settings| {
            settings.inline_subschemas = true;
            settings.meta_schema = None;
        })
        .into_generator()
        .into_root_schema_for::<T>()
        .into()
}

fn generation() -> Value {
    json!({
        "prompt": text(20000), "style": text(4000), "caption": text(24000),
        "lyrics": text(100000), "title": text(500),
        "reference_audio": {"type": ["string", "null"], "pattern": "^[0-9a-f]{64}$", "description": "Reference ID from a MuLaCover job. Choose the recording in the desktop app. Set null to clear an inherited reference."},
        "instrumental": {"type": "boolean", "description": "Applies to profiles that expose the instrumental control."},
        "keep_caption": {"type": "boolean", "default": true},
        "duration": {"type": "number", "minimum": 0.8, "maximum": crate::generation_limits::MAX_EXTENDED_DURATION, "description": "Requested audio seconds. Metered profiles derive duration from BPM and bars."},
        "ignore_recommended_duration": {"type": "boolean", "description": "Allow a supported song profile to render up to 900 seconds in sections above its recommended duration."},
        "bpm": {"type": "integer", "minimum": 0, "maximum": 300, "description": "Metered profiles require a positive tempo. For ACE-Step, 0 selects automatic tempo."},
        "bars": {"type": "integer", "enum": [1, 2, 4], "description": "Required by metered short-clip profiles. BPM and 4/4 bars determine the duration."},
        "keyscale": text(100), "timesignature": text(100), "vocal_language": text(100),
        "seed": {"type": "integer", "minimum": -1, "maximum": 9007199254740991_i64, "default": -1},
        "variants": {"type": "integer", "minimum": 1, "maximum": crate::generation_limits::RANDOM_SEED_VARIANT_LIMIT, "description": "With random seeds, all profiles can queue up to ten variants. With a fixed seed, use the selected profile's limit from get_generation_policy. ACE-Step uses the saved studio preference when omitted."},
        "inference_steps": {"type": "integer", "minimum": 1, "maximum": 200, "description": "Omitted values use the saved studio preference or the selected profile's default from get_generation_policy."},
        "cfg_scale": {"type": "number", "description": "Classifier-free guidance for profiles that declare capabilities.inference.cfg_scale. Omit to use that profile's default. Limits come from get_generation_policy."},
        "lm_temperature": {"type": "number", "minimum": 0, "maximum": 3, "description": "Omitted values use the saved studio preference, initially 0.85."},
        "yue2": yue2_options(),
        "flash": described::<Option<crate::flash::FlashOptions>>(),
        "group_id": id(), "folder_id": {"type": ["string", "null"], "maxLength": 200},
        "model_selection": {
            "type": "object", "additionalProperties": false,
            "properties": {"provider": id(), "language": {"type": "string", "maxLength": 200, "description": "Required for ACE-Step. Omit for profiles without a language model."}, "synthesis": id()},
            "required": ["provider", "synthesis"]
        }
    })
}

pub(super) fn tools() -> Vec<Value> {
    let mut generate = generation();
    generate["cpu_iteration_decision"] = cpu_choice();
    vec![
        super::super::tool("generate_music", "Queue music generation and return song IDs. Check get_generation_policy for the selected model's supported inputs and limits. ACE-Step and AudioCraft take a prompt, style or caption. HeartMuLa takes comma-separated style tags and lyrics. Stable Audio 3 takes a prompt and instrumental duration. Magenta RealTime 2 takes a text prompt or style and uses duration as the recording time. ACE Music v1 Flash takes a description and lyrics or instrumental=true, with tempo, key, meter and vocal language in flash. Mimetic A0 takes a prompt, BPM, 1, 2 or 4 bars and optional inference_steps and cfg_scale. Setup and verified models are required. Poll get_song, get_queue or wait_song for results.", generate, &[], false, false),
        super::super::tool("create_variants", "Queue new variants from a song's stored generation settings with random seeds, preserving its group, current title and folder. Overrides replace individual parameters. Existing audio remains unchanged.", json!({"id": id(), "variants": {"type": "integer", "minimum": 1, "maximum": 10, "default": 1}, "overrides": {"type": "object", "properties": generation(), "additionalProperties": false}, "cpu_iteration_decision": cpu_choice()}), &["id"], false, false),
        super::super::tool("retry_song", "Retry a failed or cancelled song, honoring current model admission and saved CPU behavior. Reducing high CPU iterations creates a new song and preserves the original request.", json!({"id": id(), "cpu_iteration_decision": cpu_choice()}), &["id"], false, false),
        super::super::tool("cancel_song", "Cancel queued or running generation. Safe to repeat; a completed song and its audio are never deleted.", json!({"id": id()}), &["id"], false, false),
        super::super::tool("delete_song", "Move a finished, failed or cancelled song to the trash of the desktop app. Its files stay until the user deletes it permanently there, and only the user can restore it. Cancel queued/running work first. Omit confirm when the client supports elicitation so the user confirms; otherwise set confirm=true only after the user agreed.", json!({"id": id(), "confirm": confirm()}), &["id"], false, true),
        super::super::tool("update_song", "Update a song's title, favorite flag or folder. Use folder_id=null to remove it from its folder.", json!({"id": id(), "title": text(500), "favorite": {"type": "boolean"}, "folder_id": {"type": ["string", "null"], "maxLength": 200}}), &["id"], false, false),
        super::super::tool("list_songs", "Search and page the full song library, newest first. Returns total and next_offset. folder=none selects unfiled songs.", json!({"q": text(1000), "favorites": {"type": "boolean", "default": false}, "group": id(), "folder": id(), "status": {"type": "string", "enum": ["queued", "running", "done", "error", "cancelled"]}, "limit": {"type": "integer", "minimum": 1, "maximum": 100, "default": 25}, "offset": {"type": "integer", "minimum": 0, "maximum": 1000000000, "default": 0}}), &[], true, false),
        super::super::tool("get_song", "Read a song's status, stored generation parameters, lyrics, result metadata and local audio path. Audio is ready only when status=done and audio_missing=false.", json!({"id": id()}), &["id"], true, false),
        super::super::tool("list_folders", "List library folders and their song counts.", json!({}), &[], true, false),
        super::super::tool("save_folder", "Create a library folder, or rename an existing folder when id is supplied.", json!({"id": id(), "name": {"type": "string", "minLength": 1, "maxLength": 60}}), &["name"], false, false),
        super::super::tool("delete_folder", "Remove a folder and move its songs to the unfiled library without deleting audio. Omit confirm when the client supports elicitation so the user confirms; otherwise set confirm=true only after the user agreed.", json!({"id": id(), "confirm": confirm()}), &["id"], false, true),
        super::super::tool("get_queue", "Read ordered queued/running jobs, active generation progress, readiness and library totals.", json!({}), &[], true, false),
        super::super::tool("wait_song", "Wait up to 30 seconds for a song to reach done, error or cancelled. Timeout leaves generation running; call again when timed_out=true.", json!({"id": id(), "timeout_seconds": {"type": "integer", "minimum": 0, "maximum": 30, "default": 10}}), &["id"], true, false),
    ]
}
