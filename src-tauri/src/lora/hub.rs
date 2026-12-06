use super::{
    digest, heartmula, hex, minimax, stable_audio, tensors, yue2, Adapter, Source, CONFIG, WEIGHTS,
};
use crate::{
    catalog::hugging_face,
    error::{message, Result},
    hugging_face_token,
};
use reqwest::{Client, Url};
use serde::Deserialize;

mod minimax_hub;

const MAX_CONFIG: usize = 64 * 1024;
const MAX_METADATA: usize = 4 * 1024 * 1024;

#[derive(Deserialize)]
struct Repository {
    sha: String,
    #[serde(default, rename = "cardData")]
    card: Card,
    siblings: Vec<File>,
}

#[derive(Default, Deserialize)]
struct Card {
    license: Option<String>,
    #[serde(default)]
    base_model: serde_json::Value,
}

#[derive(Deserialize)]
struct File {
    rfilename: String,
    size: Option<u64>,
    lfs: Option<Lfs>,
}

#[derive(Deserialize)]
struct Lfs {
    size: u64,
    sha256: String,
}

#[derive(Deserialize)]
struct SearchHit {
    id: String,
}

#[derive(Deserialize)]
struct Configuration {
    base_model_name_or_path: Option<String>,
    revision: Option<String>,
    peft_type: String,
    r: u32,
    lora_alpha: u32,
    #[serde(default)]
    use_dora: bool,
    #[serde(default)]
    use_rslora: bool,
    #[serde(default)]
    fan_in_fan_out: bool,
    #[serde(default)]
    alpha_pattern: std::collections::BTreeMap<String, u32>,
}

fn component(text: &str) -> bool {
    !text.is_empty()
        && text.len() <= 100
        && !matches!(text, "." | "..")
        && text
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
}

fn repository_id(text: &str) -> Option<&str> {
    let text = text
        .strip_prefix("https://huggingface.co/")
        .unwrap_or(text)
        .trim_end_matches('/');
    let (owner, name) = text.split_once('/')?;
    (component(owner) && component(name)).then_some(text)
}

async fn get(client: &Client, root: &std::path::Path, url: &str, max: usize) -> Result<Vec<u8>> {
    let response = hugging_face_token::get(client, url, root)?
        .send()
        .await?
        .error_for_status()?;
    hugging_face::bounded_body(response, max).await
}

async fn repository(
    client: &Client,
    root: &std::path::Path,
    name: &str,
    revision: Option<&str>,
) -> Result<Repository> {
    let path = match revision {
        Some(revision) => format!("{name}/revision/{revision}"),
        None => name.to_owned(),
    };
    let url = format!("https://huggingface.co/api/models/{path}?blobs=true");
    let repo: Repository = serde_json::from_slice(&get(client, root, &url, MAX_METADATA).await?)?;
    if !hex(&repo.sha, 40) || revision.is_some_and(|expected| expected != repo.sha) {
        return Err(message("lora_invalid_source"));
    }
    Ok(repo)
}

fn adapter_directory(file: &str) -> Option<&str> {
    if file == WEIGHTS {
        return Some("");
    }
    let (directory, name) = file.rsplit_once('/')?;
    (name == WEIGHTS && directory.split('/').all(component)).then_some(directory)
}

async fn inspect(
    client: &Client,
    root: &std::path::Path,
    repository: &Repository,
    source: Source,
    provider: &str,
) -> Result<(Adapter, Vec<u8>)> {
    let remote_file = relative(&source.directory, source.weights_name());
    let entry = repository
        .siblings
        .iter()
        .find(|file| file.rfilename == remote_file);
    let weights = entry
        .and_then(|file| file.lfs.as_ref().filter(|lfs| file.size == Some(lfs.size)))
        .filter(|lfs| hex(&lfs.sha256, 64) && (1..=4 * 1024_u64.pow(3)).contains(&lfs.size))
        .ok_or_else(|| message("lora_invalid_source"))?;
    if provider == stable_audio::PROVIDER {
        return inspect_stable(client, root, repository, source, weights).await;
    }
    if provider == minimax::PROVIDER {
        return minimax_hub::inspect(client, root, repository, source, weights).await;
    }
    if source.weights.is_some() {
        return inspect_yue(client, root, repository, source, weights).await;
    }
    let config = get(client, root, &source.file_url(CONFIG), MAX_CONFIG).await?;
    let parsed: Configuration = serde_json::from_slice(&config)?;
    let standard = parsed.peft_type == "LORA"
        && (1..=1024).contains(&parsed.r)
        && (1..=4096).contains(&parsed.lora_alpha)
        && !parsed.use_dora
        && !parsed.use_rslora
        && !parsed.fan_in_fan_out
        && parsed.alpha_pattern.is_empty();
    let heartmula_base = parsed
        .base_model_name_or_path
        .as_deref()
        .and_then(heartmula::published_base)
        .filter(|(_, revision)| {
            parsed
                .revision
                .as_deref()
                .is_none_or(|declared| declared == *revision)
        });
    let base = parsed
        .base_model_name_or_path
        .and_then(|name| {
            if name == "facebook/musicgen-small" {
                return parsed
                    .revision
                    .as_deref()
                    .is_none_or(|revision| revision == super::musicgen::BASE_REVISION)
                    .then(|| "musicgen-small".into());
            }
            if provider == heartmula::PROVIDER {
                return heartmula_base.map(|(base, _)| base.into());
            }
            name.strip_prefix("ACE-Step/")
                .filter(|base| component(base) && base.starts_with("acestep-v15-"))
                .map(str::to_owned)
        })
        .or_else(|| {
            let config: serde_json::Value = serde_json::from_slice(&config).ok()?;
            let documented_base = repository.card.base_model == "ASLP-lab/DiffRhythm2"
                || config["base_model_name_or_path"] == "ASLP-lab/DiffRhythm2";
            (documented_base
                && config["auto_mapping"]["parent_library"] == "diffrhythm2.backbones.dit"
                && config["auto_mapping"]["base_model_class"] == "DiT")
                .then(|| "diffrhythm2".into())
        })
        .filter(|base| {
            standard
                && (base != "diffrhythm2"
                    || super::diffrhythm2_revision_matches(parsed.revision.as_deref()))
        });
    let base_revision = if base.as_deref() == Some("musicgen-small") {
        Some(super::musicgen::BASE_REVISION.into())
    } else if provider == heartmula::PROVIDER && base.is_some() {
        heartmula_base.map(|(_, revision)| revision.into())
    } else {
        parsed.revision
    };
    let adapter = Adapter {
        id: source.id(),
        source,
        license: repository.card.license.clone(),
        base,
        base_revision,
        yue_stage: None,
        minimax_stage: None,
        bytes: weights.size + config.len() as u64,
        weights_sha256: weights.sha256.clone(),
        config_sha256: digest(&config),
    };
    Ok((adapter, config))
}

async fn inspect_stable(
    client: &Client,
    root: &std::path::Path,
    repository: &Repository,
    source: Source,
    weights: &Lfs,
) -> Result<(Adapter, Vec<u8>)> {
    let config_file = if source.weights.is_none() {
        CONFIG
    } else {
        "config.json"
    };
    let config = if repository
        .siblings
        .iter()
        .any(|entry| entry.rfilename == relative(&source.directory, config_file))
    {
        get(client, root, &source.file_url(config_file), MAX_CONFIG).await?
    } else {
        b"{}".to_vec()
    };
    let parsed: serde_json::Value = serde_json::from_slice(&config)?;
    let card = &repository.card.base_model;
    let reported = if source.weights.is_none() {
        &parsed["base_model_name_or_path"]
    } else {
        &parsed["base_model"]
    };
    let mut families = [reported, card]
        .into_iter()
        .flat_map(|value| {
            value
                .as_array()
                .map(Vec::as_slice)
                .unwrap_or_else(|| std::slice::from_ref(value))
        })
        .filter_map(|value| value.as_str().and_then(stable_audio::published_base));
    let matched = families
        .next()
        .filter(|first| families.all(|other| other == *first))
        .filter(|(_, revision)| {
            parsed["revision"]
                .as_str()
                .or(parsed["base_model_revision"].as_str())
                .is_none_or(|declared| Some(declared) == *revision)
        });
    let adapter = Adapter {
        id: source.id(),
        source,
        license: repository.card.license.clone(),
        base: matched.map(|(base, _)| base.into()),
        base_revision: matched.and_then(|(_, revision)| revision.map(str::to_owned)),
        yue_stage: None,
        minimax_stage: None,
        bytes: weights.size + config.len() as u64,
        weights_sha256: weights.sha256.clone(),
        config_sha256: digest(&config),
    };
    Ok((adapter, config))
}

fn relative(directory: &str, file: &str) -> String {
    if directory.is_empty() {
        file.to_owned()
    } else {
        format!("{directory}/{file}")
    }
}

fn safetensors_location(path: &str) -> Option<(&str, &str)> {
    let (directory, file) = path.rsplit_once('/').unwrap_or(("", path));
    (weight_file(file) && (directory.is_empty() || directory.split('/').all(component)))
        .then_some((directory, file))
}

fn weight_file(name: &str) -> bool {
    name.ends_with(".safetensors")
        && name.len() <= 150
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'='))
}

async fn inspect_yue(
    client: &Client,
    root: &std::path::Path,
    repository: &Repository,
    source: Source,
    weights: &Lfs,
) -> Result<(Adapter, Vec<u8>)> {
    let config_file = relative(&source.directory, CONFIG);
    let config = if repository
        .siblings
        .iter()
        .any(|entry| entry.rfilename == config_file)
    {
        get(client, root, &source.file_url(CONFIG), MAX_CONFIG).await?
    } else {
        b"{}".to_vec()
    };
    let config_metadata: serde_json::Value = serde_json::from_slice(&config)?;
    let known_base = |base: &serde_json::Value| {
        matches!(base.as_str(), Some("m-a-p/YuE2-3B" | "Comfy-Org/YuE2"))
    };
    let card_base = &repository.card.base_model;
    let documented = known_base(&config_metadata["base_model"])
        || known_base(card_base)
        || card_base
            .as_array()
            .is_some_and(|models| models.iter().any(known_base));
    let yue_stage = if documented {
        let last = weights.size.min(tensors::HEADER_LIMIT) - 1;
        let response =
            hugging_face_token::get(client, &source.file_url(source.weights_name()), root)?
                .header(reqwest::header::RANGE, format!("bytes=0-{last}"))
                .send()
                .await?
                .error_for_status()?;
        let prefix = hugging_face::bounded_body(response, tensors::HEADER_LIMIT as usize).await?;
        tensors::prefix_pairs(&prefix, weights.size, tensors::Format::Yue)
            .and_then(|pairs| yue2::stage(&pairs))
            .ok()
    } else {
        None
    };
    Ok((
        Adapter {
            id: source.id(),
            source,
            license: repository.card.license.clone(),
            base: yue_stage.map(|_| "YuE2-3B".into()),
            base_revision: config_metadata["base_model_revision"]
                .as_str()
                .map(str::to_owned),
            yue_stage,
            minimax_stage: None,
            bytes: weights.size + config.len() as u64,
            weights_sha256: weights.sha256.clone(),
            config_sha256: digest(&config),
        },
        config,
    ))
}

pub(super) async fn search(
    root: &std::path::Path,
    query: &str,
    provider: &str,
) -> Result<Vec<Adapter>> {
    let query = query.trim();
    if query.is_empty() || query.len() > 150 {
        return Err(message("lora_invalid_source"));
    }
    let client = hugging_face::client()?;
    let exact = repository_id(query);
    let names = if let Some(name) = exact {
        vec![name.to_owned()]
    } else {
        if query.contains('/') {
            return Err(message("lora_invalid_source"));
        }
        let mut url = Url::parse("https://huggingface.co/api/models").expect("Hub API URL");
        url.query_pairs_mut()
            .extend_pairs([("search", query), ("limit", "12")]);
        if provider == "yue2" {
            url.query_pairs_mut().append_pair("filter", "yue2");
        } else if provider == "diffrhythm2" {
            url.query_pairs_mut().append_pair("filter", "diffrhythm");
        } else if provider == "audiocraft" {
            url.query_pairs_mut()
                .append_pair("filter", "base_model:adapter:facebook/musicgen-small");
        } else if matches!(
            provider,
            stable_audio::PROVIDER | heartmula::PROVIDER | minimax::PROVIDER
        ) {
            url.query_pairs_mut().append_pair("filter", "lora");
        } else {
            url.query_pairs_mut().append_pair("filter", "peft");
        }
        serde_json::from_slice::<Vec<SearchHit>>(
            &get(&client, root, url.as_str(), MAX_METADATA).await?,
        )?
        .into_iter()
        .map(|hit| hit.id)
        .filter(|id| repository_id(id) == Some(id.as_str()))
        .collect()
    };
    let candidates = futures_util::future::join_all(
        names
            .iter()
            .map(|name| repository(&client, root, name, None)),
    )
    .await;
    let mut result = Vec::new();
    for (name, repository) in names.into_iter().zip(candidates) {
        let repository = match repository {
            Ok(repository) => repository,
            Err(error) if exact.is_some() => return Err(error),
            Err(_) => continue,
        };
        let inspections = repository
            .siblings
            .iter()
            .filter_map(|file| {
                if provider == "yue2" {
                    safetensors_location(&file.rfilename)
                        .map(|(directory, file)| (directory, Some(file.to_owned())))
                } else if matches!(provider, stable_audio::PROVIDER | minimax::PROVIDER) {
                    if let Some(directory) = adapter_directory(&file.rfilename) {
                        Some((directory, None))
                    } else {
                        safetensors_location(&file.rfilename)
                            .map(|(directory, file)| (directory, Some(file.to_owned())))
                    }
                } else {
                    adapter_directory(&file.rfilename).map(|directory| (directory, None))
                }
            })
            .take(15)
            .map(|(directory, weights)| {
                inspect(
                    &client,
                    root,
                    &repository,
                    Source {
                        repository: name.clone(),
                        revision: repository.sha.clone(),
                        directory: directory.into(),
                        weights,
                    },
                    provider,
                )
            });
        result.extend(
            futures_util::future::join_all(inspections)
                .await
                .into_iter()
                .filter_map(|result| result.ok().map(|(adapter, _)| adapter)),
        );
    }
    Ok(result)
}

pub(super) async fn pinned(
    root: &std::path::Path,
    source: Source,
    provider: &str,
) -> Result<(Adapter, Vec<u8>)> {
    if repository_id(&source.repository) != Some(&source.repository[..])
        || !hex(&source.revision, 40)
        || !(source.directory.is_empty() || source.directory.split('/').all(component))
        || source.directory.len() > 350
        || source
            .weights
            .as_ref()
            .is_some_and(|file| !weight_file(file))
    {
        return Err(message("lora_invalid_source"));
    }
    let client = hugging_face::client()?;
    let repository = repository(&client, root, &source.repository, Some(&source.revision)).await?;
    inspect(&client, root, &repository, source, provider).await
}
