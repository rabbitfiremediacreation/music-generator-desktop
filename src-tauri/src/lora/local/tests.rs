use super::{super::flash::tests::pair, *};
use crate::{catalog::Selection, db::Database, types::GenerateRequest};
use serde_json::{json, Value};

mod families;

struct Place {
    root: tempfile::TempDir,
}

impl Place {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        for folder in ["data", "models", "mine"] {
            std::fs::create_dir(root.path().join(folder)).unwrap();
        }
        Self { root }
    }

    fn data(&self) -> PathBuf {
        self.root.path().join("data")
    }

    fn models(&self) -> PathBuf {
        self.root.path().join("models")
    }

    fn write(&self, name: &str, bytes: impl AsRef<[u8]>) -> PathBuf {
        let file = self.root.path().join("mine").join(name);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, bytes).unwrap();
        file
    }

    /// A PEFT folder called `name`.
    fn peft(&self, name: &str) -> PathBuf {
        self.write(&format!("{name}/{WEIGHTS}"), pair(Value::Null));
        let config = self.write(&format!("{name}/{CONFIG}"), r#"{"lora_alpha": 8}"#);
        config.parent().unwrap().into()
    }

    async fn import(&self, path: PathBuf) -> std::result::Result<String, String> {
        self.import_until(path, &CancellationToken::new()).await
    }

    async fn import_until(
        &self,
        path: PathBuf,
        cancel: &CancellationToken,
    ) -> std::result::Result<String, String> {
        self.keep(path, Label::default(), cancel)
            .await
            .map(|adapter| adapter.id)
            .map_err(|error| error.to_string())
    }

    async fn keep(
        &self,
        path: PathBuf,
        label: Label,
        cancel: &CancellationToken,
    ) -> Result<Adapter> {
        import(&self.data(), &self.models(), path, label, cancel).await
    }

    fn adapters(&self) -> Vec<(String, bool)> {
        let verifier = ModelVerifier::open(&self.data());
        crate::lora::installed(&self.models(), &verifier)
            .into_iter()
            .map(|found| (found.adapter.source.repository, found.verified))
            .collect()
    }
}

fn selection() -> Selection {
    Selection {
        provider: crate::flash::PROVIDER.into(),
        synthesis: "ace-music-flash-native-4bit".into(),
        language: String::new(),
    }
}

#[tokio::test]
async fn files_and_folders_are_copied_and_named() {
    let place = Place::new();
    let folder = place.peft("My voice");
    let id = place.import(folder.clone()).await.unwrap();
    let (weights, config) = (pair(Value::Null), br#"{"lora_alpha": 8}"#);
    assert_eq!(id, super::super::digest(&[&weights[..], config].concat()));
    let file = place.write("warm piano.safetensors", pair(json!({"alpha": "4"})));
    place.import(file.clone()).await.unwrap();
    std::fs::remove_file(file).unwrap();
    std::fs::remove_dir_all(folder).unwrap();
    assert_eq!(
        place.adapters(),
        [("My voice".into(), true), ("warm piano".into(), true)]
    );
    assert_eq!(
        std::fs::read_dir(place.models().join(STAGING_FOLDER))
            .unwrap()
            .count(),
        0
    );
}

#[tokio::test]
async fn unclear_choices_are_refused_and_leave_nothing() {
    let place = Place::new();
    let lonely = place.write(&format!("lonely/{WEIGHTS}"), pair(Value::Null));
    let several = place.write("several/a.safetensors", pair(Value::Null));
    place.write("several/b.safetensors", pair(Value::Null));
    let damaged = place.write("damaged.safetensors", "damaged");
    for (path, error) in [
        (lonely, "flash_lora_config_missing"),
        (several.parent().unwrap().into(), "flash_lora_choose_file"),
        (damaged, "lora_invalid_weights"),
    ] {
        assert_eq!(place.import(path).await, Err(error.into()));
    }
    assert!(place.adapters().is_empty());
}

#[tokio::test]
async fn unsuitable_files_are_refused_before_anything_is_copied() {
    let place = Place::new();
    let damaged = place.write("damaged.safetensors", "damaged");
    let voice = place.write(
        "voice.safetensors",
        pair(json!({"base_model": "acestep-v15"})),
    );
    let folder = place.root.path().join("mine/folder");
    std::fs::create_dir_all(folder.join("folder.safetensors")).unwrap();
    let large = place.peft("large");
    place.write(&format!("large/{CONFIG}"), vec![b' '; 64 * 1024 + 1]);
    for (path, error) in [
        (damaged, "lora_invalid_weights"),
        (voice, "flash_lora_other_model"),
        (folder, "lora_invalid_weights"),
        (large, "flash_lora_config_missing"),
    ] {
        assert_eq!(place.import(path).await, Err(error.into()));
    }
    assert!(!place.models().join(STAGING_FOLDER).exists());
}

#[tokio::test]
async fn a_cancelled_import_leaves_nothing() {
    let place = Place::new();
    let cancel = CancellationToken::new();
    cancel.cancel();
    let result = place.import_until(place.peft("voice"), &cancel).await;
    assert_eq!(result, Err(Error::Cancelled.to_string()));
    assert!(place.adapters().is_empty());
}

#[test]
fn system_errors_keep_their_folders_to_themselves() {
    let place = Place::new();
    let missing = place.root.path().join("missing");
    let error = tempfile::tempdir_in(&missing).unwrap_err();
    assert!(error.to_string().contains("missing"));
    assert_eq!(
        without_paths(error.into()).to_string(),
        "flash_lora_import_failed"
    );
}

#[tokio::test]
async fn the_same_content_is_kept_once_and_repaired() {
    let place = Place::new();
    let id = place.import(place.peft("first")).await.unwrap();
    assert_eq!(place.import(place.peft("second")).await.unwrap(), id);
    assert_eq!(place.adapters(), [("first".into(), true)]);
    let stored = place.models().join(MODEL_FOLDER).join(&id).join(WEIGHTS);
    std::fs::write(stored, "damaged").unwrap();
    assert_eq!(place.adapters(), [("first".into(), false)]);
    assert_eq!(place.import(place.peft("second")).await.unwrap(), id);
    assert_eq!(place.adapters(), [("second".into(), true)]);
}

#[tokio::test]
async fn a_song_keeps_name_checksum_and_strength_and_notices_changes() {
    let place = Place::new();
    let (data, models) = (place.data(), place.models());
    let id = place.import(place.peft("My voice")).await.unwrap();
    let db = Database::open(&data).unwrap();
    let mut settings = db.settings().unwrap();
    settings.models_dir = models.to_string_lossy().into();
    db.save_settings(&settings).unwrap();
    let request = |scale: f64| GenerateRequest {
        model_selection: Some(selection()),
        prompt: "warm piano".into(),
        instrumental: true,
        duration: 60.0,
        seed: 42,
        inference_steps: 16,
        lora: Some(serde_json::from_value(json!({"id": id, "scale": scale})).unwrap()),
        ..Default::default()
    };
    let profile = crate::catalog::generation_profile(&selection()).unwrap();
    let refused = db.enqueue_prepared(&request(2.5), Some(&profile));
    assert_eq!(refused.unwrap_err().to_string(), "flash_lora_scale");
    let song = db
        .enqueue_prepared(&request(0.7), Some(&profile))
        .unwrap()
        .remove(0);
    let params = db.song(&song).unwrap().params;
    assert_eq!(params["lora"], json!({"id": id, "scale": 0.7}));
    assert_eq!(params["lora_adapter"]["source"]["repository"], "My voice");
    let saved = || {
        crate::lora::saved(&data, &models, &selection(), &params)
            .map(|found| found.map(|(adapter, requested)| (adapter.id, requested.scale)))
            .map_err(|error| error.to_string())
    };
    assert_eq!(saved(), Ok(Some((id.clone(), 0.7))));

    std::fs::remove_dir_all(models.join(MODEL_FOLDER).join(&id)).unwrap();
    assert_eq!(saved(), Err("lora_missing".into()));
    place.import(place.peft("Renamed")).await.unwrap();
    assert_eq!(saved(), Ok(Some((id, 0.7))));
}

#[test]
fn a_local_adapter_cannot_be_requested_as_a_download() {
    let source: Source = serde_json::from_value(json!({
        "repository": "owner/name", "revision": "a".repeat(40), "directory": "", "local": true
    }))
    .unwrap();
    assert!(!super::super::hub::valid_source(&source));
}
