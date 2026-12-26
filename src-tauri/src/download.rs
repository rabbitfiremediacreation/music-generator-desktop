use crate::{
    error::{message, Error, Result},
    manifest::Model,
    verification::{ModelVerifier, Verification},
};
use futures_util::StreamExt;
use reqwest::{
    header::{CONTENT_RANGE, RANGE},
    RequestBuilder, StatusCode,
};
use std::{
    path::{Path, PathBuf},
    time::{Duration, Instant},
};
use tokio::io::AsyncWriteExt;
use tokio_util::sync::CancellationToken;

mod announce;
mod events;
mod overall;
pub(crate) mod queue;
pub(crate) use announce::announce;
pub(crate) use events::ProgressEvents;

/// State of a single file.
pub struct DownloadProgress {
    pub file: String,
    pub phase: &'static str,
    pub downloaded: u64,
    pub total: u64,
    pub bytes_per_second: u64,
}

impl DownloadProgress {
    /// The file is checked and needs no more work, also if another operation finished it.
    pub(crate) fn complete(file: &str, bytes: u64) -> Self {
        Self {
            file: file.into(),
            phase: "verifying",
            downloaded: bytes,
            total: bytes,
            bytes_per_second: 0,
        }
    }
}

pub(crate) fn client() -> Result<reqwest::Client> {
    let redirects = reqwest::redirect::Policy::default();
    Ok(reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(30))
        .read_timeout(Duration::from_secs(60))
        .redirect(reqwest::redirect::Policy::custom(move |attempt| {
            if attempt.url().scheme() != "https"
                && attempt
                    .previous()
                    .last()
                    .is_some_and(|url| url.scheme() == "https")
            {
                return attempt.error("Download redirect must preserve HTTPS");
            }
            redirects.redirect(attempt)
        }))
        .build()?)
}

// A partial response is only appendable when its start and declared size agree.
pub fn range_total(value: &str, offset: u64) -> Option<u64> {
    let (range, total) = value.strip_prefix("bytes ")?.split_once('/')?;
    let (start, end) = range.split_once('-')?;
    let start: u64 = start.parse().ok()?;
    let end: u64 = end.parse().ok()?;
    let total: u64 = total.parse().ok()?;
    (start == offset && end >= start && end < total).then_some(total)
}

pub fn ensure_space(root: &Path, bytes: u64) -> Result<()> {
    let available = fs2::available_space(root).map_err(|error| {
        message(format!(
            "Could not check free disk space in \"{}\": {error}",
            root.display()
        ))
    })?;
    check_space(root, bytes, available)
}

fn check_space(root: &Path, required: u64, available: u64) -> Result<()> {
    if available < required {
        return Err(message(format!(
            "Not enough free disk space in \"{}\": required {required} bytes ({:.1} MiB), available {available} bytes ({:.1} MiB)",
            root.display(),
            required as f64 / (1024.0 * 1024.0),
            available as f64 / (1024.0 * 1024.0),
        )));
    }
    Ok(())
}

pub(crate) fn verification_progress<'a>(
    model: &'a Model,
    progress: &'a impl Fn(DownloadProgress),
) -> impl Fn(u64, u64) + 'a {
    move |downloaded, total| {
        progress(DownloadProgress {
            file: model.file.clone(),
            phase: "verifying",
            downloaded,
            total,
            bytes_per_second: 0,
        })
    }
}

pub async fn verify_model(
    path: &Path,
    model: &Model,
    verifier: &mut ModelVerifier,
    cancel: &CancellationToken,
    progress: impl Fn(DownloadProgress),
) -> Result<()> {
    if path.metadata()?.len() != model.estimated_bytes
        || verifier
            .verify(
                path,
                &model.sha256,
                cancel,
                verification_progress(model, &progress),
            )
            .await?
            == Verification::Invalid
    {
        return Err(message(format!(
            "{} failed verification. Replace the damaged file before retrying.",
            model.file
        )));
    }
    if cancel.is_cancelled() {
        return Err(Error::Cancelled);
    }
    Ok(())
}

pub async fn download_model(
    client: &reqwest::Client,
    url: &str,
    root: &Path,
    model: &Model,
    verifier: &mut ModelVerifier,
    cancel: &CancellationToken,
    progress: impl Fn(DownloadProgress),
) -> Result<PathBuf> {
    fetch(
        || Ok(client.get(url)),
        None,
        root,
        model,
        verifier,
        cancel,
        progress,
    )
    .await
}

pub async fn download_pinned_model(
    client: &reqwest::Client,
    url: &str,
    root: &Path,
    model: &Model,
    verifier: &mut ModelVerifier,
    cancel: &CancellationToken,
    progress: impl Fn(DownloadProgress),
) -> Result<PathBuf> {
    fetch(
        || Ok(client.get(url)),
        Some(model.estimated_bytes),
        root,
        model,
        verifier,
        cancel,
        progress,
    )
    .await
}

/// One byte range of a larger remote file, stored behind a prefix that the app supplies.
pub(crate) struct Excerpt<'a> {
    pub prefix: &'a [u8],
    pub first: u64,
}

impl Excerpt<'_> {
    /// Remote position of the byte at `offset` in the local file.
    fn position(&self, offset: u64) -> u64 {
        self.first + offset - self.prefix.len() as u64
    }
}

struct Remote<'a, R> {
    request: R,
    pinned_bytes: Option<u64>,
    excerpt: Option<Excerpt<'a>>,
}

pub(crate) async fn fetch(
    request: impl FnOnce() -> Result<RequestBuilder>,
    pinned_bytes: Option<u64>,
    root: &Path,
    model: &Model,
    verifier: &mut ModelVerifier,
    cancel: &CancellationToken,
    progress: impl Fn(DownloadProgress),
) -> Result<PathBuf> {
    let remote = Remote {
        request,
        pinned_bytes,
        excerpt: None,
    };
    transfer(remote, root, model, verifier, cancel, progress).await
}

/// Download only the excerpt. Size and checksum of `model` describe the finished local file.
pub(crate) async fn fetch_excerpt(
    request: impl FnOnce() -> Result<RequestBuilder>,
    excerpt: Excerpt<'_>,
    root: &Path,
    model: &Model,
    verifier: &mut ModelVerifier,
    cancel: &CancellationToken,
    progress: impl Fn(DownloadProgress),
) -> Result<PathBuf> {
    let remote = Remote {
        request,
        pinned_bytes: Some(model.estimated_bytes),
        excerpt: Some(excerpt),
    };
    transfer(remote, root, model, verifier, cancel, progress).await
}

async fn transfer<R: FnOnce() -> Result<RequestBuilder>>(
    remote: Remote<'_, R>,
    root: &Path,
    model: &Model,
    verifier: &mut ModelVerifier,
    cancel: &CancellationToken,
    progress: impl Fn(DownloadProgress),
) -> Result<PathBuf> {
    if cancel.is_cancelled() {
        return Err(Error::Cancelled);
    }
    tokio::fs::create_dir_all(root).await?;
    let canonical = root.canonicalize()?;
    let target = canonical.join(&model.file);
    if verifier.is_verified(&target, &model.sha256)
        && remote
            .pinned_bytes
            .is_none_or(|bytes| target.metadata().is_ok_and(|file| file.len() == bytes))
    {
        return Ok(root.join(&model.file));
    }
    let task = queue::Task::begin(&model.file, model.estimated_bytes, cancel);
    let result = async {
        let _permit = task.acquire(&target).await?;
        fetch_file(
            remote,
            root,
            model,
            verifier,
            task.cancellation(),
            |update| {
                task.progress(&update);
                progress(update);
            },
        )
        .await
    }
    .await;
    if result.is_ok() {
        progress(DownloadProgress::complete(
            &model.file,
            model.estimated_bytes,
        ));
    }
    task.finish(&result);
    result
}

async fn fetch_file<R: FnOnce() -> Result<RequestBuilder>>(
    remote: Remote<'_, R>,
    root: &Path,
    model: &Model,
    verifier: &mut ModelVerifier,
    cancel: &CancellationToken,
    progress: impl Fn(DownloadProgress),
) -> Result<PathBuf> {
    let Remote {
        request,
        pinned_bytes,
        excerpt,
    } = remote;
    let target = root.join(&model.file);
    if let Some(parent) = target.parent() {
        tokio::fs::create_dir_all(parent).await?;
    }
    let verify_progress = verification_progress(model, &progress);
    if target.exists() {
        if pinned_bytes.is_some() {
            verify_model(&target, model, verifier, cancel, &progress).await?;
            return Ok(target);
        }
        if verifier
            .verify(&target, &model.sha256, cancel, &verify_progress)
            .await?
            != Verification::Invalid
        {
            return Ok(target);
        }
        return Err(message(format!("{} failed verification. Choose a different model folder or remove the damaged file before retrying.", model.file)));
    }
    let partial = root.join(format!("{}.part", model.file));
    let mut offset = tokio::fs::metadata(&partial)
        .await
        .map(|m| m.len())
        .unwrap_or(0);
    if let Some(size) = pinned_bytes.filter(|size| offset >= *size) {
        if offset == size
            && verifier
                .verify(&partial, &model.sha256, cancel, &verify_progress)
                .await?
                != Verification::Invalid
        {
            if cancel.is_cancelled() {
                return Err(Error::Cancelled);
            }
            verifier.promote(&partial, &target)?;
            return Ok(target);
        }
        tokio::fs::remove_file(&partial).await?;
        offset = 0;
    }
    let (first, range) = match &excerpt {
        None => (offset, format!("bytes={offset}-")),
        Some(excerpt) => {
            let prefix = excerpt.prefix.len() as u64;
            if offset < prefix {
                tokio::fs::write(&partial, excerpt.prefix).await?;
                offset = prefix;
            }
            let first = excerpt.position(offset);
            let last = excerpt.position(model.estimated_bytes) - 1;
            (first, format!("bytes={first}-{last}"))
        }
    };
    let request = request()?.header(RANGE, range);
    let response = tokio::select! {
        _ = cancel.cancelled() => return Err(Error::Cancelled),
        response = request.send() => response.map_err(reqwest::Error::without_url)?,
    };
    // A fully downloaded .part may remain after cancellation during checksum verification.
    if response.status() == StatusCode::RANGE_NOT_SATISFIABLE && offset > 0 {
        if verifier
            .verify(&partial, &model.sha256, cancel, &verify_progress)
            .await?
            != Verification::Invalid
        {
            if cancel.is_cancelled() {
                return Err(Error::Cancelled);
            }
            verifier.promote(&partial, &target)?;
            return Ok(target);
        }
        tokio::fs::remove_file(&partial).await?;
        return Err(message(
            "Partial download is invalid; retry to download from the beginning",
        ));
    }
    if matches!(
        response.status(),
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN
    ) && crate::hugging_face_token::is_hub(response.url())
    {
        return Err(message("hf_download_auth"));
    }
    let response = response
        .error_for_status()
        .map_err(reqwest::Error::without_url)?;
    let (append, total) = if response.status() == StatusCode::PARTIAL_CONTENT {
        let total = response
            .headers()
            .get(CONTENT_RANGE)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| range_total(v, first))
            .ok_or_else(|| message("Invalid Content-Range; refusing to append download"))?;
        let total = if excerpt.is_some() {
            model.estimated_bytes
        } else {
            total
        };
        (true, total)
    } else if response.status() == StatusCode::OK && excerpt.is_none() {
        (
            false,
            response.content_length().unwrap_or(model.estimated_bytes),
        )
    } else {
        return Err(message("Unexpected download response"));
    };
    if pinned_bytes.is_some_and(|size| size != total) {
        return Err(message(format!(
            "Unexpected download size for {}",
            model.file
        )));
    }
    let mut downloaded = if append { offset } else { 0 };
    ensure_space(
        root,
        total
            .saturating_sub(downloaded)
            .saturating_add(64 * 1024 * 1024),
    )?;
    let mut file = tokio::fs::OpenOptions::new()
        .create(true)
        .write(true)
        .append(append)
        .truncate(!append)
        .open(&partial)
        .await?;
    let mut stream = response.bytes_stream();
    let start = Instant::now();
    let initial = downloaded;
    let mut last = Instant::now();
    let report_download = |downloaded| {
        progress(DownloadProgress {
            file: model.file.clone(),
            phase: "downloading",
            downloaded,
            total,
            bytes_per_second: ((downloaded - initial) as f64
                / start.elapsed().as_secs_f64().max(0.01)) as u64,
        });
    };
    report_download(downloaded);
    loop {
        let chunk = tokio::select! { _ = cancel.cancelled() => { file.flush().await?; return Err(Error::Cancelled); }, chunk = stream.next() => chunk };
        let Some(chunk) = chunk else {
            break;
        };
        let chunk = chunk.map_err(reqwest::Error::without_url)?;
        downloaded += chunk.len() as u64;
        if pinned_bytes.is_some_and(|size| downloaded > size) {
            return Err(message(format!(
                "Download exceeded the pinned size for {}",
                model.file
            )));
        }
        file.write_all(&chunk).await?;
        if last.elapsed().as_millis() >= 200 {
            report_download(downloaded);
            last = Instant::now();
        }
    }
    file.flush().await?;
    file.sync_all().await?;
    drop(file);
    if pinned_bytes.is_some_and(|size| size != downloaded) {
        return Err(message(format!(
            "Incomplete download for {}; resume the download",
            model.file
        )));
    }
    if verifier
        .verify(&partial, &model.sha256, cancel, &verify_progress)
        .await?
        == Verification::Invalid
    {
        tokio::fs::remove_file(&partial).await?;
        return Err(message(format!(
            "Checksum mismatch for {}; retry the download",
            model.file
        )));
    }
    if cancel.is_cancelled() {
        return Err(Error::Cancelled);
    }
    verifier.promote(&partial, &target)?;
    Ok(target)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn authenticated_resume_drops_credentials_at_the_redirect_destination() {
        use axum::{
            http::{header::AUTHORIZATION, HeaderMap},
            response::Redirect,
            routing::get,
            Router,
        };
        use sha2::{Digest, Sha256};

        let cdn = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let cdn_url = format!("http://{}/file", cdn.local_addr().unwrap());
        let cdn_task = tokio::spawn(async move {
            let routes = Router::new().route(
                "/file",
                get(|headers: HeaderMap| async move {
                    assert!(!headers.contains_key(AUTHORIZATION));
                    assert_eq!(headers[RANGE], "bytes=3-");
                    (
                        StatusCode::PARTIAL_CONTENT,
                        [(CONTENT_RANGE, "bytes 3-5/6")],
                        "def",
                    )
                }),
            );
            axum::serve(cdn, routes).await.unwrap();
        });
        let hub = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let hub_url = format!("http://{}/model", hub.local_addr().unwrap());
        let hub_task = tokio::spawn(async move {
            let routes = Router::new().route(
                "/model",
                get(move |headers: HeaderMap| {
                    let cdn_url = cdn_url.clone();
                    async move {
                        assert_eq!(headers[AUTHORIZATION], "Bearer hf_test-example");
                        assert_eq!(headers[RANGE], "bytes=3-");
                        Redirect::temporary(&cdn_url)
                    }
                }),
            );
            axum::serve(hub, routes).await.unwrap();
        });

        let root = tempfile::tempdir().unwrap();
        let root = root.path();
        let client = client().unwrap();
        let model = Model {
            file: "model.gguf".into(),
            estimated_bytes: 6,
            sha256: format!("{:x}", Sha256::digest(b"abcdef")),
            kind: "required".into(),
        };
        std::fs::write(root.join("model.gguf.part"), b"abc").unwrap();
        let result = fetch(
            || Ok(client.get(hub_url).bearer_auth("hf_test-example")),
            Some(model.estimated_bytes),
            root,
            &model,
            &mut ModelVerifier::open(root),
            &CancellationToken::new(),
            |_| {},
        )
        .await;
        hub_task.abort();
        cdn_task.abort();
        assert_eq!(std::fs::read(result.unwrap()).unwrap(), b"abcdef");
    }

    #[tokio::test]
    async fn corrupt_resume_is_never_promoted() {
        use axum::{http::HeaderMap, routing::get, Router};
        use sha2::{Digest, Sha256};

        let server = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}/model", server.local_addr().unwrap());
        let task = tokio::spawn(async move {
            let app = Router::new().route(
                "/model",
                get(|headers: HeaderMap| async move {
                    assert_eq!(headers[RANGE], "bytes=3-");
                    (
                        StatusCode::PARTIAL_CONTENT,
                        [(CONTENT_RANGE, "bytes 3-5/6")],
                        "def",
                    )
                }),
            );
            axum::serve(server, app).await.unwrap();
        });
        let root = tempfile::tempdir().unwrap();
        let root = root.path();
        let model = Model {
            file: "weights.safetensors".into(),
            estimated_bytes: 6,
            sha256: format!("{:x}", Sha256::digest(b"abcdef")),
            kind: "stem-separation".into(),
        };
        std::fs::write(root.join("weights.safetensors.part"), b"bad").unwrap();
        let result = download_pinned_model(
            &client().unwrap(),
            &url,
            root,
            &model,
            &mut ModelVerifier::open(root),
            &CancellationToken::new(),
            |_| {},
        )
        .await;
        task.abort();
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("Checksum mismatch"));
        assert!(!root.join("weights.safetensors").exists());
        assert!(!root.join("weights.safetensors.part").exists());
    }

    const REMOTE: &[u8] = b"voices[models]rest";
    const PREFIX: &[u8] = b"header:";

    /// Fetch the bytes `[models]` behind the prefix, starting from `partial`.
    async fn excerpt(partial: Option<&[u8]>, ranges: bool) -> (Result<PathBuf>, tempfile::TempDir) {
        use axum::{body::Bytes, http::HeaderMap, response::IntoResponse, routing::get, Router};
        use sha2::{Digest, Sha256};

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}/file", listener.local_addr().unwrap());
        let answer = move |headers: HeaderMap| async move {
            if !ranges {
                return Bytes::from_static(REMOTE).into_response();
            }
            let range = headers[RANGE].to_str().unwrap();
            let (first, last) = range["bytes=".len()..].split_once('-').unwrap();
            let (first, last) = (first.parse().unwrap(), last.parse::<usize>().unwrap());
            assert_eq!(last, 13);
            let content = format!("bytes {first}-{last}/{}", REMOTE.len());
            let part = Bytes::from_static(&REMOTE[first..=last]);
            (
                StatusCode::PARTIAL_CONTENT,
                [(CONTENT_RANGE, content)],
                part,
            )
                .into_response()
        };
        let task = tokio::spawn(async move {
            let routes = Router::new().route("/file", get(answer));
            axum::serve(listener, routes).await.unwrap();
        });
        let root = tempfile::tempdir().unwrap();
        if let Some(partial) = partial {
            std::fs::write(root.path().join("base.part"), partial).unwrap();
        }
        let expected = b"header:[models]";
        let model = Model {
            file: "base".into(),
            estimated_bytes: expected.len() as u64,
            sha256: format!("{:x}", Sha256::digest(expected)),
            kind: "required".into(),
        };
        let client = client().unwrap();
        let result = fetch_excerpt(
            || Ok(client.get(url)),
            Excerpt {
                prefix: PREFIX,
                first: 6,
            },
            root.path(),
            &model,
            &mut ModelVerifier::open(root.path()),
            &CancellationToken::new(),
            |progress| assert_eq!(progress.total, model.estimated_bytes),
        )
        .await;
        task.abort();
        (result, root)
    }

    #[tokio::test]
    async fn excerpt_joins_the_prefix_and_only_the_requested_bytes() {
        for partial in [
            None,
            Some(b"hea".as_slice()),
            Some(PREFIX),
            Some(b"header:[mod"),
        ] {
            let (result, _root) = excerpt(partial, true).await;
            assert_eq!(std::fs::read(result.unwrap()).unwrap(), b"header:[models]");
        }
    }

    #[tokio::test]
    async fn excerpt_refuses_the_whole_file_and_a_damaged_partial() {
        let (whole, root) = excerpt(None, false).await;
        assert!(whole.is_err());
        assert_eq!(
            std::fs::read(root.path().join("base.part")).unwrap(),
            PREFIX
        );
        let (damaged, root) = excerpt(Some(b"HEADER:[mod"), true).await;
        assert!(damaged.unwrap_err().to_string().contains("Checksum"));
        assert!(!root.path().join("base").exists());
    }

    #[test]
    fn disk_space_boundary_and_diagnostics() {
        let root = Path::new("CUDA data/Größe");
        assert!(check_space(root, 1024, 1024).is_ok());
        assert!(check_space(root, 1024, 1025).is_ok());
        let error = check_space(root, 1024, 1023).unwrap_err().to_string();
        assert!(error.contains(&root.display().to_string()));
        assert!(error.contains("required 1024 bytes"));
        assert!(error.contains("available 1023 bytes"));
        assert!(check_space(root, u64::MAX, u64::MAX - 1).is_err());
        assert!(check_space(root, 0, 0).is_ok());
    }
}
