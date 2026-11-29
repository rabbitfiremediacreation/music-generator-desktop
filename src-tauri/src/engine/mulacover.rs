pub(crate) mod options;

pub(crate) use options::{persist_effective_params, MulacoverOptions};
use options::{ReferenceMode, Request};

use super::{native::WavJob, progress::Progress};
use crate::{
    catalog::ProviderProfile,
    error::{message, Result},
    types::Settings,
};
use serde_json::{json, Value};
use std::{path::Path, time::Duration};
use tokio_util::sync::CancellationToken;

pub(crate) fn model_file(profile: &ProviderProfile) -> Result<&str> {
    let [model_file] = profile.files.as_slice() else {
        return Err(message(
            "MuLaCover requires one complete GGUF in the verified model profile",
        ));
    };
    Ok(model_file.as_str())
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
    let model_file = model_file(profile)?;
    let request = Request::from_params(params)?;
    let reference = match request.effective().reference_mode {
        ReferenceMode::Audio => {
            let token = params["reference_audio"]
                .as_str()
                .ok_or_else(|| message("Choose a WAV reference for MuLaCover"))?;
            Some(crate::reference_audio::resolve(data_root, token)?)
        }
        ReferenceMode::Midi => None,
    };
    let executable = profile.runtime.executable(resources);
    let model_folder = Path::new(&settings.models_dir);
    let cli = request.arguments(
        &model_folder.join(model_file),
        reference.as_deref(),
        &platform.backend,
    )?;
    let job = WavJob {
        executable: &executable,
        model_folder,
        data_root,
        log_name: "mulacover.log",
        backend: &platform.backend,
        timeout: Duration::from_secs_f64(settings.timeout_minutes * 60.0),
    };
    let (audio, format, mut meta) = job
        .run(params, cancel, progress, |output| {
            let mut args = cli;
            args.extend(["--out".into(), output.to_string_lossy().into()]);
            args
        })
        .await?;
    if !crate::audio_facts::is_stereo_48khz_pcm16(&audio) {
        return Err(message(
            "MuLaCover returned audio outside its 48 kHz stereo PCM16 WAV format",
        ));
    }
    meta["generation_profile"] = params["generation_profile"].clone();
    meta["reference_mode"] = json!(request.effective().reference_mode);
    meta["mulacover"] = serde_json::to_value(request.effective())?;
    if params["instrumental"] == true {
        meta["instrumental_experimental"] = true.into();
    }
    meta["duration_is_limit"] = json!(true);
    if let Some(seconds) = meta["duration"].as_f64() {
        crate::audio_facts::record_duration(seconds, params, &mut meta);
    }
    Ok((audio, format, meta))
}

#[cfg(test)]
mod tests {
    use super::options::{F16_FILE, Q8_0_FILE};
    use super::*;
    use crate::{
        catalog::{self, Selection},
        db::Database,
        types::GenerateRequest,
    };
    use serde_json::json;
    use sha2::{Digest, Sha256};

    const PINNED_RUNTIME_REVISION: &str = "61c7838baf1f7f34769b5b7bd369c0d78edf9535";
    const Q8_0: &str = "mulacover-noncommercial";
    const F16: &str = "mulacover-noncommercial-f16";

    #[test]
    fn queued_description_and_style_reach_both_mulacover_precisions_as_named_tags() {
        use crate::engine::conditioning_tests::{each_profile, LYRICS};
        let cases = [
            "topic:[Slowly builds。]",
            "genre:[爵士]; instrument:[cello]",
            "topic:[Slowly builds。]; genre:[爵士]; instrument:[cello]",
        ];
        each_profile("mulacover", cases, |profile, params, tags| {
            let model = model_file(profile).unwrap();
            let request = Request::from_params(params).unwrap();
            let args = request
                .arguments(Path::new(model), Some(Path::new("reference.wav")), "metal")
                .unwrap();
            assert!(args.contains(&format!("tags={tags}")));
            assert!(args.contains(&format!("lyrics={LYRICS}")));
            assert_eq!(params["model_input"], tags);
        });
    }

    #[test]
    fn both_precisions_share_the_pinned_runtime_and_pass_overrides() {
        let catalog = catalog::catalog();
        let params = json!({
            "style": "genre:[folk]; instrument:[piano,cello]",
            "lyrics": "[Verse]\nListen to the morning",
            "duration": 10,
            "seed": 1234,
            "reference_audio": "opaque-token",
            "mulacover": {"temperature": 0.7, "num_inference_steps": 20}
        });
        for (synthesis, file) in [(Q8_0, Q8_0_FILE), (F16, F16_FILE)] {
            let selection = Selection {
                provider: "mulacover".into(),
                synthesis: synthesis.into(),
                language: String::new(),
            };
            let profile = catalog.profile(&selection).unwrap();
            assert_eq!(profile.runtime.revision, PINNED_RUNTIME_REVISION);
            assert_eq!(model_file(profile).unwrap(), file);
            assert_eq!(profile.capabilities.min_duration, 10);
            assert_eq!(profile.capabilities.max_duration, 180);
            assert!(profile.capabilities.reference_audio);
            assert!(profile.capabilities.lyrics_required);
            assert!(
                profile.capabilities.instrumental && profile.capabilities.instrumental_experimental
            );
            assert!(!profile.capabilities.advanced);
            assert!(!profile.capabilities.bpm);
            match &profile.capabilities.inference {
                None => {}
                Some(inference) => {
                    assert_eq!(
                        inference.steps.as_ref().map(|range| range.default),
                        Some(10)
                    );
                    assert_eq!(
                        inference.cfg_scale.as_ref().map(|range| range.default),
                        Some(1.5)
                    );
                }
            }
            let args = Request::from_params(&params)
                .unwrap()
                .arguments(Path::new(file), Some(Path::new("reference.wav")), "metal")
                .unwrap();
            assert!(args
                .windows(2)
                .any(|pair| pair == ["--request-option", "temperature=0.7"]));
            assert!(args
                .windows(2)
                .any(|pair| pair == ["--request-option", "num_inference_steps=20"]));
            assert!(args.windows(2).any(|pair| pair == ["--model", file]));
        }
    }

    fn save_reference(root: &Path) -> String {
        let mut wav = b"RIFF\x28\0\0\0WAVEfmt \x10\0\0\0\x01\0\x01\0".to_vec();
        wav.extend(16_000u32.to_le_bytes());
        wav.extend(32_000u32.to_le_bytes());
        wav.extend(b"\x02\0\x10\0data\x04\0\0\0\0\0\x01\0");
        let reference = format!("{:x}", Sha256::digest(&wav));
        let folder = root.join("reference-audio");
        std::fs::create_dir(&folder).unwrap();
        std::fs::write(folder.join(format!("{reference}.wav")), wav).unwrap();
        reference
    }

    #[test]
    fn retry_keeps_reference_style_seed_and_model_snapshot() {
        let root = tempfile::tempdir().unwrap();
        let db = Database::open(root.path()).unwrap();
        let selection = Selection {
            provider: "mulacover".into(),
            synthesis: Q8_0.into(),
            language: String::new(),
        };
        let profile = catalog::generation_profile(&selection).unwrap();
        assert!(profile.files.iter().any(|model| model.file == Q8_0_FILE));
        let reference = save_reference(root.path());
        let request = GenerateRequest {
            model_selection: Some(selection.clone()),
            reference_audio: Some(reference.clone()),
            style: "genre:[folk]; instrument:[piano,cello]".into(),
            lyrics: "[Verse]\nListen to the morning".into(),
            instrumental: false,
            duration: f64::from(profile.capabilities.min_duration),
            ..Default::default()
        };
        let id = db
            .enqueue_with_profile(&request, Some(&profile))
            .unwrap()
            .remove(0);
        let (_, saved) = db.claim_next().unwrap().unwrap();
        assert_eq!(saved["reference_audio"], reference);
        assert_eq!(saved["style"], request.style);
        assert!(saved["seed"].as_u64().is_some());
        assert_eq!(saved["mulacover"]["temperature"], 1.0);
        assert_eq!(saved["mulacover"]["num_inference_steps"], 10);
        crate::admission::validate_saved_profile(&selection, &saved).unwrap();
        let mut legacy = saved.clone();
        let cached_capabilities = legacy["generation_profile"]["capabilities"]
            .as_object_mut()
            .unwrap();
        cached_capabilities.remove("instrumental_experimental");
        cached_capabilities.insert("instrumental".into(), false.into());
        crate::admission::validate_saved_profile(&selection, &legacy).unwrap();
        let args = Request::from_params(&saved)
            .unwrap()
            .arguments(
                Path::new(Q8_0_FILE),
                Some(Path::new("reference.wav")),
                "metal",
            )
            .unwrap();
        assert!(args
            .windows(2)
            .any(|pair| pair == ["--request-option", "temperature=1"]));
        db.fail(&id, "interrupted").unwrap();
        db.retry(&id).unwrap();
        assert_eq!(db.claim_next().unwrap().unwrap().1, saved);
    }

    #[test]
    fn experimental_job_requires_a_reference_and_sends_only_the_tested_section_tags() {
        let root = tempfile::tempdir().unwrap();
        let db = Database::open(root.path()).unwrap();
        let selection = Selection {
            provider: "mulacover".into(),
            synthesis: Q8_0.into(),
            language: String::new(),
        };
        let profile = catalog::generation_profile(&selection).unwrap();
        let mut request = GenerateRequest {
            model_selection: Some(selection.clone()),
            style: "genre:[folk]; instrument:[piano]".into(),
            instrumental: true,
            duration: 14.0,
            seed: 42,
            ..Default::default()
        };
        assert!(db.enqueue_with_profile(&request, Some(&profile)).is_err());
        let reference = save_reference(root.path());
        request.reference_audio = Some(reference.clone());
        let id = db
            .enqueue_with_profile(&request, Some(&profile))
            .unwrap()
            .remove(0);
        let (_, params) = db.claim_next().unwrap().unwrap();
        assert_eq!(params["reference_audio"], reference);
        assert_eq!(params["lyrics"], "[Instrumental]");
        assert_eq!(params["instrumental"], true);
        crate::admission::validate_saved_profile(&selection, &params).unwrap();
        let args = Request::from_params(&params)
            .unwrap()
            .arguments(
                Path::new(Q8_0_FILE),
                Some(Path::new("reference.wav")),
                "metal",
            )
            .unwrap();
        assert!(args
            .windows(2)
            .any(|pair| pair == ["--audio", "reference.wav"]));
        assert!(args.windows(2).any(|pair| pair
            == [
                "--request-option",
                "lyrics=[Intro]\n\n[Interlude]\n\n[Outro]"
            ]));
        assert!(args
            .windows(2)
            .any(|pair| pair == ["--request-option", "tags=genre:[folk]; instrument:[piano]"]));
        db.fail(&id, "interrupted").unwrap();
        db.retry(&id).unwrap();
        assert_eq!(db.claim_next().unwrap().unwrap().1, params);
    }

    #[test]
    fn persist_effective_params_can_be_wired_at_enqueue_without_changing_legacy_rows() {
        let mut legacy = json!({
            "style": "genre:[folk]; instrument:[piano,cello]",
            "lyrics": "[Verse]\nListen to the morning",
            "duration": 10.0,
            "seed": 1234,
            "reference_audio": "opaque-token",
        });
        persist_effective_params(&mut legacy).unwrap();
        assert_eq!(legacy["mulacover"]["temperature"], 1.0);
        assert_eq!(legacy["mulacover"]["num_inference_steps"], 10);
        assert_eq!(legacy["mulacover"]["top_k"], 250);
        assert_eq!(
            Request::from_params(&legacy)
                .unwrap()
                .effective()
                .reference_mode,
            ReferenceMode::Audio
        );
    }
}
