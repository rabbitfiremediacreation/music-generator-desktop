use super::*;
use crate::{db::Database, engine::engine_path};
use std::fs;

fn hardware(ram_gib: u64) -> Hardware {
    let ram_bytes = ram_gib * 1024 * 1024 * 1024;
    let (lm, vae_chunk) = hardware::recommend(ram_bytes, hardware::GpuMemory::Unified);
    Hardware {
        ram_bytes,
        gpu: "Apple GPU".into(),
        integrated_gpu: false,
        vram_bytes: None,
        recommended_lm: lm.into(),
        vae_chunk,
        platform: "macos",
        cpu_only: false,
        nvidia_card: false,
        nvidia: None,
        cuda: None,
    }
}

#[test]
fn yue2_analysis_requires_compatible_verified_ace_step_and_preserves_the_active_profile() {
    let root = tempfile::tempdir().unwrap();
    let db = Database::open(root.path()).unwrap();
    let state = AppState::new(db, root.path().join("resources"));
    let ace = Selection {
        provider: "ace-step".into(),
        synthesis: "acestep-v15-turbo-Q8_0.gguf".into(),
        language: "acestep-5Hz-lm-0.6B-Q8_0.gguf".into(),
    };
    let yue2 = catalog::catalog()
        .profiles
        .into_iter()
        .find(|profile| profile.selection.provider == "yue2")
        .unwrap()
        .selection;
    let mut settings = state.db.settings().unwrap();
    settings.expert_mode = true;
    ace.apply(&mut settings).unwrap();
    yue2.apply(&mut settings).unwrap();
    state.db.save_settings(&settings).unwrap();

    let ample_ram = hardware(32);
    let resolve = |hardware: &Hardware| analysis_settings_for_hardware(&state, None, hardware);
    let engine = engine_path(&state.resources);
    let models = Path::new(&settings.models_dir);
    crate::verification::install_for_test(&state.db.root, models, std::slice::from_ref(&ace));
    assert_eq!(
        resolve(&ample_ram).unwrap_err().to_string(),
        "yue2_analysis_requires_ace_step"
    );
    fs::create_dir_all(engine.parent().unwrap()).unwrap();
    fs::write(engine, b"engine fixture").unwrap();

    assert_eq!(
        resolve(&hardware(7)).unwrap_err().to_string(),
        "yue2_analysis_requires_ace_step"
    );
    assert_eq!(Selection::from_settings(&resolve(&ample_ram).unwrap()), ace);
    assert_eq!(
        Selection::from_settings(&state.db.settings().unwrap()),
        yue2
    );

    fs::remove_file(models.join(&ace.language)).unwrap();
    assert!(analysis_settings_for_hardware(&state, Some(yue2), &ample_ram).is_err());
}
