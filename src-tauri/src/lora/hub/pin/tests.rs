use super::*;
use crate::lora::hub::{Card, File, Lfs};

fn entry(id: &str) -> Entry {
    let catalog: serde_json::Value =
        serde_json::from_str(include_str!("../../../../../models/lora-catalog.json")).unwrap();
    let entry = catalog["entries"]
        .as_array()
        .unwrap()
        .iter()
        .find(|entry| entry["entry_id"] == id)
        .unwrap();
    serde_json::from_value(entry.clone()).unwrap()
}

fn repository(entry: &Entry) -> Repository {
    Repository {
        sha: entry.source.revision.clone(),
        card: Card::default(),
        siblings: entry
            .files
            .iter()
            .map(|file| File {
                rfilename: file.path.clone(),
                size: Some(file.size_bytes),
                lfs: matches!(file.role, FileRole::Weights).then(|| Lfs {
                    size: file.size_bytes,
                    sha256: file.sha256.clone(),
                }),
            })
            .collect(),
    }
}

#[test]
fn verifies_curated_metadata_and_rejects_changed_pins() {
    let entry = entry("tts-agi-acestep-vocals-d");
    let source = &entry.source;
    let mut repository = repository(&entry);
    let valid = |repository: &Repository| check_repository(repository, source, "ace-step", &entry);
    assert_eq!(
        valid(&repository).unwrap().unwrap().path,
        "variants/D_sft2b_r128/adapter_config.json"
    );
    assert!(check_source(source, &entry).is_ok());

    let mut another_source = source.clone();
    another_source.revision = "1".repeat(40);
    assert!(check_source(&another_source, &entry).is_err());
    repository.sha = another_source.revision;
    assert!(valid(&repository).is_err());
    repository.sha.clone_from(&source.revision);

    let weights = repository
        .siblings
        .iter()
        .position(|file| file.lfs.is_some())
        .unwrap();
    repository.siblings[weights].size = Some(1);
    assert!(valid(&repository).is_err());
    let lfs = repository.siblings[weights].lfs.as_mut().unwrap();
    let declared_size = lfs.size;
    lfs.sha256 = "f".repeat(64);
    repository.siblings[weights].size = Some(declared_size);
    assert!(valid(&repository).is_err());
    repository.siblings.remove(weights);
    assert!(valid(&repository).is_err());
}

#[test]
fn verifies_raw_native_configuration_at_the_pinned_path() {
    let mut entry = entry("candidate-itslenoid-stable-audio-3-small-music-lofi-jazz-lora");
    let repository = repository(&entry);
    let file = check_repository(&repository, &entry.source, "stable-audio-3", &entry)
        .unwrap()
        .unwrap();
    assert_eq!(file.path, "config.json");

    let file = entry
        .files
        .iter_mut()
        .find(|file| matches!(file.role, FileRole::NativeConfig))
        .unwrap();
    let bytes = b"{\n  \"base_model\": \"sm-music\"\n}\n";
    file.sha256 = digest(bytes);
    file.size_bytes = bytes.len() as u64;
    assert!(check_config(bytes, file).is_ok());
    assert_eq!(
        check_config(b"{}", file).unwrap_err().to_string(),
        "lora_catalog_pin_mismatch"
    );
    file.sha256 = "f".repeat(64);
    assert!(check_config(bytes, file).is_err());
}

#[test]
fn rejects_a_verified_source_reporting_another_training_family() {
    let entry = entry("tts-agi-acestep-vocals-d");
    let mut adapter = Adapter {
        id: entry.app_adapter_id.clone(),
        source: entry.source.clone(),
        license: None,
        base: Some("acestep-v15-sft".into()),
        base_revision: None,
        yue_stage: None,
        minimax_stage: None,
        trained: None,
        bytes: 0,
        weights_sha256: String::new(),
        config_sha256: String::new(),
    };
    assert!(check_adapter(&adapter, &entry).is_ok());
    adapter.base = Some("acestep-v15-xl-sft".into());
    assert!(check_adapter(&adapter, &entry).is_err());
}

#[test]
fn does_not_treat_generated_minimax_configuration_as_a_remote_file() {
    let entry = entry("candidate-cowwhyso-minimax-music3-turbo-mlx-lora");
    let mut repository = repository(&entry);
    let check = |repository: &Repository| {
        check_repository(repository, &entry.source, "minimax-music3", &entry)
    };
    assert!(check(&repository).unwrap().is_none());
    repository.siblings.push(File {
        rfilename: "adapter_config.json".into(),
        size: Some(2),
        lfs: None,
    });
    assert_eq!(
        check(&repository).unwrap_err().to_string(),
        "lora_catalog_pin_mismatch"
    );
}
