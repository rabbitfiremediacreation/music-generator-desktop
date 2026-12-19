use super::{
    adapter_directory, curated, ensure_offered, get, heartmula, hugging_face, inspect, minimax,
    repository, repository_id, safetensors_location, stable_audio, Adapter, Client, Error, Result,
    Source, MAX_METADATA,
};
use crate::{catalog::Selection, error::message};
use reqwest::Url;
use serde::Deserialize;
use std::{collections::HashSet, path::Path};

#[derive(Deserialize)]
struct SearchHit {
    id: String,
}

pub(in crate::lora) async fn search(
    root: &Path,
    query: &str,
    selection: &Selection,
) -> Result<Vec<Adapter>> {
    ensure_offered(&selection.provider)?;
    let query = query.trim();
    if query.is_empty() || query.len() > 150 {
        return Err(message("lora_invalid_source"));
    }
    let client = hugging_face::client()?;
    let exact = repository_id(query);
    let provider = selection.provider.as_str();
    let names = if let Some(name) = exact {
        vec![name.to_owned()]
    } else if query.contains('/') {
        return Err(message("lora_invalid_source"));
    } else {
        keyword_names(&client, root, query, selection).await?
    };
    let candidates = futures_util::future::join_all(
        names
            .iter()
            .map(|name| repository(&client, root, name, None)),
    )
    .await;
    let mut result = Vec::new();
    let mut transport_error = None;
    for (name, repository) in names.into_iter().zip(candidates) {
        let repository = match repository {
            Ok(repository) => repository,
            Err(error) if exact.is_some() => return Err(error),
            Err(error) => {
                remember_network_error(&mut transport_error, error);
                continue;
            }
        };
        let inspections = repository
            .siblings
            .iter()
            .filter_map(|file| locations(provider, &file.rfilename))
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
                        weights: weights.map(str::to_owned),
                        local: false,
                    },
                    provider,
                    None,
                )
            });
        for inspection in futures_util::future::join_all(inspections).await {
            match inspection {
                Ok((adapter, _)) => result.push(adapter),
                Err(error) => remember_network_error(&mut transport_error, error),
            }
        }
    }
    if result.is_empty() {
        if let Some(error) = transport_error {
            return Err(error);
        }
    }
    Ok(result)
}

fn locations<'a>(provider: &str, path: &'a str) -> Option<(&'a str, Option<&'a str>)> {
    let native = || safetensors_location(path).map(|(directory, file)| (directory, Some(file)));
    let peft = || adapter_directory(path).map(|directory| (directory, None));
    match provider {
        "yue2" => native(),
        stable_audio::PROVIDER | minimax::PROVIDER => peft().or_else(native),
        _ => peft(),
    }
}

fn remember_network_error(failure: &mut Option<Error>, error: Error) {
    if matches!(&error, Error::Http(cause) if cause.is_connect() || cause.is_timeout()
        || cause.is_body() || cause.status().is_some_and(|status| status.is_server_error()))
    {
        failure.get_or_insert(error);
    }
}

async fn keyword_names(
    client: &Client,
    root: &Path,
    query: &str,
    selection: &Selection,
) -> Result<Vec<String>> {
    let (tag, base) = keyword_filters(selection);
    let broad = query_repositories(client, root, query, tag, "12");
    let Some(base) = base else { return broad.await };
    let tag = format!("base_model:adapter:{base}");
    let (preferred, broad) =
        tokio::join!(query_repositories(client, root, query, &tag, "6"), broad);
    let preferred = preferred.unwrap_or_default();
    let broad = match broad {
        Ok(names) => names,
        Err(error) if preferred.is_empty() => return Err(error),
        Err(_) => Vec::new(),
    };
    let mut seen = HashSet::new();
    Ok(preferred
        .into_iter()
        .chain(broad)
        .filter(|name| seen.insert(name.clone()))
        .collect())
}

fn keyword_filters(selection: &Selection) -> (&'static str, Option<&'static str>) {
    let tag = match selection.provider.as_str() {
        "yue2" => "yue2",
        "diffrhythm2" => "diffrhythm",
        stable_audio::PROVIDER | heartmula::PROVIDER | minimax::PROVIDER => "lora",
        _ => "peft",
    };
    let base = match (selection.provider.as_str(), selection.synthesis.as_str()) {
        ("audiocraft", "musicgen-small") => Some("facebook/musicgen-small"),
        ("ace-step", _) => curated::ace_search_base(selection),
        _ => None,
    };
    (tag, base)
}

async fn query_repositories(
    client: &Client,
    root: &Path,
    query: &str,
    filter: &str,
    limit: &str,
) -> Result<Vec<String>> {
    let mut url = Url::parse("https://huggingface.co/api/models").expect("Hub API URL");
    url.query_pairs_mut()
        .extend_pairs([("search", query), ("limit", limit), ("filter", filter)]);
    Ok(serde_json::from_slice::<Vec<SearchHit>>(
        &get(client, root, url.as_str(), MAX_METADATA).await?,
    )?
    .into_iter()
    .map(|hit| hit.id)
    .filter(|id| repository_id(id) == Some(id.as_str()))
    .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keyword_preferences_follow_the_selected_checkpoint() {
        let mut selection = Selection {
            provider: "ace-step".into(),
            synthesis: "acestep-v15-sft-Q8_0.gguf".into(),
            language: "acestep-5Hz-lm-0.6B-Q8_0.gguf".into(),
        };
        assert_eq!(
            keyword_filters(&selection),
            ("peft", Some("ACE-Music/acestep-v15-sft"))
        );
        selection.synthesis = "acestep-v15-xl-sft-Q8_0.gguf".into();
        assert_eq!(
            keyword_filters(&selection),
            ("peft", Some("ACE-Music/acestep-v15-xl-sft"))
        );
        selection.synthesis = "acestep-v15-turbo-Q8_0.gguf".into();
        assert_eq!(keyword_filters(&selection), ("peft", None));
        selection.provider = "audiocraft".into();
        selection.synthesis = "magnet-small-30secs".into();
        assert_eq!(keyword_filters(&selection), ("peft", None));
        selection.synthesis = "musicgen-small".into();
        assert_eq!(
            keyword_filters(&selection),
            ("peft", Some("facebook/musicgen-small"))
        );
    }
}
