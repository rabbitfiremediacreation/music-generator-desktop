//! Matching of tested platform targets against the hardware of this computer.
use crate::{
    error::{message, Error, Result},
    hardware::Hardware,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestedPlatform {
    pub os: String,
    pub arch: String,
    pub backend: String,
    pub minimum_ram_bytes: u64,
    pub minimum_vram_bytes: Option<u64>,
}

impl TestedPlatform {
    /// True when this target runs on the given hardware, including its RAM minimum.
    pub fn matches(&self, hardware: &Hardware) -> bool {
        self.supports(hardware) && hardware.ram_bytes >= self.minimum_ram_bytes
    }

    /// True when operating system, architecture, GPU backend and VRAM fit, ignoring RAM.
    fn supports(&self, hardware: &Hardware) -> bool {
        self.os == hardware.platform
            && self.arch == std::env::consts::ARCH
            && (self.backend != "cuda" || hardware.has_nvidia())
            && self.minimum_vram_bytes.is_none_or(|min| {
                hardware
                    .vram_bytes
                    .is_some_and(|available| available >= min)
            })
    }
}

/// Finds the first target that runs on the hardware. Fails with `InsufficientRam` when
/// only the RAM minimum blocks an otherwise supported target, so the user sees the real
/// cause; any other mismatch is reported as a platform incompatibility.
pub(super) fn matching<'a>(
    targets: impl Iterator<Item = &'a TestedPlatform> + Clone,
    hardware: &Hardware,
    evaluation: bool,
) -> Result<&'a TestedPlatform> {
    if let Some(target) = targets.clone().find(|target| target.matches(hardware)) {
        return Ok(target);
    }
    if let Some(required_bytes) = targets
        .filter(|target| target.supports(hardware))
        .map(|target| target.minimum_ram_bytes)
        .min()
    {
        return Err(Error::InsufficientRam {
            required_bytes,
            available_bytes: hardware.ram_bytes,
        });
    }
    Err(if evaluation {
        message("This computer does not match an evaluation target for this profile.")
    } else {
        message("This model profile has no tested runtime for this platform and hardware")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const GIB: u64 = 1024 * 1024 * 1024;

    fn target(os: &str, backend: &str, minimum_ram_bytes: u64) -> TestedPlatform {
        TestedPlatform {
            os: os.into(),
            arch: std::env::consts::ARCH.into(),
            backend: backend.into(),
            minimum_ram_bytes,
            minimum_vram_bytes: None,
        }
    }

    fn mac(ram_bytes: u64) -> Hardware {
        Hardware {
            platform: "macos",
            ram_bytes,
            vram_bytes: None,
            nvidia: None,
            gpu: "Apple".into(),
            ..crate::hardware::inspect().clone()
        }
    }

    #[test]
    fn reports_the_ram_minimum_when_only_ram_is_missing() {
        let targets = [target("macos", "metal", 64 * GIB)];

        let error = matching(targets.iter(), &mac(16 * GIB), false).unwrap_err();

        assert!(matches!(
            error,
            Error::InsufficientRam { required_bytes, available_bytes }
                if required_bytes == 64 * GIB && available_bytes == 16 * GIB
        ));
        assert_eq!(
            error.to_string(),
            "This model profile needs at least 64 GiB of RAM; this computer has 16 GiB."
        );
    }

    #[test]
    fn reports_the_smallest_ram_minimum_of_supported_targets() {
        let targets = [
            target("macos", "metal", 64 * GIB),
            target("macos", "cpu", 32 * GIB),
            target("linux", "cpu", 8 * GIB),
        ];

        let error = matching(targets.iter(), &mac(16 * GIB), false).unwrap_err();

        assert!(
            matches!(error, Error::InsufficientRam { required_bytes, .. } if required_bytes == 32 * GIB)
        );
    }

    #[test]
    fn reports_platform_incompatibility_even_with_enough_ram() {
        let targets = [target("linux", "cuda", 8 * GIB)];

        let error = matching(targets.iter(), &mac(64 * GIB), false).unwrap_err();

        assert_eq!(
            error.to_string(),
            "This model profile has no tested runtime for this platform and hardware"
        );
    }

    #[test]
    fn reports_platform_incompatibility_before_missing_ram() {
        let targets = [target("linux", "cpu", 64 * GIB)];

        let error = matching(targets.iter(), &mac(16 * GIB), true).unwrap_err();

        assert_eq!(
            error.to_string(),
            "This computer does not match an evaluation target for this profile."
        );
    }

    #[test]
    fn treats_a_cuda_target_without_nvidia_as_incompatible() {
        let targets = [target("macos", "cuda", 8 * GIB)];

        let error = matching(targets.iter(), &mac(4 * GIB), false).unwrap_err();

        assert!(!matches!(error, Error::InsufficientRam { .. }));
    }

    #[test]
    fn returns_the_target_that_fits() {
        let targets = [
            target("macos", "metal", 64 * GIB),
            target("macos", "cpu", 8 * GIB),
        ];

        let platform = matching(targets.iter(), &mac(16 * GIB), false).unwrap();

        assert_eq!(platform.backend, "cpu");
    }
}
