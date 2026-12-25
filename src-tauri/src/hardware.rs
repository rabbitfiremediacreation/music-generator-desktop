use serde::Serialize;
use std::{process::Command, sync::OnceLock};
use sysinfo::{MemoryRefreshKind, System};
mod cuda;
mod graphics;
mod recommendation;
pub use cuda::{CudaCompatibility, NvidiaGpu};
pub use graphics::cli;
pub(crate) use graphics::{vulkan_card, vulkan_environment};
pub use recommendation::{recommend, GpuMemory};

#[derive(Debug, Clone, Serialize)]
pub struct Hardware {
    pub ram_bytes: u64,
    pub gpu: String,
    /// True when the GPU has no memory of its own and shares the system RAM.
    pub integrated_gpu: bool,
    pub vram_bytes: Option<u64>,
    pub recommended_lm: String,
    pub vae_chunk: Option<u32>,
    pub platform: &'static str,
    pub cpu_only: bool,
    pub nvidia: Option<NvidiaGpu>,
    pub cuda: Option<CudaCompatibility>,
}

impl Hardware {
    pub(crate) fn has_nvidia(&self) -> bool {
        self.nvidia.is_some()
    }

    pub(crate) fn gpu_memory(&self) -> GpuMemory {
        match self.vram_bytes {
            _ if self.cpu_only => GpuMemory::Shared,
            _ if self.platform == "macos" => GpuMemory::Unified,
            Some(bytes) => GpuMemory::Dedicated {
                bytes,
                cuda: self.platform == "windows" && self.has_nvidia() && !self.lacks_cuda_support(),
            },
            None => GpuMemory::Shared,
        }
    }

    /// Cards older than the engine's CUDA build fall back to Vulkan.
    fn lacks_cuda_support(&self) -> bool {
        self.cuda
            .as_ref()
            .is_some_and(|cuda| cuda.architecture_supported == Some(false))
    }
}

pub fn cpu_only_target(os: &str, arch: &str) -> bool {
    os == "macos" && arch == "x86_64"
}

pub fn cpu_only() -> bool {
    cpu_only_target(std::env::consts::OS, std::env::consts::ARCH)
}

/// Hardware capacity is stable for an app session; ordinary commands reuse this snapshot.
pub fn inspect() -> &'static Hardware {
    static SNAPSHOT: OnceLock<Hardware> = OnceLock::new();
    SNAPSHOT.get_or_init(detect)
}

/// The RAM alone, without the slower look at the graphics card.
pub(crate) fn ram_bytes() -> u64 {
    let mut sys = System::new();
    sys.refresh_memory_specifics(MemoryRefreshKind::nothing().with_ram());
    usable_memory(sys.total_memory())
}

fn detect() -> Hardware {
    let adapter = adapter();
    let mut hardware = Hardware {
        ram_bytes: ram_bytes(),
        gpu: adapter.name,
        integrated_gpu: adapter.integrated,
        vram_bytes: adapter.vram_bytes,
        recommended_lm: String::new(),
        vae_chunk: None,
        platform: std::env::consts::OS,
        cpu_only: cpu_only(),
        cuda: if cfg!(windows) {
            CudaCompatibility::for_engine(
                &crate::manifest::manifest().engines["windows"],
                adapter.nvidia.as_ref(),
            )
        } else {
            None
        },
        nvidia: adapter.nvidia,
    };
    let (lm, vae_chunk) = recommend(hardware.ram_bytes, hardware.gpu_memory());
    hardware.recommended_lm = lm.into();
    hardware.vae_chunk = vae_chunk;
    hardware
}

/// Unit tests see at least 64 GiB, so checks behind a memory minimum also run on small CI machines.
fn usable_memory(installed: u64) -> u64 {
    if cfg!(test) {
        installed.max(64 << 30)
    } else {
        installed
    }
}

/// The graphics adapter as far as the available system tools describe it.
#[derive(Default)]
struct Adapter {
    name: String,
    integrated: bool,
    vram_bytes: Option<u64>,
    nvidia: Option<NvidiaGpu>,
}

impl Adapter {
    fn named(name: String) -> Self {
        Self {
            name,
            ..Self::default()
        }
    }
}

impl From<graphics::GraphicsAdapter> for Adapter {
    /// Shared memory of integrated graphics must never count as dedicated VRAM.
    fn from(adapter: graphics::GraphicsAdapter) -> Self {
        Self {
            name: adapter.name,
            integrated: adapter.integrated,
            vram_bytes: (!adapter.integrated).then_some(adapter.local_bytes),
            nvidia: None,
        }
    }
}

fn output(program: &str, args: &[&str]) -> Option<String> {
    crate::process_output::output(
        Command::new(program).args(args),
        std::time::Duration::from_secs(3),
    )
}

/// Prefer exact vendor data, then the driver-independent Vulkan view, then a bare name.
fn adapter() -> Adapter {
    if cfg!(target_os = "macos") {
        return Adapter::named(
            output("/usr/sbin/sysctl", &["-n", "machdep.cpu.brand_string"])
                .unwrap_or_else(|| std::env::consts::ARCH.into()),
        );
    }
    nvidia_adapter()
        .or_else(|| graphics::detect().map(Adapter::from))
        .or_else(|| windows_adapter_names().map(Adapter::named))
        .unwrap_or_else(|| Adapter::named(std::env::consts::ARCH.into()))
}

/// Names of all graphics cards where the system lists them, otherwise of the detected one.
pub(crate) fn graphics_cards() -> String {
    windows_adapter_names().unwrap_or_else(|| inspect().gpu.clone())
}

/// Older drivers reject the compute columns, so retry with the two basic ones.
fn nvidia_adapter() -> Option<Adapter> {
    [
        "name,memory.total,compute_cap,driver_version",
        "name,memory.total",
    ]
    .iter()
    .find_map(|columns| {
        let query = format!("--query-gpu={columns}");
        cuda::adapter(&output(
            "nvidia-smi",
            &[&query, "--format=csv,noheader,nounits"],
        )?)
    })
}

fn windows_adapter_names() -> Option<String> {
    if !cfg!(windows) {
        return None;
    }
    output(
        "powershell.exe",
        &[
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            "(Get-CimInstance Win32_VideoController).Name -join ', '",
        ],
    )
    .filter(|names| !names.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    const GIB: u64 = 1024 * 1024 * 1024;

    #[test]
    fn integrated_graphics_never_report_shared_memory_as_vram() {
        let adapter = Adapter::from(graphics::GraphicsAdapter {
            index: 0,
            name: "AMD Radeon 780M".into(),
            integrated: true,
            local_bytes: 16 * GIB,
        });
        assert!(adapter.integrated);
        assert_eq!(adapter.vram_bytes, None);
    }

    #[test]
    fn gpu_memory_follows_platform_and_known_vram() {
        let hardware = |platform, vram_bytes, nvidia| Hardware {
            platform,
            cpu_only: false,
            vram_bytes,
            nvidia,
            ..inspect().clone()
        };
        let nvidia = NvidiaGpu {
            compute_capability: None,
            driver_version: None,
        };
        let card = |cuda| GpuMemory::Dedicated {
            bytes: 8 * GIB,
            cuda,
        };
        let vram = Some(8 * GIB);
        for (hardware, expected) in [
            (hardware("macos", None, None), GpuMemory::Unified),
            (hardware("windows", None, None), GpuMemory::Shared),
            (hardware("windows", vram, None), card(false)),
            (hardware("windows", vram, Some(nvidia.clone())), card(true)),
            (hardware("linux", vram, Some(nvidia.clone())), card(false)),
        ] {
            assert_eq!(hardware.gpu_memory(), expected);
        }
        let pascal = Hardware {
            cuda: Some(CudaCompatibility {
                minimum_compute_capability: "7.5".into(),
                architecture_supported: Some(false),
            }),
            ..hardware("windows", vram, Some(nvidia))
        };
        assert_eq!(pascal.gpu_memory(), card(false));
        let intel_mac = Hardware {
            cpu_only: true,
            ..hardware("macos", None, None)
        };
        assert_eq!(intel_mac.gpu_memory(), GpuMemory::Shared);
    }

    #[test]
    fn settings_and_admission_share_one_immutable_hardware_snapshot() {
        let snapshot = inspect();
        assert!(std::ptr::eq(snapshot, inspect()));
        assert!(
            std::thread::spawn(move || std::ptr::eq(snapshot, inspect()))
                .join()
                .unwrap()
        );
    }
}
