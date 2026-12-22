//! Highly experimental engines. Only Develop packages and local development builds offer them.
use crate::{
    catalog::{Catalog, ProviderProfile, Selection},
    db::Database,
    error::{message, Result},
    types::{GenerateRequest, Settings, UpdateStream},
};
use std::env::consts::{ARCH, OS};

pub mod flash_vulkan;

/// Whether this build and computer offer Labs engines. No setting or client can change it.
pub(crate) fn offered() -> bool {
    offered_in(
        crate::updates::bundled_stream(),
        cfg!(debug_assertions),
        OS,
        ARCH,
    )
}

fn offered_in(stream: UpdateStream, development: bool, os: &str, arch: &str) -> bool {
    match (os, arch) {
        ("windows", "x86_64") => development || stream == UpdateStream::Develop,
        ("macos", "aarch64") => development,
        _ => false,
    }
}

/// Profiles kept apart from the public list, so no client can discover them or make them the default.
pub(crate) fn profiles(catalog: &Catalog) -> Vec<ProviderProfile> {
    if !offered() {
        return Vec::new();
    }
    flash_vulkan::profile(catalog).into_iter().collect()
}

pub(crate) fn contains(selection: &Selection) -> bool {
    flash_vulkan::matches(selection)
}

/// Labs work needs a build that offers it and the user's switch. Other models pass.
pub(crate) fn ensure_enabled(settings: &Settings, selection: &Selection) -> Result<()> {
    ensure_enabled_in(offered(), settings, selection)
}

fn ensure_enabled_in(offered: bool, settings: &Settings, selection: &Selection) -> Result<()> {
    if !contains(selection) {
        return Ok(());
    }
    if !offered {
        return Err(message("flash_vulkan_unavailable"));
    }
    if !settings.labs_flash_vulkan {
        return Err(message("flash_vulkan_disabled"));
    }
    Ok(())
}

/// Switch and license decision as they are now. Both can change while models are verified.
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
    if !contains(selection) {
        return Ok(());
    }
    flash_vulkan::EngineRequest::new(request, caption).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    const WINDOWS: (&str, &str) = ("windows", "x86_64");
    const MAC: (&str, &str) = ("macos", "aarch64");

    #[test]
    fn only_develop_packages_for_windows_and_development_builds_offer_labs_engines() {
        for stream in [
            UpdateStream::Stable,
            UpdateStream::Daily,
            UpdateStream::Develop,
        ] {
            let released = |(os, arch)| offered_in(stream, false, os, arch);
            assert_eq!(released(WINDOWS), stream == UpdateStream::Develop);
            assert!(!released(MAC), "macOS packages never contain the engine");
            assert!(offered_in(stream, true, WINDOWS.0, WINDOWS.1));
            assert!(offered_in(stream, true, MAC.0, MAC.1));
            for (os, arch) in [
                ("linux", "x86_64"),
                ("windows", "aarch64"),
                ("macos", "x86_64"),
            ] {
                assert!(!offered_in(stream, true, os, arch), "{os}/{arch}");
            }
        }
    }

    #[test]
    fn a_saved_switch_does_not_bring_the_engine_into_other_builds() {
        let selection = flash_vulkan::selection();
        let mut settings = Settings::default();
        let refusal = |offered, settings: &Settings| {
            ensure_enabled_in(offered, settings, &selection).map_err(|error| error.to_string())
        };
        assert_eq!(
            refusal(true, &settings),
            Err("flash_vulkan_disabled".into())
        );
        settings.labs_flash_vulkan = true;
        assert_eq!(refusal(true, &settings), Ok(()));
        assert_eq!(
            refusal(false, &settings),
            Err("flash_vulkan_unavailable".into())
        );
    }

    #[test]
    fn other_models_do_not_depend_on_the_switch() {
        let settings = Settings::default();
        let selection = Selection::from_settings(&settings);
        assert!(ensure_enabled_in(false, &settings, &selection).is_ok());
    }

    #[test]
    fn labs_profiles_are_never_part_of_the_public_catalog() {
        let catalog = crate::catalog::catalog();
        assert_eq!(catalog.labs.is_empty(), !offered());
        assert!(!catalog
            .profiles
            .iter()
            .any(|profile| contains(&profile.selection)));
        let published = serde_json::to_string(&catalog).unwrap();
        assert!(!published.contains(&flash_vulkan::selection().synthesis));
    }
}
