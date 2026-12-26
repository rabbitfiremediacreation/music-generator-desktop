use super::{Catalog, ProviderProfile, Selection};
use crate::{engine_packages, hardware::Hardware};
use std::path::Path;

impl Catalog {
    /// Keep hardware-compatible profiles discoverable while limiting recommendations to this build's runtimes.
    /// ACE-Step and the open native engines also count while the app can still install them.
    pub fn recommendations_for_build(
        &self,
        hardware: &Hardware,
        resources: &Path,
        data_root: &Path,
    ) -> Vec<Selection> {
        let usable = |selection: &Selection| match self.profile(selection) {
            Some(profile) => {
                is_installable(profile)
                    || profile
                        .ensure_runtime(resources, data_root, hardware)
                        .is_ok()
            }
            None => ace_step_usable(resources, data_root),
        };
        self.prefer_open_native(
            self.recommended_profiles(hardware)
                .into_iter()
                .filter(usable)
                .collect(),
        )
    }

    /// Of two engines for the same model, only the open native one is recommended.
    fn prefer_open_native(&self, recommended: Vec<Selection>) -> Vec<Selection> {
        let is_open_native = |selection: &Selection| {
            self.profile(selection)
                .is_some_and(|profile| profile.runtime.open_native)
        };
        let (native, others): (Vec<_>, Vec<_>) = recommended.into_iter().partition(is_open_native);
        others
            .into_iter()
            .filter(|other| native.iter().all(|item| item.provider != other.provider))
            .chain(native.iter().cloned())
            .collect()
    }
}

fn is_installable(profile: &ProviderProfile) -> bool {
    profile.runtime.open_native
        && engine_packages::package_for(&profile.runtime.packaged_entry()).is_some()
}

fn ace_step_usable(resources: &Path, data_root: &Path) -> bool {
    engine_packages::package_for(Path::new(engine_packages::ACE_ENTRY)).is_some()
        || crate::engine::engine_path(&engine_packages::ace_resources(resources, data_root))
            .is_file()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flash::PROVIDER;

    fn recommended_on_mac(ram_gib: u64) -> (Catalog, Vec<Selection>) {
        let mut catalog = crate::catalog::catalog();
        for platform in catalog
            .profiles
            .iter_mut()
            .flat_map(|profile| &mut profile.platforms)
        {
            platform.arch = std::env::consts::ARCH.into();
        }
        let hardware = Hardware {
            platform: "macos",
            ram_bytes: ram_gib * 1024u64.pow(3),
            ..crate::hardware::inspect().clone()
        };
        let recommended = catalog.recommended_profiles(&hardware);
        (catalog, recommended)
    }

    fn flash_variants(recommended: &[Selection]) -> Vec<&str> {
        recommended
            .iter()
            .filter(|selection| selection.provider == PROVIDER)
            .map(|selection| selection.synthesis.as_str())
            .collect()
    }

    #[test]
    fn recommends_the_open_native_engine_instead_of_the_publishers_service() {
        let (catalog, recommended) = recommended_on_mac(64);
        assert_eq!(flash_variants(&recommended).len(), 4);
        let others = recommended.len() - 4;
        let preferred = catalog.prefer_open_native(recommended);
        assert_eq!(
            flash_variants(&preferred),
            ["ace-music-flash-native-4bit", "ace-music-flash-native-8bit"]
        );
        assert_eq!(preferred.len(), others + 2);
    }

    #[test]
    fn keeps_the_publishers_service_where_no_open_native_engine_is_available() {
        let (catalog, mut recommended) = recommended_on_mac(64);
        recommended.retain(|selection| !selection.synthesis.contains("native"));
        assert_eq!(catalog.prefer_open_native(recommended.clone()), recommended);
    }

    #[test]
    fn recommends_only_the_variants_that_fit_the_memory() {
        let (_, recommended) = recommended_on_mac(16);
        assert_eq!(
            flash_variants(&recommended),
            ["ace-music-flash-native-4bit"]
        );
    }
}
