use super::{
    curated::FilePin, digest, get_config, hugging_face, hugging_face_token, minimax, relative,
    tensors, Adapter, Client, Lfs, Repository, Result, Source, CONFIG,
};
use serde_json::{json, Value};
use std::path::Path;

pub(super) async fn inspect(
    client: &Client,
    root: &Path,
    repository: &Repository,
    source: Source,
    weights: &Lfs,
    expected_config: Option<&FilePin>,
) -> Result<(Adapter, Vec<u8>)> {
    let official = |base: &Value| base.as_str() == Some(minimax::BASE_REPOSITORY);
    let card = &repository.card.base_model;
    let documented = official(card)
        || card
            .as_array()
            .is_some_and(|models| models.iter().any(official));
    let mut recipe = None;
    if documented {
        let last = weights.size.min(tensors::HEADER_LIMIT) - 1;
        let response =
            hugging_face_token::get(client, &source.file_url(source.weights_name()), root)?
                .header(reqwest::header::RANGE, format!("bytes=0-{last}"))
                .send()
                .await?
                .error_for_status()?;
        let prefix = hugging_face::bounded_body(response, tensors::HEADER_LIMIT as usize).await?;
        if let Ok((stage, metadata)) = minimax::stage(&prefix, weights.size) {
            recipe = config(
                client,
                root,
                repository,
                &source,
                stage,
                &metadata,
                expected_config,
            )
            .await?
            .map(|config| (stage, config));
        }
    }
    let stage = recipe.as_ref().map(|(stage, _)| *stage);
    let config = serde_json::to_vec(&recipe.map(|(_, config)| config))?;
    let adapter = Adapter {
        id: source.id(),
        source,
        license: repository.card.license.clone(),
        base: stage.map(|_| minimax::FAMILY.into()),
        base_revision: stage.map(|_| minimax::BASE_REVISION.into()),
        yue_stage: None,
        minimax_stage: stage,
        trained: None,
        bytes: weights.size + config.len() as u64,
        weights_sha256: weights.sha256.clone(),
        config_sha256: digest(&config),
    };
    Ok((adapter, config))
}

async fn config(
    client: &Client,
    root: &Path,
    repository: &Repository,
    source: &Source,
    stage: minimax::Stage,
    metadata: &Value,
    expected_config: Option<&FilePin>,
) -> Result<Option<Value>> {
    let mut config = if repository
        .siblings
        .iter()
        .any(|entry| entry.rfilename == relative(&source.directory, CONFIG))
    {
        let config: Value = serde_json::from_slice(
            &get_config(client, root, source, CONFIG, expected_config).await?,
        )?;
        if config["base_model_name_or_path"] != minimax::BASE_REPOSITORY
            || config["revision"]
                .as_str()
                .is_some_and(|revision| revision != minimax::BASE_REVISION)
            || super::super::gguf_weights::plain_peft(&config).is_err()
        {
            return Ok(None);
        }
        config
    } else if stage == minimax::Stage::Lm
        && source.repository == "terminusresearch/minimax-music3-lm-lora-fiona-crapple"
        && source.revision == "3e983f6746ad05fa50cc62fd2d7440383967631e"
    {
        json!({"peft_type": "LORA", "r": 64, "lora_alpha": 64})
    } else if stage == minimax::Stage::Dit
        && metadata["model_type"] == "minimax_music3_dit_turbo_lora_real_distill"
    {
        let rank = metadata["rank"]
            .as_str()
            .and_then(|value| value.parse::<u64>().ok());
        let alpha = metadata["alpha"]
            .as_str()
            .and_then(|value| value.parse::<f64>().ok());
        match (rank, alpha) {
            (Some(rank), Some(alpha)) => {
                json!({"peft_type": "LORA", "r": rank, "lora_alpha": alpha})
            }
            _ => return Ok(None),
        }
    } else {
        return Ok(None);
    };
    config["base_model_name_or_path"] = minimax::BASE_REPOSITORY.into();
    config["revision"] = minimax::BASE_REVISION.into();
    Ok(Some(config))
}
