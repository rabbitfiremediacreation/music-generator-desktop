use super::{Stage, FAMILY, MODEL_DIRECTORY, PROVIDER};
use crate::{catalog, db::Database, lora, state::AppState, types::GenerateRequest};
use serde_json::json;
use std::{
    fs::File,
    io::{Read, Seek, SeekFrom},
    path::PathBuf,
};
use tokio_util::sync::CancellationToken;

#[tokio::test]
#[ignore = "downloads two real MiniMax adapters and uses the two local pinned Q4_0 components"]
async fn queues_and_applies_real_minimax_lm_and_dit_adapters() {
    let files = PathBuf::from(std::env::var_os("MUSIC_LORA_MINIMAX_BASE").unwrap());
    let data = tempfile::tempdir().unwrap();
    let models = data.path().join("models");
    let model = models.join(MODEL_DIRECTORY);
    std::fs::create_dir_all(&model).unwrap();
    for stage in [Stage::Lm, Stage::Dit] {
        std::os::unix::fs::symlink(files.join(stage.file()), model.join(stage.file())).unwrap();
    }
    let db = Database::open(data.path()).unwrap();
    let mut settings = db.settings().unwrap();
    settings.models_dir = models.to_string_lossy().into_owned();
    settings.setup_complete = true;
    db.save_settings(&settings).unwrap();
    let state = AppState::new(db, data.path().into());
    state.restore_setup().unwrap();
    let selection = catalog::Selection {
        provider: PROVIDER.into(),
        synthesis: "q4-0-q8-0-q4-0".into(),
        language: String::new(),
    };
    let profile = catalog::generation_profile(&selection).unwrap();
    let cancel = CancellationToken::new();
    for (stage, repository, directory, count, projection) in [
        (
            Stage::Lm,
            "terminusresearch/minimax-music3-lm-lora-fiona-crapple",
            "checkpoint-250",
            252,
            "model.layers.0.self_attn.q_proj.weight",
        ),
        (
            Stage::Dit,
            "cowWhySo/MiniMax-Music3-Turbo-MLX-LoRA",
            "",
            216,
            "transformer_blocks.0.attn.to_q.weight",
        ),
    ] {
        let found = lora::hub::search(data.path(), repository, PROVIDER)
            .await
            .unwrap();
        let adapter = found
            .iter()
            .find(|adapter| {
                adapter.minimax_stage == Some(stage) && adapter.source.directory == directory
            })
            .unwrap();
        assert_eq!(adapter.base.as_deref(), Some(FAMILY));
        lora::install::install(&state, &selection, adapter.source.clone(), &cancel, |_| {})
            .await
            .unwrap();
        let song = state
            .db
            .enqueue_prepared(
                &GenerateRequest {
                    model_selection: Some(selection.clone()),
                    lyrics: "[Verse]\nMorning light across the shoreline".into(),
                    prompt: "electric guitar with jazz drums".into(),
                    instrumental: false,
                    duration: 10.0,
                    seed: 42,
                    lora: Some(
                        serde_json::from_value(json!({"id": adapter.id, "scale": 0.8})).unwrap(),
                    ),
                    ..Default::default()
                },
                Some(&profile),
            )
            .unwrap()
            .remove(0);
        let params = state.db.song(&song).unwrap().params;
        assert_eq!(
            params["lora_adapter"]["minimax_stage"],
            serde_json::to_value(stage).unwrap()
        );
        let adapter_folder = models.join(lora::MODEL_FOLDER).join(&adapter.id);
        let config =
            serde_json::from_slice(&std::fs::read(adapter_folder.join(lora::CONFIG)).unwrap())
                .unwrap();
        let weights = super::weights(&adapter_folder.join(lora::WEIGHTS), &config, stage).unwrap();
        let input = model.join(stage.file());
        let matrices = weights.bind(&File::open(&input).unwrap()).unwrap();
        assert_eq!(matrices.len(), count);
        let projection = &matrices[projection];
        let before = sample(&input, projection.offset);
        let scratch = super::model(data.path(), &models, &selection, &params, &cancel)
            .await
            .unwrap()
            .unwrap();
        let changed = sample(&scratch.path().join(stage.file()), projection.offset);
        assert_ne!(before, changed);
        let other = if stage == Stage::Lm {
            Stage::Dit
        } else {
            Stage::Lm
        };
        assert_eq!(
            scratch.path().join(other.file()).canonicalize().unwrap(),
            model.join(other.file()).canonicalize().unwrap()
        );
        drop(scratch);
        assert_eq!(before, sample(&input, projection.offset));
        println!(
            "{stage:?}: {count} matched projections, base={} adapted={}",
            lora::digest(&before),
            lora::digest(&changed)
        );
    }
}

fn sample(path: &std::path::Path, offset: u64) -> [u8; 8192] {
    let mut bytes = [0; 8192];
    let mut file = File::open(path).unwrap();
    file.seek(SeekFrom::Start(offset)).unwrap();
    file.read_exact(&mut bytes).unwrap();
    bytes
}
