//! The user's own acceptance of the Community License, checked before every download and start.
use super::{layout::Layout, release::MODEL_REVISION, PROVIDER};
use crate::error::{message, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{path::Path, sync::LazyLock};

/// Byte-identical copy of the license published with the pinned model revision, for offline reading.
const LICENSE: &str = include_str!("../../../licenses/ACE-Music-V1-Flash-LICENSE.txt");
const LICENSE_NAME: &str = "ACE Music v1 Flash Community License Agreement";
/// "Last revised" date of Exhibit A. Raise it when a relevant update becomes known.
const POLICY_REVISION: &str = "2026-12-08";
pub(crate) const REQUIRED: &str = "flash_consent_required";
/// What MCP and phone clients read instead of `REQUIRED`. They can neither see nor accept the license.
pub(crate) const REMOTE_HINT: &str = "ACE Music v1 Flash needs the user's agreement to its license. Only the desktop app can record it: choose ACE Music v1 Flash in the model picker on the computer and review the license there.";

static LICENSE_SHA256: LazyLock<String> =
    LazyLock::new(|| format!("{:x}", Sha256::digest(LICENSE.as_bytes())));

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Record {
    license: String,
    license_sha256: String,
    policy_revision: String,
    model_revision: String,
    accepted_at: String,
}

impl Record {
    /// A model release keeps its license version, so a different pin needs a new decision.
    fn is_current(&self) -> bool {
        self.license_sha256 == *LICENSE_SHA256
            && self.policy_revision == POLICY_REVISION
            && self.model_revision == MODEL_REVISION
    }
}

#[derive(Serialize)]
pub(crate) struct Terms {
    license: &'static str,
    text: &'static str,
    sha256: &'static str,
    policy_revision: &'static str,
    model_revision: &'static str,
    source_url: String,
    accepted: bool,
    record: Option<Record>,
}

fn read(layout: &Layout) -> Option<Record> {
    serde_json::from_slice(&std::fs::read(layout.consent()).ok()?).ok()
}

pub(crate) fn terms(layout: &Layout) -> Terms {
    let record = read(layout);
    Terms {
        license: LICENSE_NAME,
        text: LICENSE,
        sha256: &LICENSE_SHA256,
        policy_revision: POLICY_REVISION,
        model_revision: MODEL_REVISION,
        source_url: format!(
            "https://huggingface.co/ACE-Music/ACE-Music-V1-Flash/blob/{MODEL_REVISION}/LICENSE"
        ),
        accepted: record.as_ref().is_some_and(Record::is_current),
        record,
    }
}

/// Store the decision for exactly the text the dialog displayed.
pub(crate) fn accept(layout: &Layout, displayed_sha256: &str) -> Result<()> {
    if displayed_sha256 != *LICENSE_SHA256 {
        return Err(message("flash_terms_changed"));
    }
    let record = Record {
        license: LICENSE_NAME.into(),
        license_sha256: LICENSE_SHA256.clone(),
        policy_revision: POLICY_REVISION.into(),
        model_revision: MODEL_REVISION.into(),
        accepted_at: chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
    };
    std::fs::create_dir_all(layout.root())?;
    let temporary = layout.consent().with_extension("tmp");
    std::fs::write(&temporary, serde_json::to_vec_pretty(&record)?)?;
    std::fs::rename(temporary, layout.consent())?;
    Ok(())
}

pub(crate) fn reset(layout: &Layout) -> Result<()> {
    match std::fs::remove_file(layout.consent()) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(error.into()),
        _ => Ok(()),
    }
}

/// Gate for every entry point. Other providers pass without touching the consent file.
pub(crate) fn ensure(provider: &str, data: &Path) -> Result<()> {
    if provider != PROVIDER || read(&Layout::new(data)).is_some_and(|record| record.is_current()) {
        return Ok(());
    }
    Err(message(REQUIRED))
}

#[cfg(test)]
pub(crate) fn accept_for_test(data: &Path) {
    accept(&Layout::new(data), &LICENSE_SHA256).unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_license_is_the_published_text_with_its_policy() {
        assert_eq!(
            *LICENSE_SHA256,
            "a1a67b8bb86ac2b13a203a5029acf119c79b72f6e7c8715d848d5fe1316a4f16"
        );
        assert!(LICENSE.contains("Exhibit A: Acceptable Use Policy"));
        assert!(LICENSE.contains(&format!("Last revised: {POLICY_REVISION}")));
    }

    #[test]
    fn only_a_current_decision_about_the_displayed_text_opens_the_gate() {
        let data = tempfile::tempdir().unwrap();
        let layout = Layout::new(data.path());
        let gate = || ensure(PROVIDER, data.path());
        assert_eq!(gate().unwrap_err().to_string(), REQUIRED);
        assert!(ensure("ace-step", data.path()).is_ok());
        assert!(accept(&layout, "another text").is_err());
        assert!(gate().is_err());

        accept(&layout, &LICENSE_SHA256).unwrap();
        assert!(gate().is_ok());
        assert!(terms(&layout).accepted);

        let current = read(&layout).unwrap();
        for outdated in [
            Record {
                license_sha256: "0".repeat(64),
                ..current.clone()
            },
            Record {
                policy_revision: "2026-01-01".into(),
                ..current.clone()
            },
            Record {
                model_revision: "older".into(),
                ..current
            },
        ] {
            std::fs::write(layout.consent(), serde_json::to_vec(&outdated).unwrap()).unwrap();
            assert!(gate().is_err());
            assert!(!terms(&layout).accepted);
            assert_eq!(terms(&layout).record, Some(outdated));
        }
        std::fs::write(layout.consent(), b"damaged").unwrap();
        assert!(gate().is_err());

        accept(&layout, &LICENSE_SHA256).unwrap();
        reset(&layout).unwrap();
        reset(&layout).unwrap();
        assert!(gate().is_err());
    }
}
