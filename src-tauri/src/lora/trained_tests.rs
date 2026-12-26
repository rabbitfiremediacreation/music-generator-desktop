//! Checks an adapter of the local ACE-Step trainer against the rules for published ones.
use super::*;
use crate::verification::Verification;
use serde_json::{json, Value};
use std::os::unix::fs::symlink;
use tokio_util::sync::CancellationToken;

const SFT: &str = "acestep-v15-sft-Q8_0.gguf";

fn selection(synthesis: &str) -> Selection {
    Selection {
        provider: "ace-step".into(),
        synthesis: synthesis.into(),
        language: "acestep-5Hz-lm-0.6B-Q8_0.gguf".into(),
    }
}

fn describe(folder: &Path) -> Adapter {
    let weights = std::fs::read(folder.join(WEIGHTS)).unwrap();
    let config = std::fs::read(folder.join(CONFIG)).unwrap();
    let declared: Value = serde_json::from_slice(&config).unwrap();
    let id = digest(&weights);
    Adapter {
        source: Source {
            repository: "trained".into(),
            revision: id.clone(),
            directory: String::new(),
            weights: None,
            local: true,
        },
        license: None,
        base: declared["base_model_name_or_path"]
            .as_str()
            .and_then(catalog::ace_family)
            .map(str::to_owned),
        base_revision: declared["revision"].as_str().map(str::to_owned),
        yue_stage: None,
        minimax_stage: None,
        trained: None,
        bytes: (weights.len() + config.len()) as u64,
        weights_sha256: id.clone(),
        config_sha256: digest(&config),
        id,
    }
}

#[tokio::test]
#[ignore = "requires a locally trained ACE-Step SFT adapter and the SFT Q8_0 GGUF"]
async fn a_trained_adapter_fits_its_own_family_only() {
    let trained = PathBuf::from(std::env::var_os("MUSIC_LORA_QA_TRAINED").unwrap());
    let work = tempfile::tempdir().unwrap();
    let models = work.path().join("models");
    let adapter = describe(&trained);
    let folder = models.join(MODEL_FOLDER).join(&adapter.id);
    std::fs::create_dir_all(&folder).unwrap();
    let base = std::env::var_os("MUSIC_LORA_QA_BASE").unwrap();
    symlink(base, models.join(SFT)).unwrap();
    std::fs::write(folder.join(MANIFEST), serde_json::to_vec(&adapter).unwrap()).unwrap();
    let mut verifier = ModelVerifier::open(work.path());
    for (name, hash) in [
        (CONFIG, &adapter.config_sha256),
        (WEIGHTS, &adapter.weights_sha256),
    ] {
        std::fs::copy(trained.join(name), folder.join(name)).unwrap();
        let verified = verifier
            .verify(
                &folder.join(name),
                hash,
                &CancellationToken::new(),
                |_, _| {},
            )
            .await
            .unwrap();
        assert!(verified != Verification::Invalid);
    }

    let requested = LoraUse {
        id: adapter.id.clone(),
        scale: 1.0,
    };
    let resolved = resolve(work.path(), &models, &selection(SFT), &requested).unwrap();
    assert_eq!(resolved.base.as_deref(), Some("acestep-v15-sft"));
    let mut params = json!({});
    ace_params(&mut params, Some((&resolved, &requested)));
    assert_eq!(params["ace"]["adapter"], adapter.id);
    let other = selection("acestep-v15-base-Q8_0.gguf");
    assert!(resolve(work.path(), &models, &other, &requested).is_err());
}
