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
    /// True when this target runs on the given hardware, including its memory minimums.
    pub fn matches(&self, hardware: &Hardware) -> bool {
        self.supports(hardware)
            && self.fits_vram(hardware)
            && hardware.ram_bytes >= self.minimum_ram_bytes
    }

    /// True when operating system, architecture and GPU backend fit, ignoring all memory.
    fn supports(&self, hardware: &Hardware) -> bool {
        self.os == hardware.platform
            && self.arch == std::env::consts::ARCH
            && (self.backend != "cuda" || hardware.has_nvidia())
    }

    /// True without a VRAM minimum; unknown VRAM never meets one.
    fn fits_vram(&self, hardware: &Hardware) -> bool {
        self.minimum_vram_bytes.is_none_or(|min| {
            hardware
                .vram_bytes
                .is_some_and(|available| available >= min)
        })
    }
}

/// Finds the first target that runs on the hardware. When only memory blocks a supported
/// target, the error names the smallest minimum, so the user sees the real cause:
/// `InsufficientRam` if a target lacks nothing but RAM, otherwise `InsufficientVram`.
/// Evaluation targets report missing VRAM, and all targets any other mismatch, as a
/// platform incompatibility.
pub(super) fn matching<'a>(
    targets: impl Iterator<Item = &'a TestedPlatform> + Clone,
    hardware: &Hardware,
    evaluation: bool,
) -> Result<&'a TestedPlatform> {
    if let Some(target) = targets.clone().find(|target| target.matches(hardware)) {
        return Ok(target);
    }
    let supported = targets.filter(|target| target.supports(hardware));
    if let Some(required_bytes) = supported
        .clone()
        .filter(|target| target.fits_vram(hardware))
        .map(|target| target.minimum_ram_bytes)
        .min()
    {
        return Err(Error::InsufficientRam {
            required_bytes,
            available_bytes: hardware.ram_bytes,
        });
    }
    if evaluation {
        return Err(message(
            "This computer does not match an evaluation target for this profile.",
        ));
    }
    Err(supported
        .filter_map(|target| target.minimum_vram_bytes)
        .min()
        .map_or_else(
            || message("This model profile has no tested runtime for this platform and hardware"),
            |required_bytes| Error::InsufficientVram {
                required_bytes,
                available_bytes: hardware.vram_bytes,
            },
        ))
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

    fn gpu_target(backend: &str, ram_gib: u64, minimum_vram_bytes: u64) -> TestedPlatform {
        TestedPlatform {
            minimum_vram_bytes: Some(minimum_vram_bytes),
            ..target("windows", backend, ram_gib * GIB)
        }
    }

    fn nvidia_pc(ram_gib: u64, vram_bytes: Option<u64>) -> Hardware {
        Hardware {
            platform: "windows",
            vram_bytes,
            nvidia: Some(crate::hardware::NvidiaGpu {
                compute_capability: None,
                driver_version: None,
            }),
            ..mac(ram_gib * GIB)
        }
    }

    fn rejection(targets: &[TestedPlatform], hardware: &Hardware, evaluation: bool) -> String {
        matching(targets.iter(), hardware, evaluation)
            .unwrap_err()
            .to_string()
    }

    const FLASH_VRAM: u64 = 15 * GIB / 2;
    const NO_RUNTIME: &str =
        "This model profile has no tested runtime for this platform and hardware";

    #[test]
    fn reports_the_vram_minimum_of_a_gtx_1060() {
        let targets = [gpu_target("cuda", 15, FLASH_VRAM)];

        assert_eq!(
            rejection(&targets, &nvidia_pc(32, Some(6 * GIB)), false),
            "This model profile needs at least 7.5 GiB of graphics memory; this computer has 6 GiB."
        );
    }

    #[test]
    fn reports_unknown_vram_without_inventing_a_value() {
        let targets = [gpu_target("vulkan", 15, FLASH_VRAM)];

        assert_eq!(
            rejection(&targets, &nvidia_pc(32, None), false),
            "This model profile needs at least 7.5 GiB of graphics memory; \
             no dedicated graphics memory could be determined on this computer."
        );
    }

    #[test]
    fn reports_ram_when_the_vram_of_a_gpu_target_fits() {
        let targets = [gpu_target("cuda", 15, FLASH_VRAM)];

        assert_eq!(
            rejection(&targets, &nvidia_pc(8, Some(8 * GIB)), false),
            "This model profile needs at least 15 GiB of RAM; this computer has 8 GiB."
        );
    }

    #[test]
    fn reports_vram_when_the_same_target_lacks_both() {
        let targets = [gpu_target("cuda", 15, FLASH_VRAM)];

        let error = matching(targets.iter(), &nvidia_pc(8, Some(6 * GIB)), false).unwrap_err();

        assert!(matches!(error, Error::InsufficientVram { .. }));
    }

    #[test]
    fn reports_ram_when_another_target_needs_no_vram() {
        let targets = [
            gpu_target("cuda", 15, FLASH_VRAM),
            target("windows", "cpu", 32 * GIB),
        ];

        let error = matching(targets.iter(), &nvidia_pc(16, Some(6 * GIB)), false).unwrap_err();

        assert!(
            matches!(error, Error::InsufficientRam { required_bytes, .. } if required_bytes == 32 * GIB)
        );
    }

    #[test]
    fn reports_the_smallest_vram_minimum_of_supported_targets() {
        let targets = [
            gpu_target("cuda", 15, 12 * GIB),
            gpu_target("vulkan", 15, 8 * GIB),
            TestedPlatform {
                os: "linux".into(),
                ..gpu_target("cuda", 15, 4 * GIB)
            },
        ];

        let error = matching(targets.iter(), &nvidia_pc(32, Some(2 * GIB)), false).unwrap_err();

        assert!(
            matches!(error, Error::InsufficientVram { required_bytes, .. } if required_bytes == 8 * GIB)
        );
    }

    #[test]
    fn missing_vram_never_hides_a_platform_mismatch() {
        let targets = [gpu_target("cuda", 15, FLASH_VRAM)];
        let without_nvidia = Hardware {
            nvidia: None,
            ..nvidia_pc(32, Some(6 * GIB))
        };

        assert_eq!(rejection(&targets, &mac(64 * GIB), false), NO_RUNTIME);
        assert_eq!(rejection(&targets, &without_nvidia, false), NO_RUNTIME);
    }

    #[test]
    fn evaluation_targets_keep_their_message_when_vram_is_missing() {
        let targets = [gpu_target("cuda", 15, FLASH_VRAM)];

        assert_eq!(
            rejection(&targets, &nvidia_pc(32, Some(6 * GIB)), true),
            "This computer does not match an evaluation target for this profile."
        );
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
