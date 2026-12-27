//! What a user can paste into a GitHub issue. The app shows it and never sends it.
//! Song texts and paths have no place in it.
pub(crate) mod archive;
pub(crate) mod logs;
mod redaction;

use crate::{db::Database, error::Result, state::AppState, types::Settings};
pub(crate) use redaction::Redactor;
use serde_json::{json, Value};
use std::{fmt::Write, path::Path, sync::Arc};

pub(crate) const PROJECT: &str =
    "https://github.com/rabbitfiremediacreation/music-generator-desktop";
pub(crate) const ISSUES: &str =
    "https://github.com/rabbitfiremediacreation/music-generator-desktop/issues";
pub(crate) const NEW_ISSUE: &str =
    "https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/new";

const FAILURES: u32 = 5;
const FAILURE_CHARACTERS: usize = 600;

/// The technical part of a report as Markdown. The user reads and copies it in the settings.
#[tauri::command]
pub(crate) async fn problem_report(state: tauri::State<'_, Arc<AppState>>) -> Result<String> {
    collect(state.inner().clone()).await
}

/// Describe app, computer, settings and recent errors. Looking at the graphics card can take a while.
pub(crate) async fn collect(state: Arc<AppState>) -> Result<String> {
    tokio::task::spawn_blocking(move || markdown(&state))
        .await
        .map_err(|error| crate::error::message(error.to_string()))
}

/// A part that cannot be read says so, because a damaged app needs the report most.
fn markdown(state: &AppState) -> String {
    let settings = state.db.settings();
    let redactor = redactor(state);
    let mut text = system(state);
    let settings = settings.map(|settings| public(settings, &state.db.root));
    section(&mut text, "Settings", "json", pretty(settings), &redactor);
    let engines = crate::engine_packages::installed_versions(&state.resources, &state.db.root);
    let engines = pretty(engines);
    section(&mut text, "Installed engines", "json", engines, &redactor);
    let failures = failures(&state.db).unwrap_or_else(unreadable);
    section(&mut text, "Recent errors", "text", failures, &redactor);
    text
}

/// Hides the folders and access keys of this app.
pub(crate) fn redactor(state: &AppState) -> Redactor {
    let root = &state.db.root;
    Redactor::new(root, state.db.settings().ok().as_ref()).with_keys(
        [
            crate::hugging_face_token::load(root).ok().flatten(),
            crate::mcp::settings::saved_token(root),
            crate::phone_access::token(state).ok(),
        ]
        .into_iter()
        .flatten(),
    )
}

fn system(state: &AppState) -> String {
    let hardware = crate::hardware::inspect();
    let gib = |bytes: u64| format!("{:.1} GiB", bytes as f64 / (1u64 << 30) as f64);
    let mut lines = vec![
        (
            "App",
            format!(
                "{} (build {})",
                crate::updates::installed_version(),
                env!("MUSIC_GENERATOR_BUILD_REVISION")
            ),
        ),
        (
            "System",
            format!(
                "{} {} {}",
                std::env::consts::OS,
                sysinfo::System::os_version().unwrap_or_default(),
                std::env::consts::ARCH
            ),
        ),
        ("Memory", gib(hardware.ram_bytes)),
        ("Graphics", crate::hardware::graphics_cards()),
    ];
    if let Some(bytes) = hardware.vram_bytes {
        lines.push(("Graphics memory", gib(bytes)));
    }
    let driver = hardware
        .nvidia
        .as_ref()
        .and_then(|gpu| gpu.driver_version.clone());
    if let Some(driver) = driver {
        lines.push(("NVIDIA driver", driver));
    }
    let backend = state.backend_status();
    for (name, component) in [
        ("Music engine", backend.synthesis),
        ("Language model", backend.language_model),
    ] {
        let mut value = format!("{} ({})", code(&component.backend), code(&component.state));
        if let Some(reason) = &component.reason {
            let _ = write!(value, ", {}", code(reason));
        }
        lines.push((name, value));
    }
    lines
        .into_iter()
        .map(|(name, value)| format!("- **{name}:** {}\n", value.trim()))
        .collect()
}

/// The name of a value as the app writes it in JSON, such as `not_started`.
fn code(value: &impl serde::Serialize) -> String {
    match serde_json::to_value(value) {
        Ok(Value::String(name)) => name,
        _ => "unknown".into(),
    }
}

/// Every setting has to be named here, so that a new one is only published on purpose.
fn public(settings: Settings, root: &Path) -> Value {
    let Settings {
        models_dir,
        songs_dir,
        media_dir,
        lm_model,
        model_provider,
        synthesis_model,
        model_profiles: _,
        dit,
        lm_device,
        export_format,
        update_stream,
        expert_mode,
        generate_cover_art,
        labs_new_lyrics,
        labs_voices,
        labs_older_gpus,
        labs_flash_vulkan,
        labs_acemusic_cpp,
        labs_training,
        labs_vst3,
        labs_debug_tools,
        labs_sound_effects,
        labs_rerecord,
        labs_chord_sheet,
        labs_lead_sheet,
        vision_enabled,
        cpu_iteration_behavior,
        stem_engine,
        flash_dit_precision,
        flash_low_vram,
        poll_interval: _,
        timeout_minutes,
        mode,
        vae_chunk,
        tested_fingerprint: _,
        setup_complete,
    } = settings;
    let folder = |chosen: String, name| {
        if Path::new(&chosen) == root.join(name) {
            "default"
        } else {
            "custom"
        }
    };
    json!({
        "model_provider": model_provider, "synthesis_model": synthesis_model, "lm_model": lm_model,
        "dit": dit, "lm_device": lm_device, "mode": mode, "vae_chunk": vae_chunk,
        "cpu_iteration_behavior": cpu_iteration_behavior, "timeout_minutes": timeout_minutes,
        "stem_engine": stem_engine, "flash_dit_precision": flash_dit_precision,
        "flash_low_vram": flash_low_vram, "export_format": export_format,
        "generate_cover_art": generate_cover_art, "vision_enabled": vision_enabled,
        "expert_mode": expert_mode, "update_stream": update_stream, "setup_complete": setup_complete,
        "models_folder": folder(models_dir, "models"), "songs_folder": folder(songs_dir, "songs"),
        "media_folder": folder(media_dir, ""),
        "labs": {
            "new_lyrics": labs_new_lyrics, "voices": labs_voices, "older_gpus": labs_older_gpus,
            "flash_vulkan": labs_flash_vulkan, "acemusic_cpp": labs_acemusic_cpp,
            "training": labs_training, "vst3": labs_vst3, "debug_tools": labs_debug_tools,
            "sound_effects": labs_sound_effects, "rerecord": labs_rerecord,
            "chord_sheet": labs_chord_sheet, "lead_sheet": labs_lead_sheet,
        },
    })
}

/// The latest failed jobs of every kind with their model, without title, lyrics or prompt.
fn failures(db: &Database) -> Result<String> {
    let con = db.lock();
    let mut statement = con.prepare(
        "SELECT kind, time, model, error FROM (
            SELECT 'song' AS kind, COALESCE(finished_at, created_at) AS time,
                json_extract(params, '$.model_selection.provider') || ' ' || json_extract(params, '$.model_selection.synthesis') AS model,
                message AS error FROM songs WHERE status='error'
            UNION ALL SELECT 'quality level', COALESCE(finished_at, created_at), NULL, error FROM song_renditions WHERE status='error'
            UNION ALL SELECT 'master', COALESCE(finished_at, created_at), NULL, error FROM song_masters WHERE status='error'
            UNION ALL SELECT 'stem separation', COALESCE(finished_at, created_at), NULL, error FROM stem_jobs WHERE status='error'
            UNION ALL SELECT 'stem export', COALESCE(finished_at, created_at), NULL, error FROM stem_exports WHERE status='error'
            UNION ALL SELECT 'training', COALESCE(finished_at, created_at), trainer, error FROM training_jobs WHERE status='failed'
        ) ORDER BY time DESC LIMIT ?1",
    )?;
    let lines = statement
        .query_map([FAILURES], |row| {
            let (kind, time): (String, String) = (row.get(0)?, row.get(1)?);
            let model: Option<String> = row.get(2)?;
            let error: Option<String> = row.get(3)?;
            let model = model.map(|name| format!(", {name}")).unwrap_or_default();
            let error = error.unwrap_or_else(|| "no message".into());
            Ok(format!("{time} {kind}{model}: {}", shortened(&error)))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(if lines.is_empty() {
        "none".into()
    } else {
        lines.join("\n")
    })
}

fn shortened(error: &str) -> String {
    match error.char_indices().nth(FAILURE_CHARACTERS) {
        Some((end, _)) => format!("{}…", &error[..end]),
        None => error.into(),
    }
}

fn pretty(value: Result<Value>) -> String {
    value
        .and_then(|value| Ok(serde_json::to_string_pretty(&value)?))
        .unwrap_or_else(unreadable)
}

fn unreadable(error: crate::error::Error) -> String {
    format!("could not be read: {error}")
}

/// Add a collapsed block. Its content cannot end the block early or mention people on GitHub.
fn section(text: &mut String, title: &str, language: &str, content: String, redactor: &Redactor) {
    let content = redactor.apply(&content).replace("```", "'''");
    let _ = write!(
        text,
        "\n<details><summary>{title}</summary>\n\n```{language}\n{content}\n```\n\n</details>\n"
    );
}

#[cfg(test)]
mod tests;
