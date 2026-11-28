use super::*;

const GIB: u64 = 1024 * 1024 * 1024;

fn hardware(ram_bytes: u64) -> Hardware {
    Hardware {
        ram_bytes,
        gpu: "Apple GPU".into(),
        vram_bytes: None,
        recommended_lm: String::new(),
        vae_chunk: None,
        platform: "macos",
        cpu_only: false,
        nvidia: None,
        cuda: None,
    }
}

fn profile(os: &str, minimum_ram_bytes: u64) -> ProviderProfile {
    let mut profile = catalog().profiles.remove(0);
    profile.evaluation_platforms.clear();
    profile.platforms = vec![TestedPlatform {
        os: os.into(),
        arch: std::env::consts::ARCH.into(),
        backend: "metal".into(),
        minimum_ram_bytes,
        minimum_vram_bytes: None,
    }];
    profile
}

#[test]
fn a_supported_target_with_too_little_memory_reports_the_requirement() {
    let profile = profile("macos", 64 * GIB);
    let hardware = hardware(16 * GIB);
    assert_eq!(profile.required_ram_bytes(&hardware), Some(64 * GIB));
    assert_eq!(
        profile.platform(&hardware).unwrap_err().to_string(),
        "This computer has less memory than this model profile requires"
    );
}

#[test]
fn enough_memory_needs_no_requirement() {
    let profile = profile("macos", 64 * GIB);
    let hardware = hardware(64 * GIB);
    assert!(profile.platform(&hardware).is_ok());
    assert_eq!(profile.required_ram_bytes(&hardware), None);
}

#[test]
fn an_unsupported_target_keeps_the_generic_reason() {
    let profile = profile("windows", 64 * GIB);
    let hardware = hardware(16 * GIB);
    assert_eq!(profile.required_ram_bytes(&hardware), None);
    assert_eq!(
        profile.platform(&hardware).unwrap_err().to_string(),
        "This model profile has no tested runtime for this platform and hardware"
    );
}
