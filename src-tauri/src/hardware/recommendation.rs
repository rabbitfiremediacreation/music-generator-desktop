//! Language model and VAE chunk recommendations from the memory of this computer.
const GIB: u64 = 1024 * 1024 * 1024;

/// GPU memory as far as this computer reveals it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GpuMemory {
    /// Apple Silicon: RAM is the only limit.
    Unified,
    /// A graphics card with its own memory. `cuda` is false when only Vulkan can drive it.
    Dedicated { bytes: u64, cuda: bool },
    /// Integrated or unknown graphics, or no GPU at all.
    Shared,
}

impl GpuMemory {
    fn dedicated_gib(self) -> Option<u64> {
        match self {
            Self::Dedicated { bytes, .. } => Some(nominal_gib(bytes)),
            _ => None,
        }
    }
}

/// Drivers report slightly less than the advertised size: 8188 MiB is an 8 GiB card.
fn nominal_gib(bytes: u64) -> u64 {
    (bytes + GIB / 2) / GIB
}

pub fn recommend(ram: u64, gpu: GpuMemory) -> (&'static str, Option<u32>) {
    (language_model(ram / GIB, gpu), vae_chunk(ram / GIB, gpu))
}

/// The smallest model is the only safe start without a fast GPU of known size.
/// On Vulkan, 1.7B could overflow F16 and return garbage. The pinned engines contain the fix
/// (acestep.cpp ad20825824), but no real card has confirmed it yet, see issue #616.
/// RAM tiers sit below 12 and 24 GiB because Windows and Linux report only the usable part.
fn language_model(ram_gib: u64, gpu: GpuMemory) -> &'static str {
    let by_ram = match ram_gib {
        0..11 => 0,
        11..22 => 1,
        _ => 2,
    };
    let by_gpu = match gpu {
        GpuMemory::Unified => 2,
        GpuMemory::Shared => 0,
        GpuMemory::Dedicated { .. } => match gpu.dedicated_gib().unwrap_or(0) {
            0..6 => 0,
            6..10 => 1,
            _ => 2,
        },
    };
    let size = ["0.6B", "1.7B", "4B"][by_ram.min(by_gpu)];
    if size == "1.7B" && matches!(gpu, GpuMemory::Dedicated { cuda: false, .. }) {
        "0.6B"
    } else {
        size
    }
}

fn vae_chunk(ram_gib: u64, gpu: GpuMemory) -> Option<u32> {
    if cfg!(target_os = "macos") {
        return match ram_gib {
            0..12 => Some(256),
            12..16 => Some(512),
            _ => None,
        };
    }
    match gpu.dedicated_gib() {
        Some(0..8) => Some(128),
        Some(8..12) | None => Some(256),
        Some(12..16) => Some(512),
        Some(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIB: u64 = 1024 * 1024;

    fn card(mib: u64, cuda: bool) -> GpuMemory {
        GpuMemory::Dedicated {
            bytes: mib * MIB,
            cuda,
        }
    }

    #[test]
    fn ram_limits_apple_silicon() {
        for (ram, expected) in [(8, "0.6B"), (16, "1.7B"), (18, "1.7B"), (24, "4B")] {
            assert_eq!(language_model(ram, GpuMemory::Unified), expected);
        }
    }

    #[test]
    fn graphics_memory_limits_cuda_cards() {
        for (mib, expected) in [
            (4096, "0.6B"),
            (6141, "1.7B"),
            (8188, "1.7B"),
            (10240, "4B"),
            (24564, "4B"),
        ] {
            assert_eq!(language_model(64, card(mib, true)), expected, "{mib} MiB");
        }
        assert_eq!(language_model(16, card(24564, true)), "1.7B");
        assert_eq!(language_model(23, card(16380, true)), "4B");
    }

    #[test]
    fn vulkan_cards_skip_the_model_that_overflows() {
        assert_eq!(language_model(64, card(8176, false)), "0.6B");
        assert_eq!(language_model(16, card(16368, false)), "0.6B");
        assert_eq!(language_model(64, card(16368, false)), "4B");
    }

    #[test]
    fn shared_or_unknown_graphics_start_small_regardless_of_ram() {
        for ram in [8, 32, 128] {
            assert_eq!(language_model(ram, GpuMemory::Shared), "0.6B");
        }
    }
}
