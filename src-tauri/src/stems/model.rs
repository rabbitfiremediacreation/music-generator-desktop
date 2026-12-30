use super::engine;
use crate::{
    download,
    error::{message, Result},
    manifest::Model,
    state::AppState,
    verification::ModelVerifier,
};
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use tokio_util::sync::CancellationToken;

pub const RATE: u32 = 44_100;
pub const ENGINE: &str = "demucs";
pub const ENGINE_VERSION: &str = "4.0.1";

#[derive(Clone, Serialize)]
pub struct Profile {
    pub id: &'static str,
    pub name: &'static str,
    pub author: &'static str,
    pub repository: &'static str,
    pub revision: &'static str,
    pub roles: &'static [&'static str],
    pub architecture: &'static str,
    pub engine: &'static str,
    pub engine_version: &'static str,
    pub code_license: &'static str,
    pub weights_license: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weights_license_url: Option<&'static str>,
    pub sample_rate: u32,
    pub input_channels: [u8; 2],
    pub backends: &'static [&'static str],
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_url: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recommended_vram_gb: Option<u32>,
    pub artifact: Artifact,
    pub configuration: Artifact,
}

#[derive(Clone, Copy, Serialize)]
pub struct Artifact {
    pub file: &'static str,
    pub bytes: u64,
    pub sha256: &'static str,
}

const PROFILES: [Profile; 3] = [
    profile(
        "htdemucs",
        "HTDemucs",
        "adefossez/HTDemucs",
        "cbc8a9b1a87023b7fd74e7b3412e6321c0eab003",
        &["drums", "bass", "other", "vocals"],
        Artifact {
            file: "955717e8.safetensors",
            bytes: 84_025_440,
            sha256: "d9fa14133cfcc034a6758923bb3a8ca9f8dfd0b582134643bbf83f72c17576dd",
        },
        Artifact {
            file: "htdemucs.yaml",
            bytes: 21,
            sha256: "239c445d0b14454d541ad8bd9bb271c9e536d267e8a4625208744cbb2e7bb66c",
        },
    ),
    profile(
        "htdemucs-6s",
        "HTDemucs 6s",
        "adefossez/HTDemucs-6s",
        "3c5ee475be622df764938de97e4281a7b07ffa58",
        &["drums", "bass", "other", "vocals", "guitar", "piano"],
        Artifact {
            file: "5c90dfd2.safetensors",
            bytes: 54_885_744,
            sha256: "d2a1745f0744721f6b8ca5bf469b67c651ea5ed1b52998cab033b2158609d411",
        },
        Artifact {
            file: "htdemucs_6s.yaml",
            bytes: 21,
            sha256: "207405151270af8fd81c2373c25d27950916682ac91dca7884a11ce13dad6f58",
        },
    ),
    mega53::PROFILE,
];

const fn profile(
    id: &'static str,
    name: &'static str,
    repository: &'static str,
    revision: &'static str,
    roles: &'static [&'static str],
    artifact: Artifact,
    configuration: Artifact,
) -> Profile {
    Profile {
        id,
        name,
        repository,
        revision,
        roles,
        artifact,
        configuration,
        author: "Meta Platforms, Inc. and Alexandre Défossez",
        architecture: "Hybrid Transformer Demucs",
        engine: ENGINE,
        engine_version: ENGINE_VERSION,
        code_license: "MIT",
        weights_license:
            "Upstream Demucs release; HF model card does not declare a separate license",
        weights_license_url: None,
        sample_rate: RATE,
        input_channels: [1, 2],
        backends: &["cpu", "mps", "cuda"],
        source_url: None,
        recommended_vram_gb: None,
    }
}

/// Subfolder of the models folder that holds verified separation checkpoints.
pub(crate) const MODEL_FOLDER: &str = "stem-separation";

pub fn get(id: &str) -> Result<&'static Profile> {
    PROFILES
        .iter()
        .find(|profile| profile.id == id)
        .ok_or_else(|| message("stem_model_unknown"))
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pin {
    pub model: String,
    pub repository: String,
    pub revision: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FilePin {
    pub file: String,
    pub bytes: u64,
    pub sha256: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) native_config: Option<serde_json::Value>,
}

impl FilePin {
    fn specification(&self) -> Model {
        Model {
            file: self.file.clone(),
            estimated_bytes: self.bytes,
            sha256: self.sha256.clone(),
            kind: "stem-separation".into(),
        }
    }

    fn valid(&self) -> bool {
        let maximum = if self.file.ends_with(".ckpt") {
            2 * 1024
        } else {
            256
        };
        (self.file.ends_with(".safetensors")
            || self.file.ends_with(".yaml")
            || self.file.ends_with(".ckpt"))
            && !self.file.starts_with('.')
            && self
                .file
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"_.-".contains(&byte))
            && self.sha256.len() == 64
            && self.sha256.bytes().all(|byte| byte.is_ascii_hexdigit())
            && (1..=maximum * 1024 * 1024).contains(&self.bytes)
    }

    pub fn folder(&self, models: &Path) -> PathBuf {
        models.join(MODEL_FOLDER).join(&self.sha256)
    }

    pub fn path(&self, models: &Path) -> PathBuf {
        self.folder(models).join(&self.file)
    }

    fn partial(&self, models: &Path) -> PathBuf {
        self.folder(models).join(format!("{}.part", self.file))
    }

    fn received(&self, models: &Path) -> u64 {
        if self.checked_path(models).is_err() {
            return 0;
        }
        self.path(models)
            .metadata()
            .or_else(|_| self.partial(models).metadata())
            .map_or(0, |metadata| metadata.len().min(self.bytes))
    }

    fn checked_path(&self, models: &Path) -> Result<PathBuf> {
        if !self.valid() || !models.is_absolute() {
            return Err(message("stem_model_path"));
        }
        let namespace = models.join(MODEL_FOLDER);
        let directory = self.folder(models);
        let file = self.path(models);
        let partial = self.partial(models);
        for (path, kind) in [
            (&namespace, true),
            (&directory, true),
            (&file, false),
            (&partial, false),
        ] {
            match path.symlink_metadata() {
                Ok(metadata) if (kind && metadata.is_dir()) || (!kind && metadata.is_file()) => {}
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                _ => return Err(message("stem_model_path")),
            }
        }
        Ok(file)
    }
}

impl Artifact {
    pub fn pinned(&self) -> FilePin {
        FilePin {
            file: self.file.into(),
            bytes: self.bytes,
            sha256: self.sha256.into(),
            native_config: None,
        }
    }
}

impl Profile {
    pub(crate) fn native_available(&self, state: &AppState) -> bool {
        super::native::Model::for_profile(self).is_some() && super::native::available(state)
    }

    pub(super) fn require_engine(&self, state: &AppState) -> Result<()> {
        if self.native_available(state) || engine::installed(state) {
            Ok(())
        } else {
            Err(message("stem_engine_missing"))
        }
    }

    pub fn is_mega53(&self) -> bool {
        self.engine == mega53::ENGINE
    }

    pub fn vocals_role(&self) -> &'static str {
        if self.is_mega53() {
            "vocal"
        } else {
            "vocals"
        }
    }

    pub(super) fn configuration(&self, pin: &Pin) -> Result<FilePin> {
        if self.is_mega53() {
            return mega53::release(pin)
                .map(|release| release.config.pinned())
                .ok_or_else(|| message("stem_model_unconfirmed"));
        }
        Ok(self.configuration.pinned())
    }

    fn files(&self, pin: &Pin, weights: &FilePin) -> Result<[FilePin; 2]> {
        if self.is_mega53()
            && mega53::release(pin).is_none_or(|release| release.weights.pinned() != *weights)
        {
            return Err(message("stem_model_unconfirmed"));
        }
        Ok([self.configuration(pin)?, weights.clone()])
    }

    pub fn pin(&self) -> Pin {
        Pin {
            model: self.id.into(),
            repository: self.repository.into(),
            revision: self.revision.into(),
        }
    }
}

#[derive(Clone, Serialize)]
pub struct Revision {
    #[serde(flatten)]
    pub pin: Pin,
    pub artifact: FilePin,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub configuration: Option<FilePin>,
}

#[derive(Serialize)]
pub struct Catalog {
    pub engine_ready: bool,
    pub pytorch_available: bool,
    pub python_required: bool,
    pub platform_supported: bool,
    pub accelerator: &'static str,
    pub cuda_available: bool,
    pub cuda_installed: bool,
    pub native_available: bool,
    pub preferred_engine: crate::types::StemEngine,
    pub models: Vec<ModelState>,
}

#[derive(Serialize)]
pub struct ModelState {
    #[serde(flatten)]
    pub profile: Profile,
    pub installed: Vec<Revision>,
    pub active: Option<Revision>,
    pub pending: Option<Revision>,
    pub status: &'static str,
    pub downloaded: u64,
    pub error: Option<String>,
}

fn revision(row: &rusqlite::Row<'_>, model: &str) -> rusqlite::Result<Revision> {
    let pin = Pin {
        model: model.into(),
        repository: row.get(0)?,
        revision: row.get(1)?,
    };
    Ok(Revision {
        configuration: mega53::release(&pin).map(|release| release.config.pinned()),
        pin,
        artifact: crate::db::parse_json(row.get(2)?)?,
    })
}

pub fn catalog(state: &AppState) -> Result<Catalog> {
    let settings = state.db.settings()?;
    let models_dir = Path::new(&settings.models_dir);
    let verifier = ModelVerifier::open(&state.db.root);
    let pytorch_available = engine::installed(state);
    let native_available = super::native::available(state);
    let engine_ready = pytorch_available || native_available;
    let transfers = PROFILES
        .iter()
        .map(|profile| state.runtime.is_transferring("stems", profile.id))
        .collect::<Vec<_>>();
    let con = state.db.lock();
    let mut installed = con.prepare(
        "SELECT repository,revision,artifact,active FROM stem_models WHERE model=?1 ORDER BY installed_at DESC",
    )?;
    let mut pending = con.prepare(
        "SELECT repository,revision,artifact,error FROM stem_model_transfers WHERE model=?1",
    )?;
    let mut models = Vec::new();
    for (profile, transferring) in PROFILES.iter().zip(transfers) {
        let revisions = installed
            .query_map([profile.id], |row| {
                Ok((revision(row, profile.id)?, row.get::<_, bool>(3)?))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        let active = revisions
            .iter()
            .find(|(_, active)| *active)
            .map(|(revision, _)| revision.clone());
        let (pending, error) = pending
            .query_row([profile.id], |row| {
                Ok((
                    Some(revision(row, profile.id)?),
                    row.get::<_, Option<String>>(3)?,
                ))
            })
            .optional()?
            .unwrap_or_default();
        let downloaded = pending.as_ref().map_or(0, |rev| {
            profile
                .files(&rev.pin, &rev.artifact)
                .into_iter()
                .flatten()
                .map(|file| file.received(models_dir))
                .sum()
        });
        let status = if !engine::supported() {
            "unsupported"
        } else if !pytorch_available && (!native_available || profile.is_mega53()) {
            "engine_missing_status"
        } else if transferring {
            "installing"
        } else if let Some(active) = &active {
            if profile
                .files(&active.pin, &active.artifact)
                .is_ok_and(|files| {
                    files
                        .iter()
                        .all(|file| artifact_verified(&verifier, file, models_dir))
                })
            {
                "ready"
            } else {
                "damaged"
            }
        } else if error.is_some() {
            "install_failed"
        } else if downloaded > 0 {
            "paused"
        } else {
            "available"
        };
        models.push(ModelState {
            profile: profile.clone(),
            installed: revisions
                .into_iter()
                .map(|(revision, _)| revision)
                .collect(),
            active,
            pending,
            status,
            downloaded,
            error,
        });
    }
    Ok(Catalog {
        engine_ready,
        python_required: engine::external_python_required(state),
        platform_supported: engine::supported(),
        accelerator: engine::accelerator(state),
        cuda_available: engine::cuda_available(),
        cuda_installed: engine::cuda_installed(state),
        native_available,
        pytorch_available,
        preferred_engine: if native_available && !pytorch_available {
            crate::types::StemEngine::AudioCpp
        } else if !native_available {
            crate::types::StemEngine::Pytorch
        } else {
            super::native::preference(settings.stem_engine)
        },
        models,
    })
}

fn artifact_verified(verifier: &ModelVerifier, artifact: &FilePin, models: &Path) -> bool {
    artifact
        .checked_path(models)
        .is_ok_and(|path| verifier.is_verified(&path, &artifact.sha256))
}

fn installed_file(state: &AppState, pin: &Pin) -> Result<Option<FilePin>> {
    state
        .db
        .lock()
        .query_row(
            "SELECT artifact FROM stem_models WHERE model=?1 AND repository=?2 AND revision=?3",
            params![pin.model, pin.repository, pin.revision],
            |row| crate::db::parse_json(row.get(0)?),
        )
        .optional()
        .map_err(Into::into)
}

fn shared_configuration(
    con: &rusqlite::Connection,
    profile: &Profile,
    pin: &Pin,
    include_pending: bool,
) -> Result<bool> {
    let config = profile.configuration(pin)?;
    let mut query = con.prepare(
        "SELECT repository,revision FROM stem_models WHERE model=?1 AND (NOT ?4 OR NOT(repository=?2 AND revision=?3))
         UNION ALL SELECT repository,revision FROM stem_model_transfers WHERE model=?1 AND ?4",
    )?;
    let mut rows = query.query(params![
        pin.model,
        pin.repository,
        pin.revision,
        include_pending
    ])?;
    while let Some(row) = rows.next()? {
        let other = Pin {
            model: pin.model.clone(),
            repository: row.get(0)?,
            revision: row.get(1)?,
        };
        if profile
            .configuration(&other)
            .is_ok_and(|file| file == config)
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The verified revision that new separations use.
pub(super) fn active_pin(state: &AppState, id: &str) -> Result<Pin> {
    let model = catalog(state)?
        .models
        .into_iter()
        .find(|model| model.profile.id == id)
        .ok_or_else(|| message("stem_model_unknown"))?;
    let active = model.active.filter(|_| model.status == "ready");
    Ok(active.ok_or_else(|| message("stem_model_missing"))?.pin)
}

pub fn require_pin(state: &AppState, pin: &Pin) -> Result<FilePin> {
    get(&pin.model)?.require_engine(state)?;
    installed_file(state, pin)?.ok_or_else(|| message("stem_model_missing"))
}

pub fn ready_file(state: &AppState, pin: &Pin) -> Result<FilePin> {
    let artifact = require_pin(state, pin)?;
    let models = state.db.settings()?.models_dir;
    let verifier = ModelVerifier::open(&state.db.root);
    if !get(&pin.model)?
        .files(pin, &artifact)?
        .iter()
        .all(|file| artifact_verified(&verifier, file, Path::new(&models)))
    {
        return Err(message("stem_model_damaged"));
    }
    Ok(artifact)
}

pub async fn verify(
    state: &AppState,
    pin: &Pin,
    cancel: &CancellationToken,
) -> Result<(PathBuf, FilePin)> {
    let artifact = require_pin(state, pin)?;
    let models = state.db.settings()?.models_dir;
    let models = Path::new(&models);
    let path = artifact.checked_path(models)?;
    let mut verifier = ModelVerifier::open(&state.db.root);
    for file in get(&pin.model)?.files(pin, &artifact)? {
        let path = file.checked_path(models)?;
        download::verify_model(&path, &file.specification(), &mut verifier, cancel, |_| {}).await?;
    }
    Ok((path, artifact))
}

pub fn activate(state: &AppState, pin: &Pin) -> Result<()> {
    ready_file(state, pin)?;
    let mut con = state.db.lock();
    let tx = con.transaction()?;
    tx.execute(
        "UPDATE stem_models SET active=0 WHERE model=?1",
        [&pin.model],
    )?;
    tx.execute(
        "UPDATE stem_models SET active=1 WHERE model=?1 AND repository=?2 AND revision=?3",
        params![pin.model, pin.repository, pin.revision],
    )?;
    tx.commit()?;
    Ok(())
}

mod hub;
mod install;
pub(crate) mod mega53;
mod removal;
pub use hub::{check_connection, search, update, Hit};
pub use install::{discard, install};
pub use removal::{removal, remove, Removal};
