use super::super::tool;
use serde_json::{json, Value};

pub(super) fn selection() -> Value {
    json!({"type":"object","additionalProperties":false,
        "properties":{"provider":{"type":"string"},"synthesis":{"type":"string"},"language":{"type":"string"}},
        "required":["provider","synthesis"]})
}

fn import_properties() -> Value {
    json!({"root":{"type":"string","description":"Absolute path to the legacy installation or its database directory."},
        "songs_source":{"type":["string","null"],"description":"Optional absolute source audio directory."},
        "songs_dir":{"type":"string","description":"Absolute destination audio directory, already accessible to the desktop app."},
        "allow_partial":{"type":"boolean","default":false,"description":"Allow importing rows with missing audio, after inspecting preview_import."}})
}

pub(super) fn tools() -> Vec<Value> {
    let mut tools = vec![
        tool("get_status", "Inspect desktop readiness, engine health, hardware and current queue progress. Initial model setup is completed in the desktop assistant.",json!({}),&[],true,false),
        tool("get_settings", "Read current settings, model selection and persisted generation form preferences.",json!({}),&[],true,false),
        tool("update_settings", "Update supported preferences through the desktop configuration workflow. Changing songs_dir moves the library and requires an idle queue and an already authorized directory on macOS.",json!({
            "expert_mode":{"type":"boolean"},"cpu_iteration_behavior":{"enum":["ask","limit_30","continue"]},
            "lm_device":{"enum":["auto","cpu"]},"export_format":{"enum":crate::audio_export::AudioFormat::ALL},
            "timeout_minutes":{"type":"number","minimum":1,"maximum":600},
            "songs_dir":{"type":"string","description":"Absolute accessible directory; empty string restores the default."}}),&[],false,false),
        tool("get_generation_policy", "Get generation capabilities, runtime availability and defaults for the current or specified model combination.",json!({"selection":selection(),"refresh":{"type":"boolean","default":false}}),&[],true,false),
        tool("list_models", "List model selections. view=installed returns compact verified local profiles with availability and output type plus vision_model readiness for local scene analysis. Pass a selection to generate_music.model_selection for a single job or set_models to change the default. Omit view for the full catalog, downloads and hardware recommendations.",json!({"view":{"enum":["catalog","installed"],"default":"catalog"}}),&[],true,false),
        tool("select_models", "Activate a verified locally installed model combination. Does not download. Respects Expert Mode and hardware limits.",json!({"selection":selection()}),&["selection"],false,false),
        tool("install_models", "Download and verify a catalog model combination, then activate it. May download many gigabytes. Returns operation_id; poll get_operation and cancel with cancel_operation. Preserves old selection on failure.",json!({"selection":selection()}),&["selection"],false,false),
        tool("download_title_model", "Download/verify the shared local automatic-title model (about 640 MB) without changing the music model. Returns operation_id.",json!({}),&[],false,false),
        tool("get_operation", "Poll a long-running MCP operation for progress, result or error. The latest 100 results are kept until app restart. Song generation uses get_song and get_queue instead.",json!({"operation_id":{"type":"string","minLength":1}}),&["operation_id"],true,false),
        tool("list_operations", "Recover operation IDs after reconnecting and inspect up to 100 active/recent MCP operations, newest first. Results are lost on app restart; song jobs remain durable.",json!({}),&[],true,false),
        tool("cancel_operation", "Request cancellation of this exact MCP operation; never cancels a different GUI operation or generation. Poll until terminal. Already completed results remain intact.",json!({"operation_id":{"type":"string","minLength":1}}),&["operation_id"],false,false),
        tool("suggest_music_from_images", "Suggest two instrumental scores for one scene, without queuing a song. Check list_models(view=installed).vision_model.enabled and runtime_available before collecting images. Requires explicit installation and opt-in in the desktop app. Supply ordered base64 JPEG frames without a data URL prefix, 16–512 px per edge, at most 96 KiB each. Returns operation_id.",json!({
            "duration":{"type":"number","exclusiveMinimum":0,"maximum":crate::generation_limits::MAX_EXTENDED_DURATION,"description":"Scene length in seconds"},
            "frames":{"type":"array","minItems":1,"maxItems":crate::vision::MAX_FRAMES,"items":{"type":"string","minLength":4,"maxLength":crate::vision::MAX_FRAME_CHARS}}
        }),&["frames","duration"],true,false),
        tool("analyze_audio", "Analyze a local WAV, MP3, FLAC, M4A (AAC-LC or ALAC), Ogg Vorbis or AIFF (PCM) file up to 60 MiB for musical description, BPM and other generation parameters. The absolute path must be accessible to the desktop sandbox. Returns operation_id.",json!({"path":{"type":"string"},"selection":selection()}),&["path"],false,false),
        tool("export_file", "Export audio, MIDI, lyrics or a folder/all-library ZIP to an absolute accessible path outside app data, models and the source song library. Requires no active operation; queued songs run afterwards. Use .mid for MIDI. Audio and ZIP exports use format for this call (for example mp3 at 192 kbit/s, mp3_128 or mp3_320), otherwise the studio export preference, where a saved wav keeps the generated file and its extension; the audio destination extension must match. get_context sections=[settings] lists export_formats available on this computer. Existing files are refused unless overwrite=true. Returns operation_id.",json!({
            "kind":{"enum":["audio","midi","lyrics","zip"]},"id":{"type":"string"},
            "format":{"enum":crate::audio_export::AudioFormat::ALL,"description":"Audio encoding for kind=audio or zip only. original keeps the generated file. Omit to use the saved studio preference without changing it."},
            "folder":{"type":"string","description":"For ZIP: omit for all songs, use none for unfiled songs, otherwise a folder ID."},
            "destination":{"type":"string"},"overwrite":{"type":"boolean","default":false,"description":"Replace an existing destination. Omit it when the client supports elicitation so the user decides."}}),&["kind","destination"],false,true),
        tool("preview_import", "Inspect an existing library before importing: counts, missing audio, destination issues and disk space. Imports require an empty current library.",import_properties(),&["root","songs_dir"],true,false),
        tool("preview_library_move", "Check destination conflicts, file counts and required disk space before changing songs_dir with update_settings.",json!({"songs_dir":{"type":"string"}}),&["songs_dir"],true,false),
        tool("import_library", "Import a previously previewed library into an empty current library, preserving source files. Both locations must already be accessible to the desktop app. Returns operation_id with progress and counts.",import_properties(),&["root","songs_dir"],false,false),
    ];
    for tool in &mut tools {
        if matches!(
            tool["name"].as_str(),
            Some("install_models" | "download_title_model")
        ) {
            tool["annotations"]["openWorldHint"] = true.into();
        }
    }
    tools
}
