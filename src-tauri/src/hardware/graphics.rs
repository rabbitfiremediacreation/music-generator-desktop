//! Vulkan adapter detection that works before any engine is installed.
//! Runs in a disposable child process because graphics drivers can crash or hang.
use ash::vk;
use serde::{Deserialize, Serialize};
use std::{ffi::OsStr, process::Command, sync::OnceLock, time::Duration};

const PROBE: &str = "--graphics-probe";
const VISIBLE_DEVICES: &str = "GGML_VK_VISIBLE_DEVICES";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct GraphicsAdapter {
    /// Position in the Vulkan loader's device list, which GGML uses as well.
    pub index: usize,
    pub name: String,
    pub integrated: bool,
    /// Device-local memory. Integrated graphics report shared system memory here.
    pub local_bytes: u64,
}

/// Ask a child process which adapter the engine would use.
pub(super) fn detect() -> Option<GraphicsAdapter> {
    let mut command = Command::new(std::env::current_exe().ok()?);
    let output = crate::process_output::output(command.arg(PROBE), Duration::from_secs(5))?;
    output
        .lines()
        .rev()
        .find_map(|line| serde_json::from_str(line).ok())
}

/// The adapter for GGML's Vulkan backend. Respects a card that the user selected for this app.
fn selected() -> Option<&'static GraphicsAdapter> {
    static SELECTED: OnceLock<Option<GraphicsAdapter>> = OnceLock::new();
    let select = || {
        std::env::var_os(VISIBLE_DEVICES)
            .is_none()
            .then(detect)
            .flatten()
    };
    SELECTED.get_or_init(select).as_ref()
}

/// Name of the card that [`vulkan_environment`] picks.
pub(crate) fn vulkan_card() -> Option<&'static str> {
    selected().map(|adapter| adapter.name.as_str())
}

/// Run GGML's Vulkan backend on the adapter from the hardware check. Integrated graphics can
/// be listed first. Short peaks may use system memory instead of ending the job.
pub(crate) fn vulkan_environment() -> &'static [(&'static str, String)] {
    static ENVIRONMENT: OnceLock<Vec<(&str, String)>> = OnceLock::new();
    ENVIRONMENT.get_or_init(|| {
        let mut environment = vec![("GGML_VK_ALLOW_SYSMEM_FALLBACK", "1".to_owned())];
        environment.extend(selected().map(|adapter| (VISIBLE_DEVICES, adapter.index.to_string())));
        environment
    })
}

/// Run before Tauri/single-instance initialization, like the synthesis backend probe.
pub fn cli() -> Option<i32> {
    if std::env::args_os().nth(1).as_deref() != Some(OsStr::new(PROBE)) {
        return None;
    }
    // SAFETY: only the system Vulkan loader is used, in this disposable child.
    match unsafe { adapters() }.map(preferred) {
        Ok(Some(adapter)) => {
            println!("{}", serde_json::to_string(&adapter).unwrap());
            Some(0)
        }
        Ok(None) => Some(1),
        Err(error) => {
            eprintln!("Graphics probe: {error}");
            Some(1)
        }
    }
}

/// Match GGML's device choice: the first dedicated GPU, otherwise the first integrated one.
fn preferred(adapters: Vec<GraphicsAdapter>) -> Option<GraphicsAdapter> {
    adapters
        .into_iter()
        .min_by_key(|adapter| adapter.integrated)
}

unsafe fn adapters() -> Result<Vec<GraphicsAdapter>, Box<dyn std::error::Error>> {
    let entry = ash::Entry::load()?;
    let instance = entry.create_instance(&vk::InstanceCreateInfo::default(), None)?;
    let devices = instance.enumerate_physical_devices();
    let adapters = devices.map(|devices| {
        devices
            .into_iter()
            .enumerate()
            .filter_map(|(index, device)| {
                adapter(
                    index,
                    &instance.get_physical_device_properties(device),
                    &instance.get_physical_device_memory_properties(device),
                )
            })
            .collect()
    });
    instance.destroy_instance(None);
    Ok(adapters?)
}

/// Software rasterizers and virtual devices are not graphics cards.
fn adapter(
    index: usize,
    properties: &vk::PhysicalDeviceProperties,
    memory: &vk::PhysicalDeviceMemoryProperties,
) -> Option<GraphicsAdapter> {
    let integrated = match properties.device_type {
        vk::PhysicalDeviceType::DISCRETE_GPU => false,
        vk::PhysicalDeviceType::INTEGRATED_GPU => true,
        _ => return None,
    };
    Some(GraphicsAdapter {
        index,
        name: properties
            .device_name_as_c_str()
            .ok()?
            .to_string_lossy()
            .into_owned(),
        integrated,
        local_bytes: memory
            .memory_heaps_as_slice()
            .iter()
            .filter(|heap| heap.flags.contains(vk::MemoryHeapFlags::DEVICE_LOCAL))
            .map(|heap| heap.size)
            .sum(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const GIB: u64 = 1024 * 1024 * 1024;

    fn device(kind: vk::PhysicalDeviceType, name: &str) -> Option<GraphicsAdapter> {
        device_at(0, kind, name)
    }

    fn device_at(
        index: usize,
        kind: vk::PhysicalDeviceType,
        name: &str,
    ) -> Option<GraphicsAdapter> {
        let mut properties = vk::PhysicalDeviceProperties {
            device_type: kind,
            ..Default::default()
        };
        for (target, byte) in properties.device_name.iter_mut().zip(name.bytes()) {
            *target = byte as _;
        }
        let mut memory = vk::PhysicalDeviceMemoryProperties {
            memory_heap_count: 2,
            ..Default::default()
        };
        memory.memory_heaps[0] = vk::MemoryHeap {
            size: 8 * GIB,
            flags: vk::MemoryHeapFlags::DEVICE_LOCAL,
        };
        memory.memory_heaps[1].size = 16 * GIB;
        adapter(index, &properties, &memory)
    }

    #[test]
    fn reads_the_name_and_only_device_local_memory() {
        assert_eq!(
            device(vk::PhysicalDeviceType::DISCRETE_GPU, "AMD Radeon RX 7600"),
            Some(GraphicsAdapter {
                index: 0,
                name: "AMD Radeon RX 7600".into(),
                integrated: false,
                local_bytes: 8 * GIB,
            })
        );
    }

    #[test]
    fn ignores_software_and_virtual_devices() {
        for kind in [
            vk::PhysicalDeviceType::CPU,
            vk::PhysicalDeviceType::VIRTUAL_GPU,
            vk::PhysicalDeviceType::OTHER,
        ] {
            assert_eq!(device(kind, "llvmpipe"), None);
        }
    }

    #[test]
    fn prefers_the_first_dedicated_card_over_integrated_graphics() {
        let integrated = device(vk::PhysicalDeviceType::INTEGRATED_GPU, "AMD Radeon 780M").unwrap();
        let first = device_at(1, vk::PhysicalDeviceType::DISCRETE_GPU, "first").unwrap();
        let second = device_at(2, vk::PhysicalDeviceType::DISCRETE_GPU, "second").unwrap();
        assert_eq!(first.index, 1);
        assert_eq!(
            preferred(vec![integrated.clone(), first.clone(), second]),
            Some(first)
        );
        assert_eq!(preferred(vec![integrated.clone()]), Some(integrated));
        assert_eq!(preferred(Vec::new()), None);
    }
}
