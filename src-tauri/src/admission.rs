//! New-work admission is separate from execution so accepted jobs survive preference changes.
use crate::{
    catalog::{self, Selection},
    error::{message, Result},
    state::AppState,
    synthesis_policy::{self, Backend, Policy},
    types::{GenerateRequest, Settings, Song},
    verification::ModelVerifier,
};
use serde_json::Value;
use std::path::Path;

mod analysis;
pub use analysis::analysis_settings;

pub fn generate(state: &AppState, request: GenerateRequest) -> Result<Vec<String>> {
    enqueue(state, request, false)
}

/// Phone clients submit against the active desktop profile, including after a form has been opened.
pub(crate) fn generate_for_current_profile(
    state: &AppState,
    request: GenerateRequest,
) -> Result<Vec<String>> {
    enqueue(state, request, true)
}

/// Reading the source of a remix or a tokenizer takes time, so both happen before the runtime is locked.
/// Should the model change right after its tokens were counted, the runner still refuses a text that is too long.
fn enqueue(
    state: &AppState,
    mut request: GenerateRequest,
    current_only: bool,
) -> Result<Vec<String>> {
    let hardware = crate::hardware::inspect();
    let validate_selection = |request: &GenerateRequest| -> Result<Selection> {
        let settings = state.db.settings()?;
        let current = Selection::from_settings(&settings);
        let selection = request
            .model_selection
            .clone()
            .unwrap_or_else(|| current.clone());
        if current_only && selection != current {
            return Err(message(
                "The active model changed. Reopen the generation form and try again",
            ));
        }
        let catalog = catalog::catalog();
        if current_only {
            catalog.ensure_allowed(&selection, settings.expert_mode, Some(hardware))?;
        } else {
            catalog.ensure_admitted(&settings, &selection, Some(hardware))?;
        }
        catalog::ensure_runtime(&selection, &state.resources, &state.db.root)?;
        let caption = crate::model_conditioning::caption(request, &selection.provider);
        crate::labs::ensure_request(&selection, request, &caption)?;
        ensure_lora_runtime(state, &selection, request.lora.is_some())?;
        ensure_cached(state, &settings, &selection)?;
        ensure_flash_source(state, &selection, request)?;
        Ok(selection)
    };
    if request.remix.is_some() {
        state.runtime.check_enqueue()?;
        validate_selection(&request)?;
        let codec = crate::audio_export::codec_path(&state.resources);
        state.db.prepare_generation(&mut request, Some(&codec))?;
    }
    crate::text_budget::ensure_tokens(&state.db, &state.tokenizers, &request)?;
    state.runtime.enqueue(|| {
        let selection = validate_selection(&request)?;
        let profile = catalog::generation_profile(&selection)?;
        request.model_selection = Some(selection);
        state.db.enqueue_prepared(&request, Some(&profile))
    })
}

fn ensure_lora_runtime(state: &AppState, selection: &Selection, requested: bool) -> Result<()> {
    if !requested {
        return Ok(());
    }
    let check = match (selection.provider.as_str(), selection.synthesis.as_str()) {
        ("audiocraft", "musicgen-small") => crate::engine::audiocraft::require_musicgen_lora,
        ("diffrhythm2", _) => require_diffrhythm_lora,
        _ => return Ok(()),
    };
    let catalog = catalog::catalog();
    let profile = catalog
        .profile(selection)
        .ok_or_else(|| message("lora_incompatible"))?;
    let resources = profile.runtime.resources(&state.resources, &state.db.root);
    check(&profile.runtime.executable(&resources))
}

/// A retake needs the intermediate results of its source, which the user may have removed, and
/// the engine that wrote them.
fn ensure_flash_source(
    state: &AppState,
    selection: &Selection,
    request: &GenerateRequest,
) -> Result<()> {
    let options = request.flash.as_ref();
    if let Some(retake) = options.and_then(|options| options.retake.as_ref()) {
        let (duration, lora) = (request.duration, request.lora.as_ref());
        crate::flash::ensure_source(&state.db, selection, retake, duration, lora)?;
    }
    Ok(())
}

fn require_diffrhythm_lora(executable: &Path) -> Result<()> {
    crate::engine::diffrhythm2::supports_lora(executable)
        .then_some(())
        .ok_or_else(|| message("lora_rebuild_runtime"))
}

fn ensure_cached(state: &AppState, settings: &Settings, selection: &Selection) -> Result<()> {
    if !catalog::cached(
        selection,
        Path::new(&settings.models_dir),
        &ModelVerifier::open(&state.db.root),
    )? {
        return Err(crate::labs::missing_models(
            selection,
            "Open the ModelPicker and download or verify the selected models first",
        ));
    }
    Ok(())
}

pub(crate) fn profile_for_song(settings: &Settings, params: &Value) -> Result<Selection> {
    match params
        .get("model_selection")
        .filter(|value| !value.is_null())
    {
        Some(selection) => Ok(serde_json::from_value(selection.clone())?),
        None => Ok(catalog::legacy_selection(settings)),
    }
}

/// Verify the model and runtime pins while accepting compatible older capability snapshots.
pub(crate) fn validate_saved_profile(selection: &Selection, params: &Value) -> Result<()> {
    if selection.provider == "ace-step" {
        return Ok(());
    }
    let mut current = serde_json::to_value(catalog::generation_profile(selection)?)?;
    let saved = &params["generation_profile"];
    let saved_capabilities = &saved["capabilities"];
    if selection.provider == "yue2"
        && saved_capabilities.get("yue2_options").is_none()
        && saved_capabilities["max_variants"] == 1
    {
        if let Some(capabilities) = current["capabilities"].as_object_mut() {
            capabilities.remove("yue2_options");
        }
        current["capabilities"]["max_variants"] = 1.into();
    }
    if saved_capabilities.get("inference").is_none() {
        if let Some(capabilities) = current["capabilities"].as_object_mut() {
            capabilities.remove("inference");
        }
    }
    let saved_cfg = &saved_capabilities["inference"]["cfg_scale"];
    if selection.provider == crate::flash::PROVIDER
        && !saved_cfg.is_null()
        && current["capabilities"]["inference"]["cfg_scale"].is_null()
    {
        crate::generation_limits::validate_missing_cfg(params["cfg_scale"].as_f64(), true)?;
        current["capabilities"]["inference"]["cfg_scale"] = saved_cfg.clone();
    }
    if matches!(
        selection.provider.as_str(),
        "yue2" | "heartmula" | "minimax-music3" | "mulacover"
    ) && params["instrumental"] != true
        && saved_capabilities["instrumental"] == false
    {
        current["capabilities"]["instrumental"] = Value::Bool(false);
        if let Some(capabilities) = current["capabilities"].as_object_mut() {
            capabilities.remove("instrumental_experimental");
        }
    }
    let legacy_max_duration: Option<u32> = match selection.provider.as_str() {
        "yue2" => Some(60),
        "heartmula" => Some(30),
        _ => None,
    };
    if let Some(limit) = legacy_max_duration.filter(|&limit| {
        saved_capabilities["max_duration"] == limit
            && params["duration"]
                .as_f64()
                .is_some_and(|duration| duration <= f64::from(limit))
    }) {
        current["capabilities"]["max_duration"] = limit.into();
    }
    if *saved != current {
        return Err(message("The recorded model or runtime version is unavailable. Create a new job to use the current version"));
    }
    Ok(())
}

pub fn retry(state: &AppState, id: &str) -> Result<()> {
    state.runtime.enqueue(|| {
        ensure_saved_request(state, &state.db.song(id)?)?;
        state.db.retry(id)
    })
}

/// Queue a finished song for another number of steps.
pub(crate) fn rerender(state: &AppState, id: &str, steps: u32) -> Result<()> {
    state.runtime.enqueue(|| {
        let song = state.db.song(id)?;
        crate::renditions::ensure_repeatable(&song)?;
        ensure_saved_request(state, &song)?;
        crate::flash::original(&state.db, &song)?;
        state.db.enqueue_rendition(&song, steps)
    })
}

/// Check that the model, runtime and inputs of a stored song can still be used.
fn ensure_saved_request(state: &AppState, song: &Song) -> Result<()> {
    let hardware = crate::hardware::inspect();
    let settings = state.db.settings()?;
    let selection = profile_for_song(&settings, &song.params)?;
    catalog::catalog().ensure_admitted(&settings, &selection, Some(hardware))?;
    catalog::ensure_runtime(&selection, &state.resources, &state.db.root)?;
    validate_saved_profile(&selection, &song.params)?;
    ensure_lora_runtime(state, &selection, !song.params["lora"].is_null())?;
    if selection.provider == "yue2" {
        crate::lora::yue_adapters(
            &state.db.root,
            Path::new(&settings.models_dir),
            &selection,
            &song.params,
        )?;
    } else {
        crate::lora::saved(
            &state.db.root,
            Path::new(&settings.models_dir),
            &selection,
            &song.params,
        )?;
    }
    if selection.provider != "ace-step" || !song.params["remix"].is_null() {
        let capabilities = crate::labs::sound_effects::capabilities(&settings, &selection)?;
        let mut request: GenerateRequest = serde_json::from_value(song.params.clone())?;
        request
            .inference_options
            .validate(&selection, &song.params)?;
        request.variants = 1;
        let model_input =
            crate::model_conditioning::saved(&song.params).unwrap_or(&request.caption);
        if model_input.is_empty() {
            crate::generation_limits::validate_request(&request, &capabilities)?;
        } else {
            crate::generation_limits::validate_effective_request(
                &request,
                &capabilities,
                model_input,
            )?;
        }
        if let Some(reference) = &request.reference_audio {
            crate::reference_audio::resolve(&state.db.root, reference)?;
        }
        ensure_cached(state, &settings, &selection)?;
        ensure_flash_source(state, &selection, &request)?;
    }
    Ok(())
}

pub(crate) fn generation_policy(
    state: &AppState,
    settings: &Settings,
    selection: &Selection,
    refresh: bool,
) -> Result<Policy> {
    let capabilities = crate::labs::sound_effects::capabilities(settings, selection)?;
    let runtime = catalog::ensure_runtime(selection, &state.resources, &state.db.root);
    let available = runtime.is_ok();
    let mut policy = if capabilities.advanced {
        state
            .synthesis_probe
            .session_policy(&state.ace_resources(), selection, refresh, || {
                state.backend_status()
            })
    } else {
        let metal_available = selection.provider == "yue2" && available;
        let backend = if metal_available {
            Backend::Gpu
        } else {
            Backend::Unknown
        };
        let mut policy = synthesis_policy::policy(backend, selection);
        if metal_available {
            policy.detected_backend = crate::engine::backend_status::Backend::Metal;
        }
        policy.legacy_inference_steps = 0;
        policy.recommended_steps = capabilities
            .step_range()
            .map(|range| range.default)
            .unwrap_or(0);
        policy.defaults.inference_steps = policy.recommended_steps;
        policy.defaults.lm_temperature = 0.0;
        policy.defaults.duration = policy.defaults.duration.clamp(
            f64::from(capabilities.min_duration),
            f64::from(capabilities.max_duration),
        );
        policy.defaults.variants = 1;
        policy
    };
    policy.available = available;
    policy.unavailable_reason = runtime.err().map(|error| error.to_string());
    policy.analysis_available = (selection.provider == "yue2").then(|| {
        analysis::installed_ace_step(state, settings, crate::hardware::inspect()).is_some()
    });
    policy.capabilities = Some(capabilities);
    policy.cpu_iteration_behavior = settings.cpu_iteration_behavior;
    policy.lm_device = settings.lm_device.clone();
    Ok(policy)
}

/// Check that the license, engine and files of a profile allow new songs.
pub(crate) fn ensure_usable(
    state: &AppState,
    settings: &Settings,
    selection: &Selection,
) -> Result<()> {
    let hardware = crate::hardware::inspect();
    catalog::catalog().ensure_allowed(selection, settings.expert_mode, Some(hardware))?;
    catalog::ensure_runtime(selection, &state.resources, &state.db.root)?;
    ensure_cached(state, settings, selection)
}

pub(crate) fn active_profile(state: &AppState) -> Result<Value> {
    let settings = state.db.settings()?;
    let selection = Selection::from_settings(&settings);
    let catalog = catalog::catalog();
    let name = catalog
        .profile(&selection)
        .map(|profile| profile.name.as_str())
        .or_else(|| {
            catalog
                .providers
                .iter()
                .find(|p| p.id == selection.provider)
                .map(|p| p.name.as_str())
        })
        .unwrap_or(&selection.provider);
    let usable = ensure_usable(state, &settings, &selection);
    let mut profile = serde_json::json!({"selection": selection, "name": name,
        "capabilities": crate::labs::sound_effects::capabilities(&settings, &selection)?,
        "available": state.runtime.is_ready() && usable.is_ok(),
        "unavailable_reason": usable.err().map(|error| error.to_string())});
    if selection.provider == "yue2" {
        profile["analysis_available"] =
            analysis::installed_ace_step(state, &settings, crate::hardware::inspect())
                .is_some()
                .into();
    }
    Ok(profile)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{RemixMode, RemixOptions};

    #[test]
    fn unavailable_runtime_rejects_remix_before_reading_its_source() {
        let root = tempfile::tempdir().unwrap();
        let db = crate::db::Database::open(root.path()).unwrap();
        let settings = Settings {
            expert_mode: true,
            setup_complete: true,
            lm_model: "acestep-5Hz-lm-0.6B-Q8_0.gguf".into(),
            ..db.settings().unwrap()
        };
        db.save_settings(&settings).unwrap();
        let state = AppState::new(db, root.path().join("resources"));
        state.restore_setup().unwrap();
        let request = GenerateRequest {
            prompt: "New arrangement".into(),
            remix: Some(RemixOptions {
                extension: None,
                origin: None,
                mode: RemixMode::Cover,
                source_song_id: Some("unavailable-source".into()),
            }),
            ..Default::default()
        };
        assert_eq!(
            generate(&state, request).unwrap_err().to_string(),
            "engine_install_required"
        );
    }

    #[test]
    fn reopens_mimetic_jobs_saved_before_inference_controls() {
        let catalog = crate::catalog::catalog();
        let selection = &catalog
            .profiles
            .iter()
            .find(|profile| profile.selection.provider == "mimetic-a0")
            .unwrap()
            .selection;
        let mut pins =
            serde_json::to_value(crate::catalog::generation_profile(selection).unwrap()).unwrap();
        pins["capabilities"]
            .as_object_mut()
            .unwrap()
            .remove("inference");
        validate_saved_profile(
            selection,
            &serde_json::json!({
                "generation_profile": pins,
                "bars": 2,
                "bpm": 100
            }),
        )
        .unwrap();
    }
}
