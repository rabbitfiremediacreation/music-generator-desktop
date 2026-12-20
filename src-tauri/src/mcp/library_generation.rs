use crate::{
    catalog::Selection,
    error::{decision_required, message, Result},
    state::AppState,
    synthesis_policy::{Backend, Policy},
    types::{CpuIterationBehavior, GenerateRequest, Song},
};
use serde_json::{json, Value};
use std::sync::Arc;

async fn policy(state: Arc<AppState>, selection: Selection) -> Result<Policy> {
    tokio::task::spawn_blocking(move || {
        let settings = state.db.settings()?;
        crate::admission::generation_policy(&state, &settings, &selection, true)
    })
    .await
    .map_err(|error| message(error.to_string()))?
}

/// Respect saved CPU behavior; a one-call choice resolves only the interactive Ask setting.
fn apply_cpu_policy(
    request: &mut GenerateRequest,
    policy: &Policy,
    choice: Option<&str>,
) -> Result<bool> {
    if policy
        .capabilities
        .as_ref()
        .is_some_and(|caps| !caps.advanced)
        || policy.backend == Backend::Gpu
        || request.inference_steps <= 30
    {
        return Ok(false);
    }
    let behavior = match policy.cpu_iteration_behavior {
        CpuIterationBehavior::Ask => match choice {
            Some("limit_30") => CpuIterationBehavior::Limit30,
            Some("continue") => CpuIterationBehavior::Continue,
            _ => return Err(decision_required("cpu_iteration_decision", format!("This job uses {} iterations on a CPU or unknown synthesis backend, which can take very long. Set cpu_iteration_decision to limit_30 or continue before submitting it.", request.inference_steps))),
        },
        saved => saved,
    };
    if behavior == CpuIterationBehavior::Limit30 {
        request.inference_steps = 30;
        return Ok(true);
    }
    Ok(false)
}

fn selection(state: &AppState, values: &Value) -> Result<Selection> {
    values
        .get("model_selection")
        .filter(|value| !value.is_null())
        .cloned()
        .map(serde_json::from_value)
        .transpose()
        .map_err(Into::into)
        .and_then(|selection| {
            Ok(selection.unwrap_or(Selection::from_settings(&state.db.settings()?)))
        })
}

fn overlay(target: &mut Value, values: &Value) {
    if let (Some(target), Some(values)) = (target.as_object_mut(), values.as_object()) {
        for (key, value) in values {
            if key != "cpu_iteration_decision" {
                target.insert(key.clone(), value.clone());
            }
        }
    }
}

/// Match the studio's saved form values and device-aware defaults for omitted inputs.
pub(super) async fn generate(state: Arc<AppState>, args: Value) -> Result<Value> {
    let selection = selection(&state, &args)?;
    let policy = policy(state.clone(), selection.clone()).await?;
    let capabilities = policy
        .capabilities
        .as_ref()
        .expect("generation policy includes capabilities");
    let defaults = GenerateRequest {
        duration: policy.defaults.duration,
        instrumental: capabilities.instrumental && !capabilities.lyrics_required,
        ..Default::default()
    };
    let mut values = serde_json::to_value(defaults)?;
    if capabilities.advanced {
        let preferences = state
            .db
            .generation_form_preferences_with_defaults(&policy.defaults)?;
        overlay(&mut values, &serde_json::to_value(preferences)?);
    }
    overlay(&mut values, &args);
    values["model_selection"] = json!(selection);
    let mut request: GenerateRequest = serde_json::from_value(values)?;
    let reduced = apply_cpu_policy(
        &mut request,
        &policy,
        args["cpu_iteration_decision"].as_str(),
    )?;
    enqueue(state, request, reduced).await
}

fn from_song(state: &AppState, song: &Song) -> Result<GenerateRequest> {
    let mut request: GenerateRequest = serde_json::from_value(song.params.clone())?;
    let selection = crate::admission::profile_for_song(&state.db.settings()?, &song.params)?;
    let capabilities = crate::catalog::capabilities(&selection)?;
    if song.params.get("lyrics").is_none() {
        request.lyrics = song.lyrics.clone().unwrap_or_default();
    }
    if song.params.get("instrumental").is_none() {
        request.instrumental = request.lyrics.trim().eq_ignore_ascii_case("[Instrumental]");
    }
    if song.params.get("keep_caption").is_none() {
        request.keep_caption = song.params["use_cot_caption"] != true;
    }
    request.caption = if capabilities.prompt && capabilities.bars.is_none() {
        song.caption.clone()
    } else {
        String::new()
    };
    request.title = song.title.clone().unwrap_or_default();
    request.folder_id = song.folder_id.clone();
    if capabilities.advanced {
        request.inference_steps = crate::generation_limits::effective_steps(
            Some(u64::from(request.inference_steps)),
            request
                .model_selection
                .as_ref()
                .map(|s| s.synthesis.as_str())
                .unwrap_or_default(),
        );
        if request.duration == 0.0 {
            request.duration = 90.0;
        }
    }
    if let Some(range) = capabilities.step_range() {
        request.inference_steps =
            crate::generation_limits::effective_configured_steps(request.inference_steps, range);
    }
    if let Some(range) = capabilities.cfg_range() {
        request.cfg_scale = Some(crate::generation_limits::effective_cfg_scale(
            request.cfg_scale,
            range,
        ));
    }
    request.model_selection = Some(selection);
    Ok(request)
}

/// The stored request of a song with the changes a client asked for. Like a reused song in the
/// studio, it starts over instead of repeating the continuation that made the original.
fn variant(state: &AppState, args: &Value) -> Result<Value> {
    let song = state.db.song(super::string(args, "id")?)?;
    let mut request = from_song(state, &song)?;
    request.group_id = Some(song.group_id);
    request.variants = args["variants"].as_u64().unwrap_or(1) as u32;
    request.seed = -1;
    if let Some(flash) = &mut request.flash {
        flash.retake = None;
    }
    let mut values = serde_json::to_value(request)?;
    overlay(&mut values, &args["overrides"]);
    Ok(values)
}

/// Derive new songs from a stored one.
pub(super) async fn variants(state: Arc<AppState>, args: Value) -> Result<Value> {
    let mut values = variant(&state, &args)?;
    let selection = selection(&state, &values)?;
    let policy = policy(state.clone(), selection.clone()).await?;
    values["model_selection"] = json!(selection);
    let mut request: GenerateRequest = serde_json::from_value(values)?;
    let reduced = apply_cpu_policy(
        &mut request,
        &policy,
        args["cpu_iteration_decision"].as_str(),
    )?;
    enqueue(state, request, reduced).await
}

pub(super) async fn retry(state: Arc<AppState>, args: Value) -> Result<Value> {
    let id = super::string(&args, "id")?;
    let song = state.db.song(id)?;
    if !matches!(song.status.as_str(), "error" | "cancelled") {
        return Err(message("Only failed or cancelled songs can be retried"));
    }
    let mut request = from_song(&state, &song)?;
    let selection = selection(&state, &serde_json::to_value(&request)?)?;
    let policy = policy(state.clone(), selection.clone()).await?;
    request.model_selection = Some(selection);
    let reduced = apply_cpu_policy(
        &mut request,
        &policy,
        args["cpu_iteration_decision"].as_str(),
    )?;
    if reduced {
        request.group_id = None;
        request.variants = 1;
        let mut result = enqueue(state, request, true).await?;
        result["original_id"] = json!(id);
        result["created_new_song"] = json!(true);
        return Ok(result);
    }
    crate::admission::retry(&state, id)?;
    Ok(json!({"ids": [id], "created_new_song": false, "song": state.db.song(id)?}))
}

async fn enqueue(state: Arc<AppState>, request: GenerateRequest, reduced: bool) -> Result<Value> {
    let steps = request.inference_steps;
    let ids = tokio::task::spawn_blocking(move || crate::admission::generate(&state, request))
        .await
        .map_err(|error| message(error.to_string()))??;
    let mut result = json!({"ids": ids, "cpu_iterations_limited": reduced});
    if steps > 0 {
        result["inference_steps"] = json!(steps);
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::remix_origin::fixture::Library;

    #[test]
    fn a_variant_names_the_origin_of_the_recording_it_uses() {
        let library = Library::new();
        let origin = library.flash("source");
        let id = library.remix("cover", "source");
        library.delete("source");
        let recording = library.upload();
        let Library { db, root } = library;
        let state = AppState::new(db, root.path().join("resources"));
        for (overrides, expected) in [
            (json!({}), origin),
            (json!({"reference_audio": recording}), Value::Null),
        ] {
            let args = json!({"id": id, "overrides": overrides});
            let request = serde_json::from_value(variant(&state, &args).unwrap()).unwrap();
            let queued = state.db.enqueue(&request).unwrap().remove(0);
            let params = state.db.song(&queued).unwrap().params;
            assert_eq!(params["remix"]["origin"], expected, "{overrides}");
        }
    }

    #[test]
    fn cpu_choices_preserve_saved_behavior_and_never_raise_low_steps() {
        let selection = Selection::from_settings(&Default::default());
        for backend in [Backend::Cpu, Backend::Unknown, Backend::Gpu] {
            for saved in [
                CpuIterationBehavior::Ask,
                CpuIterationBehavior::Limit30,
                CpuIterationBehavior::Continue,
            ] {
                for steps in [8, 30, 80] {
                    let mut policy = crate::synthesis_policy::policy(backend, &selection);
                    policy.cpu_iteration_behavior = saved;
                    let mut request = GenerateRequest {
                        inference_steps: steps,
                        ..Default::default()
                    };
                    let result = apply_cpu_policy(&mut request, &policy, None);
                    let risky = backend != Backend::Gpu && steps > 30;
                    assert_eq!(result.is_err(), risky && saved == CpuIterationBehavior::Ask);
                    assert_eq!(
                        request.inference_steps,
                        if risky && saved == CpuIterationBehavior::Limit30 {
                            30
                        } else {
                            steps
                        }
                    );
                }
            }
        }
        let mut policy = crate::synthesis_policy::policy(Backend::Cpu, &selection);
        let mut request = GenerateRequest {
            inference_steps: 80,
            ..Default::default()
        };
        assert!(apply_cpu_policy(&mut request, &policy, Some("limit_30")).unwrap());
        request.inference_steps = 80;
        assert!(!apply_cpu_policy(&mut request, &policy, Some("continue")).unwrap());
        policy.cpu_iteration_behavior = CpuIterationBehavior::Limit30;
        assert!(apply_cpu_policy(&mut request, &policy, Some("continue")).unwrap());
        assert_eq!(request.inference_steps, 30);
    }
}
