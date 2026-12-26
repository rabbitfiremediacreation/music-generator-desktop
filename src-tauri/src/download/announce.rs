use super::{verification_progress, DownloadProgress};
use crate::{manifest::Model, verification::ModelVerifier};
use std::path::Path;

/// Report every unfinished file before the first one starts, so the overall size is known early.
pub(crate) fn announce<'a>(
    root: &Path,
    models: impl IntoIterator<Item = &'a Model>,
    verifier: &ModelVerifier,
    progress: &impl Fn(DownloadProgress),
) {
    for model in models {
        let target = root.join(&model.file);
        if verifier.is_verified(&target, &model.sha256) {
            continue;
        }
        if target.is_file() {
            verification_progress(model, progress)(0, model.estimated_bytes);
            continue;
        }
        let partial = root.join(format!("{}.part", model.file)).metadata();
        let downloaded = partial.map_or(0, |file| file.len());
        progress(DownloadProgress {
            file: model.file.clone(),
            phase: "downloading",
            downloaded: downloaded.min(model.estimated_bytes),
            total: model.estimated_bytes,
            bytes_per_second: 0,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use tokio_util::sync::CancellationToken;

    #[tokio::test]
    async fn only_unfinished_files_are_announced_with_their_saved_bytes() {
        use sha2::{Digest, Sha256};
        let folder = tempfile::tempdir().unwrap();
        let root = folder.path();
        let models = ["verified", "present", "partial", "missing"].map(|file| Model {
            file: file.into(),
            estimated_bytes: 6,
            sha256: format!("{:x}", Sha256::digest(b"abcdef")),
            kind: "required".into(),
        });
        for file in ["verified", "present"] {
            std::fs::write(root.join(file), b"abcdef").unwrap();
        }
        std::fs::write(root.join("partial.part"), b"abc").unwrap();
        let mut verifier = ModelVerifier::open(root);
        let (path, cancel) = (root.join("verified"), CancellationToken::new());
        let check = verifier.verify(&path, &models[0].sha256, &cancel, |_, _| {});
        check.await.unwrap();

        let reports = RefCell::new(Vec::new());
        announce(root, &models, &verifier, &|report: DownloadProgress| {
            let state = (report.file, report.phase, report.downloaded, report.total);
            reports.borrow_mut().push(state);
        });
        let expected = [
            ("present", "verifying", 0, 6),
            ("partial", "downloading", 3, 6),
            ("missing", "downloading", 0, 6),
        ];
        let expected = expected.map(|(file, phase, done, total)| (file.into(), phase, done, total));
        assert_eq!(reports.into_inner(), expected);
    }
}
