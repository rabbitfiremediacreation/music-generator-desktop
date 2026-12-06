use super::{digest, hex, Adapter, Source, CONFIG, WEIGHTS};
use crate::{
    catalog::hugging_face,
    error::{message, Result},
    hugging_face_token,
};
use reqwest::{Client, Url};
use serde::Deserialize;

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
) -> Result<(Adapter, Vec<u8>)> {
    let entry = repository
        .siblings
        .iter()
        .find(|file| adapter_directory(&file.rfilename) == Some(&source.directory[..]));
    let weights = entry
        .and_then(|file| file.lfs.as_ref().filter(|lfs| file.size == Some(lfs.size)))
        .filter(|lfs| hex(&lfs.sha256, 64) && (1..=4 * 1024_u64.pow(3)).contains(&lfs.size))
        .ok_or_else(|| message("lora_invalid_source"))?;
    let config = get(client, root, &source.file_url(CONFIG), MAX_CONFIG).await?;
    let parsed: Configuration = serde_json::from_slice(&config)?;
    let base = parsed
        .base_model_name_or_path
        .and_then(|name| {
            name.strip_prefix("ACE-Step/")
                .filter(|base| component(base) && base.starts_with("acestep-v15-"))
                .map(str::to_owned)
        })
        .filter(|_| {
            parsed.peft_type == "LORA"
                && (1..=1024).contains(&parsed.r)
                && (1..=4096).contains(&parsed.lora_alpha)
                && !parsed.use_dora
                && !parsed.use_rslora
                && !parsed.fan_in_fan_out
        });
    let adapter = Adapter {
        id: source.id(),
        source,
        license: repository.card.license.clone(),
        base,
        base_revision: parsed.revision,
        bytes: weights.size + config.len() as u64,
        weights_sha256: weights.sha256.clone(),
        config_sha256: digest(&config),
    };
    Ok((adapter, config))
}

pub(super) async fn search(root: &std::path::Path, query: &str) -> Result<Vec<Adapter>> {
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
        url.query_pairs_mut().extend_pairs([
            ("search", query),
            ("filter", "peft"),
            ("limit", "12"),
        ]);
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
            .filter_map(|file| adapter_directory(&file.rfilename))
            .take(15)
            .map(|directory| {
                inspect(
                    &client,
                    root,
                    &repository,
                    Source {
                        repository: name.clone(),
                        revision: repository.sha.clone(),
                        directory: directory.into(),
                    },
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

pub(super) async fn pinned(root: &std::path::Path, source: Source) -> Result<(Adapter, Vec<u8>)> {
    if repository_id(&source.repository) != Some(&source.repository[..])
        || !hex(&source.revision, 40)
        || !(source.directory.is_empty() || source.directory.split('/').all(component))
        || source.directory.len() > 350
    {
        return Err(message("lora_invalid_source"));
    }
    let client = hugging_face::client()?;
    let repository = repository(&client, root, &source.repository, Some(&source.revision)).await?;
    inspect(&client, root, &repository, source).await
}
