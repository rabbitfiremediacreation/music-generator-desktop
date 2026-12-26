//! Highly experimental engines. Only Develop packages and local development builds offer them.
//! Sound effects are the exception: every build has their switch.
use crate::{
    catalog::{Asset, Catalog, ProviderProfile, Selection},
    db::Database,
    engine::progress::Progress,
    error::{message, Error, Result},
    text_budget::TextBudget,
    types::{GenerateRequest, Settings, UpdateStream},
};
use serde_json::Value;
use std::{
    env::consts::{ARCH, OS},
    path::Path,
};
use tokio_util::sync::CancellationToken;

pub mod acemusic_cpp;
mod call;
pub mod flash_vulkan;
mod models;
mod privacy;
mod report;
mod request;
mod song;
pub(crate) mod sound_effects;

use acemusic_cpp::Quantization;
pub use call::Permission;
use flash_vulkan::LanguageModel;

/// An engine with a switch of its own under Settings → Labs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum LabsEngine {
    FlashVulkan,
    AcemusicCpp,
}

impl LabsEngine {
    const ALL: [Self; 2] = [Self::FlashVulkan, Self::AcemusicCpp];

    /// The Labs engine that runs a model, or nothing for every other model.
    pub fn of(selection: &Selection) -> Option<Self> {
        Self::ALL.into_iter().find(|engine| match engine {
            Self::FlashVulkan => flash_vulkan::matches(selection),
            Self::AcemusicCpp => acemusic_cpp::matches(selection),
        })
    }

    /// Starts every error code of the engine.
    fn code(self) -> &'static str {
        match self {
            Self::FlashVulkan => "flash_vulkan",
            Self::AcemusicCpp => "acemusic_cpp",
        }
    }

    /// An error the interface has a text for.
    pub fn error(self, reason: &str) -> Error {
        message(format!("{}_{reason}", self.code()))
    }

    /// Whether a message is one of the engine's error codes.
    fn owns(self, message: &str) -> bool {
        message
            .strip_prefix(self.code())
            .is_some_and(|reason| reason.starts_with('_'))
    }

    /// Starts the names of the engine's files in the log folder.
    fn file_name(self) -> String {
        self.code().replace('_', "-")
    }

    /// Whether this build and computer offer the engine. No setting or client can change it.
    pub fn offered(self) -> bool {
        self.offered_in(
            crate::updates::bundled_stream(),
            cfg!(debug_assertions),
            OS,
            ARCH,
        )
    }

    fn offered_in(self, stream: UpdateStream, development: bool, os: &str, arch: &str) -> bool {
        let packaged = development || stream == UpdateStream::Develop;
        match (os, arch) {
            ("windows", "x86_64") => packaged,
            ("linux", "x86_64") => packaged && self == Self::AcemusicCpp,
            ("macos", "aarch64") => development,
            _ => false,
        }
    }

    fn switched_on(self, settings: &Settings) -> bool {
        match self {
            Self::FlashVulkan => settings.labs_flash_vulkan,
            Self::AcemusicCpp => settings.labs_acemusic_cpp,
        }
    }

    fn ensure_enabled(self, offered: bool, settings: &Settings) -> Result<()> {
        if !offered {
            return Err(self.error("unavailable"));
        }
        if !self.switched_on(settings) {
            return Err(self.error("disabled"));
        }
        Ok(())
    }
}

/// The ID of a model that a Labs engine runs.
fn selection(synthesis: String) -> Selection {
    Selection {
        provider: crate::flash::PROVIDER.into(),
        synthesis,
        language: String::new(),
    }
}

/// Whether this build and computer offer any Labs engine.
pub(crate) fn offered() -> bool {
    LabsEngine::ALL.into_iter().any(LabsEngine::offered)
}

/// Profiles kept apart from the public list, so no client can discover them or make them the default.
pub(crate) fn profiles(catalog: &Catalog) -> Vec<ProviderProfile> {
    let mut profiles = Vec::new();
    if LabsEngine::FlashVulkan.offered() {
        profiles.extend(flash_vulkan::profiles(catalog));
    }
    if LabsEngine::AcemusicCpp.offered() {
        profiles.extend(acemusic_cpp::profiles(catalog));
    }
    profiles
}

/// Model files that only Labs profiles use, kept apart for the same reason.
pub(crate) fn models() -> Vec<Asset> {
    if LabsEngine::AcemusicCpp.offered() {
        return acemusic_cpp::models();
    }
    Vec::new()
}

pub(crate) fn contains(selection: &Selection) -> bool {
    LabsEngine::of(selection).is_some()
}

/// Labs work needs a build that offers it and the user's switch. Other models pass.
pub(crate) fn ensure_enabled(settings: &Settings, selection: &Selection) -> Result<()> {
    LabsEngine::of(selection).map_or(Ok(()), |engine| {
        engine.ensure_enabled(engine.offered(), settings)
    })
}

/// Missing or damaged weights. Only the window of a Labs engine offers its models, so other models get another hint.
pub(crate) fn missing_models(selection: &Selection, otherwise: &str) -> Error {
    LabsEngine::of(selection).map_or_else(
        || message(otherwise),
        |engine| engine.error("model_missing"),
    )
}

/// Switch and license decision as they are now. Both can change while a start is prepared.
pub(crate) fn ensure_still_allowed(db: &Database, selection: &Selection) -> Result<()> {
    ensure_enabled(&db.settings()?, selection)?;
    crate::flash::consent::ensure(&selection.provider, &db.root)
}

/// Refuse options a Labs engine lacks before a song waits in the queue. Other models pass.
pub(crate) fn ensure_request(
    selection: &Selection,
    request: &GenerateRequest,
    caption: &str,
) -> Result<()> {
    match LabsEngine::of(selection) {
        Some(LabsEngine::FlashVulkan) => {
            flash_vulkan::EngineRequest::new(request, caption).map(|_| ())
        }
        Some(LabsEngine::AcemusicCpp) => {
            acemusic_cpp::EngineRequest::new(request, caption).map(|_| ())
        }
        None => Ok(()),
    }
}

/// Room for the texts of a song by the limit of its Labs engine. Other models have none here.
pub(crate) fn text_budget(
    selection: &Selection,
    request: &GenerateRequest,
    caption: &str,
) -> Option<TextBudget> {
    LabsEngine::of(selection).map(|engine| match engine {
        LabsEngine::FlashVulkan => flash_vulkan::text_budget(request, caption),
        LabsEngine::AcemusicCpp => acemusic_cpp::text_budget(request, caption),
    })
}

/// Render a queued song with its Labs engine.
pub(crate) async fn generate(
    db: &Database,
    executable: &Path,
    settings: &Settings,
    selection: &Selection,
    params: &Value,
    cancel: &CancellationToken,
    progress: impl Fn(Progress),
) -> Result<(Vec<u8>, String, Value)> {
    let (data, allowed) = (&db.root, || ensure_still_allowed(db, selection));
    if let Some(quantization) = Quantization::of(selection) {
        return acemusic_cpp::generate(
            executable,
            data,
            settings,
            quantization,
            params,
            &allowed,
            cancel,
            progress,
        )
        .await;
    }
    let language_model =
        LanguageModel::of(selection).ok_or_else(|| message("Unknown model profile"))?;
    flash_vulkan::generate(
        executable,
        data,
        settings,
        language_model,
        params,
        &allowed,
        cancel,
        progress,
    )
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use LabsEngine::{AcemusicCpp, FlashVulkan};

    const STREAMS: [UpdateStream; 3] = [
        UpdateStream::Stable,
        UpdateStream::Daily,
        UpdateStream::Develop,
    ];
    const WINDOWS: (&str, &str) = ("windows", "x86_64");
    const LINUX: (&str, &str) = ("linux", "x86_64");
    const MAC: (&str, &str) = ("macos", "aarch64");

    /// Stable and Daily packages offer nothing, whatever the engine and computer.
    #[test]
    fn only_develop_packages_offer_labs_engines() {
        for stream in STREAMS {
            let develop = stream == UpdateStream::Develop;
            let released =
                |engine: LabsEngine, (os, arch)| engine.offered_in(stream, false, os, arch);
            for engine in LabsEngine::ALL {
                assert_eq!(released(engine, WINDOWS), develop);
                assert!(!released(engine, MAC), "macOS packages never contain it");
            }
            assert_eq!(released(AcemusicCpp, LINUX), develop);
            assert!(!released(FlashVulkan, LINUX));
        }
    }

    #[test]
    fn development_builds_offer_labs_engines_on_their_platforms() {
        let development = |engine: LabsEngine, (os, arch)| {
            engine.offered_in(UpdateStream::Stable, true, os, arch)
        };
        for engine in LabsEngine::ALL {
            assert!(development(engine, WINDOWS));
            assert!(development(engine, MAC));
            for other in [
                ("windows", "aarch64"),
                ("linux", "aarch64"),
                ("macos", "x86_64"),
            ] {
                assert!(!development(engine, other), "{other:?}");
            }
        }
        assert!(development(AcemusicCpp, LINUX));
        assert!(!development(FlashVulkan, LINUX));
    }

    #[test]
    fn a_saved_switch_does_not_bring_an_engine_into_other_builds() {
        let on = Settings {
            labs_flash_vulkan: true,
            labs_acemusic_cpp: true,
            ..Default::default()
        };
        for engine in LabsEngine::ALL {
            let refusal = |offered, settings: &Settings| {
                let refused = engine.ensure_enabled(offered, settings);
                refused.map_err(|error| error.to_string())
            };
            let code = |reason| Err(engine.error(reason).to_string());
            assert_eq!(refusal(true, &Settings::default()), code("disabled"));
            assert_eq!(refusal(true, &on), Ok(()));
            assert_eq!(refusal(false, &on), code("unavailable"));
        }
    }

    #[test]
    fn each_engine_has_its_own_switch() {
        let settings = Settings {
            labs_acemusic_cpp: true,
            ..Default::default()
        };
        assert!(AcemusicCpp.ensure_enabled(true, &settings).is_ok());
        assert!(FlashVulkan.ensure_enabled(true, &settings).is_err());
    }

    #[test]
    fn other_models_do_not_depend_on_a_switch() {
        let settings = Settings::default();
        let selection = Selection::from_settings(&settings);
        assert!(ensure_enabled(&settings, &selection).is_ok());
    }

    #[test]
    fn labs_profiles_and_files_are_never_part_of_the_public_catalog() {
        let catalog = crate::catalog::catalog();
        assert_eq!(catalog.labs.is_empty(), !offered());
        assert_eq!(catalog.labs_models.is_empty(), !AcemusicCpp.offered());
        assert!(!catalog
            .profiles
            .iter()
            .any(|profile| contains(&profile.selection)));
        let published = serde_json::to_string(&catalog).unwrap();
        for private in [
            "ace-music-flash-vulkan",
            "acemusic-cpp",
            "Serveurperso/ACE-Music",
        ] {
            assert!(!published.contains(private), "{private}");
        }
    }
}
