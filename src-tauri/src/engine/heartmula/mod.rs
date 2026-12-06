mod request;

pub(super) use request::Request;
use request::HNY_SAFETENSORS;
pub(crate) use request::{persist_effective_params, HeartMuLaOverrides};
#[cfg(test)]
pub(super) use request::{
    DEFAULT_CODEC_DURATION_SEC, DEFAULT_CODEC_GUIDANCE_SCALE, DEFAULT_GUIDANCE_SCALE,
    DEFAULT_NUM_INFERENCE_STEPS, DEFAULT_TOP_K, HNY_Q8_0, PINNED_RUNTIME_REVISION,
};

use super::{native::WavJob, progress::Progress};
use crate::{
    catalog::{self, ProviderProfile},
    error::{message, Result},
    types::Settings,
};
use serde_json::Value;
use std::{path::Path, time::Duration};
use tokio_util::sync::CancellationToken;

pub(crate) fn model_package(profile: &ProviderProfile) -> Result<Option<String>> {
    let files = catalog::required(&profile.selection)?;
    match files.as_slice() {
        [file] if file.role == "weights" && file.file.ends_with(".gguf") => {
            Ok(Some(file.file.clone()))
        }
        _ if profile.selection.synthesis == HNY_SAFETENSORS => Ok(None),
        _ => Err(message("Missing pinned HeartMuLa GGUF package")),
    }
}

pub(crate) async fn generate(
    resources: &Path,
    data_root: &Path,
    settings: &Settings,
    profile: &ProviderProfile,
    params: &Value,
    cancel: &CancellationToken,
    progress: impl Fn(Progress),
) -> Result<(Vec<u8>, String, Value)> {
    let platform = profile.platform(crate::hardware::inspect())?;
    let executable = profile.runtime.executable(resources);
    let model_folder = Path::new(&settings.models_dir);
    let package = model_package(profile)?;
    let model = model_folder.join(package.as_deref().unwrap_or("heartmula"));
    let adapted =
        crate::lora::gguf_model(data_root, model_folder, &profile.selection, params, cancel)
            .await?;
    let spec = executable
        .parent()
        .ok_or_else(|| message("Invalid HeartMuLa runtime location"))?
        .join("model_specs");
    let job = WavJob {
        executable: &executable,
        model_folder,
        data_root,
        log_name: "heartmula.log",
        backend: &platform.backend,
        timeout: Duration::from_secs_f64(settings.timeout_minutes * 60.0),
    };
    // The request has been validated by admission. Parse the persisted fields before launching.
    // GGUF bundles carry their own spec, tokenizer and codec.
    let request = Request::from_params(params)?;
    let mut heartmula_meta = serde_json::to_value(request.effective())?;
    if !request.effective().infinite_mode {
        if let Some(object) = heartmula_meta.as_object_mut() {
            object.remove("text_chunk_size");
            object.remove("infinite_chunk_audio_duration_ms");
        }
    }
    let cli = request.arguments(
        adapted
            .as_ref()
            .map_or(model.as_path(), |(_, file)| file.as_path()),
        package.is_none().then_some(spec.as_path()),
        &platform.backend,
    );
    let (audio, format, mut meta) = job
        .run(params, cancel, progress, |output| {
            let mut args = cli;
            args.extend(["--out".into(), output.to_string_lossy().into()]);
            args
        })
        .await?;
    meta["generation_profile"] = params["generation_profile"].clone();
    meta["heartmula"] = heartmula_meta;
    if params["instrumental"] == true {
        meta["instrumental_experimental"] = true.into();
    }
    Ok((audio, format, meta))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        admission::validate_saved_profile,
        catalog::{self, Selection},
        db::Database,
        types::GenerateRequest,
    };
    use serde_json::json;

    #[test]
    fn resolves_each_gguf_from_its_profile_and_keeps_original_directory_mode() {
        let catalog = catalog::catalog();
        let variants = [
            (HNY_SAFETENSORS, None),
            (
                HNY_Q8_0,
                Some("heartmula-gguf/HeartMuLa-oss-3B-HNY-Q8_0.gguf"),
            ),
            (
                "heartmula-oss-3b-q8_0",
                Some("heartmula-gguf/HeartMuLa-oss-3B-Q8_0.gguf"),
            ),
            (
                "heartmula-oss-3b-f16",
                Some("heartmula-gguf/HeartMuLa-oss-3B-F16.gguf"),
            ),
        ];
        for (synthesis, expected) in variants {
            let selection = Selection {
                provider: "heartmula".into(),
                synthesis: synthesis.into(),
                language: String::new(),
            };
            let profile = catalog.profile(&selection).unwrap();
            assert_eq!(profile.runtime.revision, PINNED_RUNTIME_REVISION);
            assert_eq!(profile.runtime.name, "audio.cpp v0.9.5");
            assert_eq!(profile.capabilities.max_duration, 240);
            assert_eq!(profile.capabilities.min_duration, 5);
            assert_eq!(model_package(profile).unwrap().as_deref(), expected);
            if let Some(file) = expected {
                let args = Request::from_params(&json!({
                    "lyrics": "Test",
                    "style": "folk",
                    "duration": 240,
                    "seed": 42
                }))
                .unwrap()
                .arguments(Path::new(file), None, "metal");
                assert!(args.windows(2).any(|pair| pair == ["--model", file]));
                assert!(args
                    .windows(2)
                    .any(|pair| pair == ["--request-option", "duration_sec=240"]));
                assert!(!args.iter().any(|arg| arg == "--model-spec-override"));
            }
        }
    }

    #[test]
    fn hny_profiles_share_the_pinned_runtime_and_pass_overrides() {
        let catalog = catalog::catalog();
        let params = json!({
            "lyrics": "[Verse]\nThe paper kite follows the river",
            "style": "indie pop, soft drums",
            "duration": 30,
            "seed": 42,
            "heartmula": {"temperature": 0.7, "num_inference_steps": 16}
        });
        for (synthesis, package, spec) in [
            (HNY_SAFETENSORS, None, true),
            (
                HNY_Q8_0,
                Some("heartmula-gguf/HeartMuLa-oss-3B-HNY-Q8_0.gguf"),
                false,
            ),
        ] {
            let selection = Selection {
                provider: "heartmula".into(),
                synthesis: synthesis.into(),
                language: String::new(),
            };
            let profile = catalog.profile(&selection).unwrap();
            assert_eq!(profile.runtime.revision, PINNED_RUNTIME_REVISION);
            assert_eq!(model_package(profile).unwrap().as_deref(), package);
            let model = Path::new(package.unwrap_or("heartmula"));
            let args = Request::from_params(&params).unwrap().arguments(
                model,
                spec.then_some(Path::new("model_specs")),
                "metal",
            );
            assert!(args
                .windows(2)
                .any(|pair| pair == ["--request-option", "temperature=0.7"]));
            assert!(args
                .windows(2)
                .any(|pair| pair == ["--request-option", "num_inference_steps=16"]));
        }
    }

    #[test]
    fn saved_native_job_keeps_its_profile_and_resolved_seed_across_retries() {
        let root = tempfile::tempdir().unwrap();
        let db = Database::open(root.path()).unwrap();
        let selection = Selection {
            provider: "heartmula".into(),
            synthesis: HNY_SAFETENSORS.into(),
            language: String::new(),
        };
        let profile = catalog::generation_profile(&selection).unwrap();
        let request = GenerateRequest {
            model_selection: Some(selection.clone()),
            style: "folk, cello".into(),
            lyrics: "The river carries on".into(),
            instrumental: false,
            duration: 240.0,
            ..Default::default()
        };
        let too_long = GenerateRequest {
            duration: 240.01,
            ..request.clone()
        };
        assert!(db.enqueue_with_profile(&too_long, Some(&profile)).is_err());
        let id = db
            .enqueue_with_profile(&request, Some(&profile))
            .unwrap()
            .remove(0);
        let (_, original) = db.claim_next().unwrap().unwrap();
        assert_eq!(
            original["generation_profile"],
            serde_json::to_value(&profile).unwrap()
        );
        assert_eq!(original["caption"], "folk, cello");
        assert_eq!(original["duration"], 240.0);
        assert_eq!(original["inference_steps"], 0);
        assert_eq!(original["heartmula"]["temperature"], 1.0);
        assert_eq!(original["heartmula"]["num_inference_steps"], 10);
        assert!(original.get("use_cot_caption").is_none());
        assert!(original["seed"].as_u64().is_some());
        validate_saved_profile(&selection, &original).unwrap();
        let args = Request::from_params(&original).unwrap().arguments(
            Path::new("heartmula"),
            Some(Path::new("model_specs")),
            "metal",
        );
        assert!(args
            .windows(2)
            .any(|pair| pair == ["--request-option", "temperature=1"]));
        db.fail(&id, "interrupted").unwrap();
        db.retry(&id).unwrap();
        assert_eq!(db.claim_next().unwrap().unwrap().1, original);
        let mut legacy = original.clone();
        legacy["generation_profile"]["capabilities"]["instrumental"] = false.into();
        legacy["generation_profile"]["capabilities"]
            .as_object_mut()
            .unwrap()
            .remove("instrumental_experimental");
        validate_saved_profile(&selection, &legacy).unwrap();
        let mut changed = original;
        changed["generation_profile"]["capabilities"]["max_duration"] = 30.into();
        assert!(validate_saved_profile(&selection, &changed).is_err());
        changed["duration"] = 30.0.into();
        validate_saved_profile(&selection, &changed).unwrap();
        changed["generation_profile"]["runtime_revision"] = "different-runtime".into();
        assert!(validate_saved_profile(&selection, &changed).is_err());
    }

    #[test]
    fn experimental_instrumental_jobs_send_sections_and_a_style_tag_for_every_profile() {
        let root = tempfile::tempdir().unwrap();
        let db = Database::open(root.path()).unwrap();
        let catalog = catalog::catalog();
        for profile in catalog
            .profiles
            .iter()
            .filter(|profile| profile.selection.provider == "heartmula")
        {
            assert!(profile.capabilities.instrumental_experimental);
            let selection = &profile.selection;
            let pins = catalog::generation_profile(selection).unwrap();
            let request = GenerateRequest {
                model_selection: Some(selection.clone()),
                style: "acoustic jazz, piano, upright bass, brushes".into(),
                instrumental: true,
                duration: 16.0,
                seed: 42,
                ..Default::default()
            };
            let id = db
                .enqueue_with_profile(&request, Some(&pins))
                .unwrap()
                .remove(0);
            let params = db.song(&id).unwrap().params;
            assert_eq!(params["instrumental"], true);
            assert_eq!(params["lyrics"], "[Instrumental]");
            validate_saved_profile(selection, &params).unwrap();
            let package = model_package(profile).unwrap();
            let args = Request::from_params(&params).unwrap().arguments(
                Path::new(package.as_deref().unwrap_or("heartmula")),
                None,
                "metal",
            );
            assert!(args
                .windows(2)
                .any(|pair| pair == ["--lyrics", "[Intro]\n\n[Verse]\n\n[Chorus]\n\n[Outro]"]));
            assert!(args.windows(2).any(|pair| pair
                == [
                    "--request-option",
                    "tags=acoustic jazz,piano,upright bass,brushes,instrumental"
                ]));
        }
    }

    #[test]
    fn persist_effective_params_can_be_wired_at_enqueue_without_changing_legacy_rows() {
        let mut legacy = json!({
            "lyrics": "The river carries on",
            "style": "folk, cello",
            "duration": 240.0,
            "seed": 42
        });
        persist_effective_params(&mut legacy).unwrap();
        assert_eq!(legacy["heartmula"]["temperature"], 1.0);
        assert_eq!(legacy["heartmula"]["num_inference_steps"], 10);
        assert_eq!(legacy["heartmula"]["mem_saver"], true);
    }
}
