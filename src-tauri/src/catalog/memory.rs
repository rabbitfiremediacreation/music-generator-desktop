//! Memory estimate for ACE-Step, whose engine keeps only one module loaded at a time.
use super::Asset;
use crate::hardware::{GpuMemory, Hardware};

const MIB: u64 = 1024 * 1024;
/// Operating system, desktop app and other programs.
const SYSTEM_RESERVE: u64 = 4096 * MIB;

/// RAM needed by the largest stage plus the system reserve. The weights of the other
/// stages are released first, so adding all files would overstate the need.
/// Songs above ten minutes, high guidance or CPU synthesis can require more.
pub fn memory_bytes(models: &[Asset]) -> u64 {
    peak_bytes(models).saturating_add(SYSTEM_RESERVE)
}

/// True when the largest stage leaves 15 % of a graphics card free for driver and desktop.
/// Integrated and unknown graphics never qualify; Apple Silicon is limited by RAM alone.
pub(super) fn fits_gpu(models: &[Asset], hardware: &Hardware) -> bool {
    match hardware.gpu_memory() {
        GpuMemory::Unified => true,
        GpuMemory::Dedicated { bytes, .. } => peak_bytes(models) <= bytes / 100 * 85,
        GpuMemory::Shared => false,
    }
}

fn peak_bytes(models: &[Asset]) -> u64 {
    models
        .iter()
        .map(|model| model.estimated_bytes.saturating_add(runtime_bytes(model)))
        .max()
        .unwrap_or(0)
}

/// Runtime buffers beside the weights, measured and derived for songs up to ten minutes.
/// The language model always reserves its key-value cache for the full context.
fn runtime_bytes(model: &Asset) -> u64 {
    let mib = match model.role.as_str() {
        "language" if model.file.contains("-4B-") => 2816,
        "language" => 2304,
        "synthesis" if model.file.contains("-xl-") => 1536,
        "synthesis" => 720,
        _ => 0,
    };
    mib * MIB
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::{catalog, Selection};

    const GIB: u64 = 1024 * MIB;
    const STANDARD: &str = "acestep-v15-sft-Q8_0.gguf";
    const XL: &str = "acestep-v15-xl-sft-Q8_0.gguf";

    fn models(synthesis: &str, language: &str) -> Vec<Asset> {
        catalog()
            .required(&Selection {
                provider: "ace-step".into(),
                synthesis: synthesis.into(),
                language: crate::manifest::lm_file(language),
            })
            .unwrap()
    }

    fn card(mib: u64) -> Hardware {
        Hardware {
            platform: "windows",
            cpu_only: false,
            vram_bytes: Some(mib * MIB),
            ..crate::hardware::inspect().clone()
        }
    }

    #[test]
    fn the_largest_stage_covers_the_measured_peaks() {
        for (synthesis, language, measured_gib) in [
            (STANDARD, "0.6B", 3.07),
            (STANDARD, "1.7B", 3.89),
            (STANDARD, "4B", 6.88),
            (XL, "1.7B", 6.34),
        ] {
            let peak = peak_bytes(&models(synthesis, language)) as f64 / GIB as f64;
            assert!(
                (measured_gib..measured_gib + 0.5).contains(&peak),
                "{synthesis} with {language}: {peak:.2} GiB"
            );
        }
    }

    #[test]
    fn graphics_memory_decides_which_stage_fits() {
        for (synthesis, language, smallest, too_small) in [
            (STANDARD, "0.6B", 4096, 3072),
            (STANDARD, "1.7B", 6141, 4096),
            (XL, "0.6B", 8176, 6144),
            (STANDARD, "4B", 10240, 8192),
        ] {
            let models = models(synthesis, language);
            assert!(fits_gpu(&models, &card(smallest)), "{synthesis} {language}");
            assert!(
                !fits_gpu(&models, &card(too_small)),
                "{synthesis} {language}"
            );
        }
    }
}
