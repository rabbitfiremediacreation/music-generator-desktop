use serde::Serialize;
use serde_json::Value;

#[derive(Debug, Clone, Serialize)]
pub struct NvidiaGpu {
    pub compute_capability: Option<String>,
    pub driver_version: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CudaCompatibility {
    pub minimum_compute_capability: String,
    pub architecture_supported: Option<bool>,
}

impl CudaCompatibility {
    /// Architecture metadata applies only to the exact archive that was inspected.
    pub fn for_engine(engine: &Value, gpu: Option<&NvidiaGpu>) -> Option<Self> {
        let cuda = engine.get("cuda")?;
        if cuda["engine_revision"].as_str()? != engine["revision"].as_str()?
            || cuda["archive_sha256"].as_str()? != engine["sha256"].as_str()?
        {
            return None;
        }
        let minimum = cuda["minimum_compute_capability"].as_str()?;
        let required = capability(minimum)?;
        let architecture_supported = gpu
            .and_then(|gpu| gpu.compute_capability.as_deref())
            .and_then(capability)
            .map(|actual| actual >= required);
        Some(Self {
            minimum_compute_capability: minimum.into(),
            architecture_supported,
        })
    }
}

fn capability(value: &str) -> Option<(u16, u16)> {
    let (major, minor) = value.split_once('.')?;
    Some((major.parse().ok()?, minor.parse().ok()?))
}

/// Whether NVIDIA's PCI vendor ID is among the Windows device IDs of the graphics cards.
pub(super) fn lists_nvidia(device_ids: &str) -> bool {
    device_ids.to_ascii_uppercase().contains("VEN_10DE")
}

/// Optional NVIDIA columns must never discard a valid adapter name or VRAM reading.
pub(super) fn adapter(text: &str) -> Option<super::Adapter> {
    let lines: Vec<_> = text
        .lines()
        .filter(|line| !line.trim().is_empty())
        .collect();
    let columns: Vec<_> = lines.first()?.split(',').map(str::trim).collect();
    if columns.len() < 2 || columns[0].is_empty() {
        return None;
    }
    // Compute details cannot be attributed to one device on machines with several NVIDIA GPUs.
    let detail = |index: usize| columns.get(index).filter(|_| lines.len() == 1);
    Some(super::Adapter {
        name: lines
            .iter()
            .filter_map(|line| line.split(',').next())
            .map(str::trim)
            .collect::<Vec<_>>()
            .join(", "),
        integrated: false,
        vram_bytes: columns[1].parse::<u64>().ok().map(|m| m * 1024 * 1024),
        nvidia: Some(NvidiaGpu {
            compute_capability: detail(2)
                .filter(|s| capability(s).is_some())
                .map(|s| (*s).into()),
            driver_version: detail(3)
                .filter(|s| s.chars().any(|c| c.is_ascii_digit()) && !s.contains("N/A"))
                .map(|s| (*s).into()),
        }),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_every_nvidia_card_recognizable() {
        let single = adapter("NVIDIA GeForce RTX 4070, 12282, 8.9, 571.96\n").unwrap();
        assert_eq!(single.vram_bytes, Some(12282 * 1024 * 1024));
        assert_eq!(
            single.nvidia.unwrap().compute_capability.as_deref(),
            Some("8.9")
        );

        let several = adapter("RTX 4090, 24564, 8.9, 571.96\nGTX 1060, 6144, 6.1, 571.96").unwrap();
        assert_eq!(several.name, "RTX 4090, GTX 1060");
        assert_eq!(several.nvidia.unwrap().compute_capability, None);

        let legacy = adapter("GeForce GTX 1060, 6144").unwrap();
        assert!(legacy.nvidia.is_some());
        assert!(adapter("").is_none());
    }
}
